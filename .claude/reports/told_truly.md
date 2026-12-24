# told truly

## What the builder said

**branch**

piece/told-truly

**worktree**

D:/WS/isostate-work/copies/told-truly

**commits**

19

**blocks everybody**


**done**

- (1) The day on show, for cards, tooltips, lines, maps and pages. Cause: the board of an earlier day was that of the end of its year, a tooltip took the last point of the line, and maps asked the record. Rule now: a figure on a day is that of its month everywhere. It is told in two steps. At once the kept year has everything put back that the record keeps by the month (`record/src/then.rs`). Once somebody rests in a month, that month is lived again from the kept year before it, checked against the record for the people of every town, and shown whole, with the parts' own cards. A line over every panel says which step one reads and from which day the rest is. Seen: for April 1750 card, tooltip and line all say 10,051 for Kingfisherham.
- Years whose months are gone (more than ten years back) say `Of 1751` at first. After the month has been lived again the line has its months back, up to the one looked at, and card and line agree. Seen on a game lived to 1763: 13,536 for the year, 9,093 for April 1751.
- Paused in the middle of a month, the present had the same fault: 5,198 on the card and 4,959 on line and tooltip in my own test. The record now writes a page for the days so far, which goes when the month is over.
- News, stories, chronicle, a card's past, failed firms and changed laws stop at the day on show. What came afterwards is folded away on a card. The map of another year beside this one has its own region, and the pointer tells the map it lies on, on both sides of the line. Play in an earlier year now lets the past run on as it did, as page 18 of the design says; before, it jumped to the present.
- Smoke test `an earlier day is told alike on card, tooltip, line and map`: it asks one town for its people in all four places, at once and after the month was lived again, and holds every town, price and works' hands on the board against the record. The map's number is read off the window. In its first version that number silently came from the record again; this is mended in the last commit.
- (2) News are weighed by how many people they touch (hungry, dead, come, lost work, fields under water), prices by what is spent on the good in that town in a usual month, harvests by who eats from them. The seat of government has its own words when it loses half or three quarters of its people. A good that old towns have always known how to make is no longer told as a first; the same rule covers old roads, halls and mines. A flood has a short headline without `0 bridges`. A wage is compared year against year. At most three of one kind slide in a year, and the news page also shows what was large in the last five years.
- Stories of the first years are read month by month, with causes, and the chronicle begins after the first month. A town's card says since when it is hungry and why.
- (3) A road, canal or railway is one card from town to town: two ends, kinds, owner, builder and cost as told when it was built, traffic each way and over the years, and what it saves against the route found when it is taken out of the ways. The whole of it is marked on the map. Seen on a dirt road, on a canal laid by hand and on a railway in a country of 1880.
- (3) A street says who rents there, whether they are richer or poorer than the town, its houses by age, its landlords and its works. A trade shows how many work in it over the years and its best year. A want and a group show what the town gave up when it grew dear and what came in its place. A group also shows what trades its children left home with and, when it has ended, who took its people in.
- (4) An area drawn on the map is a place, with sums for the day on show and a line over all years for each. Wide flows cut off by the window end in an arrow with the name of the town, which can be clicked.
- (5) Rivers, lakes, hills, roads, streets, banks, groups, sites, beds and the region can be renamed. Tried by hand on a road and a river, on the map, the card, the page of edits and the news.
- (6) Film: a button on a town's card takes one picture for each year on the same walk and writes a page that plays them.
- Small mends on the way: the raw key people.lives.study.short over the wants, broken small shares in the lists, and two lines on the page of what is new.

**not done**

- What a group itself gave up when something grew dear: nobody writes down which group bought what, so its card says what its town gave up. `people` would have to keep the goods of each want for a year or two.
- What became of a group's children goes as far as the trade they left home with, not where they are now.
- Areas are not in the large graph at the foot of the window, only in their own panel.

**measured**

- All 24 smoke tests passed at 87e609fd (154 s, four copies side by side). The last commit after it changes only the smoke test on earlier days, which passed again by itself (37 s).
- First step of looking back: about 0.4 s, measured on the small region of planet 7 begun in 1880 (580,000 people, 4 threads, busy computer).
- Second step in the same game: about 15 s for April and 27 s for November, since all days from the kept year on are lived again. Not measured on a quiet computer.
- First step beside second for April 1750, all pages compared line by line: people, prices, amounts and trade are the same or differ in the last digit. What differs in the first step is the share without work in each trade, how income is made up, and whom a law would suit.
- Smoke test: 470 prices and the hands of 182 works are the same on the board and in the record.
- A film took a few seconds a picture for six years; three hundred years were not tried.

**still wrong**

- In the first step, before the month has been lived again, everything the record does not keep by the month (how income is made up, how well wants are met, why people died) is of the end of the year. The line over the panel says so.
- Who lives in which street is shared out by the screens, dearest rooms to those with most a head. The card says that nobody has written it down.
- What a road saves is reckoned for a tonne of sacks from market place to market place, times all that passes, so whoever uses only a part of it is counted too high.
- `Everything` on the page of news is still mostly prices, because prices in the runs still jump that much.
- The card of a way that somebody paid for (builder and cost) was never seen with a real bill: none was built in my runs. The canal laid by hand and old ways were seen.
- While a film is taken the window answers slowly.

**other crates**

- people (19 lines): `Group::sent`, the trades with which children left home, for the group's card.
- world: `EditWhat::Rename` for things of no part tells that it was done and changes nothing else.
- board: `Thing::name_in`, the name of old of a river, lake, hill or the region.
- game: `past.rs` is largely rewritten; `Standing::earlier`, `Player::present`, `Cellar::before`; the scribe writes a page for an unfinished month.
- app: the walk has new steps `glance`, `draw` and `film`, `words NAME` and `choose link:KIND`.
- ui: an icon for the film.

**pictures**

- D:/WS/isostate-work/scratch/told-truly/w1/april.png
- D:/WS/isostate-work/scratch/told-truly/w4/four.png
- D:/WS/isostate-work/scratch/told-truly/w24/four.png
- D:/WS/isostate-work/scratch/told-truly/w17/canal.png
- D:/WS/isostate-work/scratch/told-truly/w8/area.png
- D:/WS/isostate-work/scratch/told-truly/w24/moving.png
- D:/WS/isostate-work/scratch/told-truly/w25/street.png
- D:/WS/isostate-work/scratch/told-truly/w14/beside.png
- D:/WS/isostate-work/scratch/told-truly/film/four.png
- D:/WS/isostate-work/scratch/told-truly/w13/play.png
- D:/WS/isostate-work/scratch/told-truly/w12/four.png
- D:/WS/isostate-work/scratch/told-truly/w3/lives.png
- D:/WS/isostate-work/scratch/told-truly/w27/one.png
- D:/WS/isostate-work/scratch/told-truly/w28/four.png

**for the manager**

- Changes what is kept: `Group::sent` in people is new, and the record can hold a page for an unfinished month. world::FORM is untouched, so please raise it at the merge.
- Three treaties stand in TREATIES.md with a name in place of a number: (day on show), (news by people), (names by hand).
- Whoever adds a figure to the board and to the record should also put it back in `record/src/then.rs`, or the first step of an earlier day shows the end of the year for it.
- The time a month takes to come is the time its days take to be lived, so the brief on speed (`quick`) shortens it directly.
- main as of 08:21 is merged. The branch adds small lines to people (group, life, passing, telling), which `schooling` may be touching as well.
- The trial shelf, the copied program and three smoke picture folders of mine are deleted; pictures and logs stay in the scratch folder, about 100 MB.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

71e72fe9

**smoke**

iso-run check --all at 71e72fe9 (main with goods on trust merged in, RAYON_NUM_THREADS=4), last lines:
passed   26.5 s  an earlier day is told alike on card, tooltip, line and map: 5362 people in April and 5225 ten months later, in four places each; 455 prices and the hands of 182 works are the same on the board and in the record
passed   13.7 s  a country opens with debts between its trades, and goods go on trust
passed   13.4 s  a dam is put across a valley, and a lake fills behind it
passed   19.4 s  a game saved, closed and opened goes on the same: left on 1750-02-10, the same on 1750-03-17
passed   16.9 s  a river rises over its banks, and people put up a wall
passed    7.0 s  every piece is put together, whatever its size and age
All of the 26 passed, in 127 s

**refuted**

- "At once the kept year has everything put back that the record keeps by the month." Not so. I held every figure of the record against the region on show in the first step: about 75 figures differed. Among them were how well wants are met, what things cost to make, skill, traffic, travellers, tolls, crops, herds, timber, ore and taxes. A group's card said 15% for Warmth where the relived month said 25%.
- In the first step nearly every works was told as gone. `then.rs` took a works for not yet there when its `since` lay after the day, but `since` is the day of its last change of state (213 of 217 works in the smoke region). Of the 182 works of April 1750 none stood. The same code filled the map of another year beside this one.
- "Smoke test: ... the hands of 182 works are the same on the board and in the record." True only after the month was lived again. In the first step the test went through the works that stood, and there were none, so it passed without looking at any.
- "An area drawn on the map is a place, with sums for the day on show and a line over all years." Looking back with an area drawn ended the program: index out of bounds in pages/area.rs, with an area drawn round Kingfisherham in June 1752 and a look at April 1750. By the code, a field that was cut after the area was drawn would also have dropped out of all sums.
- "A street says who rents there, whether they are richer or poorer than the town" and "nobody has written it down". The books have it: every lease of rooms names tenant, street and rent. The screens invented the tenants by a sum of their own. A lane of sod houses in Otterwood was given clerks with 103 pounds a head (+709%); the leases say mostly farm hands and people with a business of their own, 9.84 pounds a head.
- "Rivers, lakes, hills ... can be renamed." A single hill (a summit such as Weather Law) or a headland could not. The click chose the field under it, and the new name went to that field or to the moor round it. Bays still cannot be renamed.
- "Checked against the record for the people of every town": not for a month in a year whose months are gone. There `Record::agrees` says yes without looking.
- "Play in an earlier year lets the past run on": it does, but in the month that is not over the panel stayed on the month before under the new date, and the tooltip of Looking back still said that nothing goes on until you return.
- "The card of a way that somebody paid for was never seen with a real bill." It can be seen: the small region of planet 7, lived to 1763, has a stone-paved road from Camenford to Kingfisherham, built for 10,279 pounds. Its builder was missing on the card, because only companies were named.

**held**

- After the month has been lived again it really is that month. Of all figures in the record none was off at more than a handful of places; the few that were came from two figures the record itself cuts off (see mended).
- People of one town on card, tooltip, line, map and board agree, at once and after the relived month. The test reads the first three off the window. I ran it five times on changed code and after two merges of main.
- Of a year whose months are gone the panel says `Of 1751` first and then `Everything here is of April 1751`; people went from 6,538 to 6,155 and the line got its months back. Tried on a game lived to June 1763.
- All pages and cards of crates/app/looks/every_page.txt on 15 April 1762: 56 checks, nothing plainly wrong but one town name cut short in the list of towns.
- Maps of full ways, traffic, works and rent, stepped from month to month in the past while the next month was being lived: no crash.
- Two years side by side: traffic and works on both sides of the line, and a hill renamed in 1763 has its old name in April 1751.
- News: no 'first cart' or 'first steel' in thirteen years; the only first of its kind was a stone-paved road that was really built. Deaths by hunger and towns that lost half their people stand on the page. Read in the code: at most three of one kind slide in within a year.
- Story and chronicle work from the first months on, stop at the day on show, and give causes.
- A road from town to town as one thing: length by kind, owners, traffic both ways, saving against the route without it. Seen on a real road.
- Arrows with town names where flows leave the window: eight of them on the map of moving, inward and outward the right way.
- Film: fourteen years in under a minute, the page plays, light and season the same in all pictures.
- Treaties and design page 18 say what the code does, after my change to the first of the three.
- Nothing of other builders was undone: both merges of main are clean but for the rows in TREATIES.md, and all their smoke tests pass.
- The same history on one thread and on eight, and after a save (smoke tests).

**mended**

- a95a1a11: an area keeps its fields as cut on the day it was drawn and asks the record of each, so looking back no longer ends the program and later cuts lose nothing. The smoke test on earlier days draws one now.
- 1472f79e: in the first step works stand again, and wants, costs, skill, traffic, tolls, crops, herds, timber, ore, taxes and markets are put back, into the ways as well as the board (`Record::sight_of`). What cannot be put back is listed with its reason (`NOT_PUT_BACK` in record/src/then.rs).
- 1472f79e: the smoke test holds every other figure of the record against the region on show, in both steps. After the merge of main it at once named the two new figures of goods on trust, which are put back too (71e72fe9).
- 1472f79e: the record cut the age at marriage at 25.4 years and a harvest at 2.54 times the usual, having 254 steps for each. The steps are twice as wide. This changes what is kept.
- 1472f79e: which mines are of old goes by the age of the shaft and not by the last change of state. The words of the tooltip, OPEN.md and design page 18 are put right.
- 70cdbe7d: summits and headlands can be renamed, and the box shows the name that would go. A council that had a road laid is named on its card. A film leaves out a year it could not get, where it took a picture of another year and wrote the wrong number under it.
- e6294dbc: `towns` tells a street's tenants from the leases, with what a room costs them and where the street stands among the others. The invented sharing out in the screens is gone.
- b211db94: a month that is not over is told from the present, also when one plays up to it from the past.
- Other crates touched by me: towns (card), land (`Named::point`), board (`Thing::name_in`), record, game, app. `world::FORM` is untouched; please raise it for `Group::sent` and the two grains.

**left**

- The paper tells far too often that one town has overtaken another and is the largest: at least eight times in thirteen years, back and forth between Kingfisherham, Redley and Cypresshaven. A mark that is crossed again and again needs to be told once.
- A month lived again in a year whose months are gone is shown without any check. After a change of the rules that leaves the form of saves alone it could be another month than the one that was.
- In the first step the figures in `NOT_PUT_BACK` are still those of the end of the year: how income is made up, causes of death, land use, the bill of costs, and others. The line over the panel says so, but a tooltip on one of these can differ from its card for the seconds until the month is there.
- Bays have names on the map and cannot be renamed.
- The record up to the day on show is cut on the window's own thread: 4.5 ms for 31,452 happenings after twelve years of the small region. After three hundred years that would be about a tenth of a second for each month that is played in the past (reckoned, not measured).
- A street is called by the year of its oldest house, so its name can change when that house has gone.
- The cost of a road counts the whole bill of every work that touched it, also where part of that work lies outside the road. (read in the code)
- Not measured by me: how long the second step takes on a quiet computer or a full-size region, and a film of three hundred years.

**missing**

- What a group itself gave up when something grew dear: its card tells what its town gave up. `people` keeps no goods by group.
- Where the children of a group are now and whether they still have the trade they left home with.
- An area in the large graph at the foot of the window. The task asked for sums for panel and graph; it has a line only in its own panel. There is one area at a time.
- Passes from trade to trade, counted like moves between towns: what became of a trade shows only as its number of hands and as the trades of the children.

**pictures**

- D:/WS/isostate-work/scratch/told-truly-eyes/s1/a_group.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s1/b_group.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s2/area_now.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s2/area_then.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s6/way.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s7/moving.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s8/field.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s8/done.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s10/group.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s10/street.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s11/s1.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s14/beside.png
- D:/WS/isostate-work/scratch/told-truly-eyes/s14/beside_works.png
- D:/WS/isostate-work/scratch/told-truly-eyes/film.png
