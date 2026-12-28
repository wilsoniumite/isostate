# ways laid

## What the builder said

**branch**

worktree-wf_3f8cbf24-391-4

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_3f8cbf24-391-4

**commits**

18

**blocks everybody**

- 19f5fbd: a building project that was refused a stake looked for its next place while its own station, quay or yard stakes still stood there, which nobody sells, and so gave up at once. This applies to every project that has to look for a second place, not only to ways.

**done**

- How the kinds were watched: `iso-run ways --trial KIND` gives a region the idea, the law, coin for its richest, goods at cost and daily traffic; everything else is decided by the game. Before, no canal, railway, pipe or wire had been laid in any run. With builds of this evening I saw, on planet 7 (region cut to 120 by 160 km): a canal opened April 1752 (399.5 t a day at the end of 1753), three railways opened in one run, August 1753 to December 1754 (one had 92.7 t and 895 people a day), a pipeline opened September 1751, and a power line opened August 1751. Stone roads were laid by councils and by toll companies. Each kind was seen on the build of that moment and not all again on the last one.
- Earthwork: every cubic metre was billed as wheeled to the next bank however far off, so canals and railways came out up to ten times as dear as the line finder had thought. Now earth is tipped and dug beside the line beyond 540 m (HAUL_M, worked out from numbers already in the facts). A railway's bill of 598,000 pounds fell to about 54,000, close to the finder's 49,000.
- Refused stakes: the project now pulls out its own stakes first and looks again the next day, adds up the new bill and drops the line if it is no longer worth it. A canal's quay was looked for only beside natural water; now it brings its own. Quays tried in vain are avoided, and a yard of which the line takes only a corner is bought out like one it goes through.
- Lines that stood still at 98 or 99 percent: coin raised for the last few pounds was taken for overdue interest, or held back for the lender, before the goods could be bought. Now arrears are asked for along with the rest, the last coin finishes the line first, and a small remainder is asked for at once and not after a year. The power line that stood for want of about three pounds of cement now opens.
- Companies: where a bank asks more for a pound than the line would earn, the owners put up all of it. Fields are priced by the market they lie in, and not by the town that builds, 60 km away.
- Wires and pipes: they pay for 5 percent of their strip (a guess) and not for all of it, need no bridge over a road, come to the edge of a town and not to its middle, and are worth what people offer who go without. A second pipe is no longer laid beside the first; that last mend passed the smoke tests, and I did not watch a trial of it.
- Travellers: whoever walks from town to town buys no seat, so nobody counted them and railway plans saw no passengers. `trade` now puts them on the roads (60 km a head a year, a guess). Between Osricwood and Raventhorpe the count went from 45 to about 29,000 a year.
- From the builder before me, kept and merged: roads bettered from town to town and not from gate to gate, tunnels priced by depth and shafts, ferries by width, ground staked before the court speaks, a remembered reason for every line that was not laid, and tolls asked anew where everybody goes by another way.
- The player's hand: a way of any kind is drawn over the map with as many bends as wanted. While the pointer rests, the finder's own line is shown with its cost in parts, upkeep, what goes there now and would go by it, tolls, savings, who would pay and what speaks against it. Then Build it, Propose it or Let go. The same code makes the preview and the edit, so what is laid is what was shown. Before, the preview had prices of its own, and in my trial of the edit's own code five of six kinds found no way between two towns. The edit stands in the list of edits. Closing an existing way was already on its card, and the smoke test uses it for every kind.
- A new smoke test lays one of each of the 11 kinds by hand between towns, checks that each stored line is a real curve with a height at every bend and its pieces in order, and closes it again.
- OPEN.md: five notes on building were checked and removed as mended (looking again along old roads, right of way over several links, upkeep of an added lane, and the hands under a law on the working day, which stood twice); two were shortened to what is still true. New notes say what is weak. TREATIES.md has two new entries, 63 and 64; ROADMAP row 3 is updated.

**not done**

- No way was seen given up of itself after its traffic stopped. The trials have a switch for it (`--stops YEAR`), but none was followed long enough.
- No branch into a works' yard was seen laid. The code that plans one was there before and I did not touch it.
- The smoke test lays ways by the player's hand. It does not go through companies, coin and builders, because that takes one to three minutes for each kind.
- Propose it (the offered edit) compiles and has its button, but I never ran it. The same goes for `via` and `offered` in edit files.
- Gravel road, paved road, motorway, tramway and electric railway were laid by hand only. I did not see the economy lay one with tonight's builds.
- The OPEN.md note on hours without machines (`by_hand` in bill.rs) was read but not settled; it is still in the file.

**measured**

- iso-run check --all on the last code: all 13 passed in 71 s; only OPEN.md changed after that.
- Finding and pricing a drawn line of about 60 km took 0.2 to 0.8 s, on a thread of its own.
- In a region left alone at the end of 1750 every canal is far too dear (8 to 265 million pounds), because prices have run up within the year. So nothing large is laid there by itself.
- A trial of five years takes about one to six minutes with 4 threads, depending on what else runs.

**still wrong**

- An old dirt road crosses some sixty kilometres of open sea on ferries (Reedwood to Raventhorpe, planet 7), and when it is bettered it counts as one stone road of that length. Written in OPEN.md with where to mend it.
- Stone roads come in short stretches that touch nothing, because a stretch ends where a village takes half of the load off.
- Promoters see the same number of travellers (29,000 a year) from Raventhorpe to every other town, because they go by the quietest link of the road and these seem to share one. For far towns that is probably too many.
- A canal that carried 399.5 t a day at the end of 1753 carried almost nothing at the end of 1754, with trial traffic still set to run. I did not find out why; another way may have taken it.
- Ground near one town rose to about thirty times the price near another within a year of a trial, and some railways were given up for it.

**other crates**

- board: EditWhat::Way has two new fields, `via` and `offered`; all callers are changed. Games saved before will not read an old Way edit.
- trade: walkers between towns are counted (ON_FOOT_KM).
- cost: field prices by their own market, ways and halls that nobody can build again no longer make a line impossible, prices for a hand that need not ask.
- world and game: world::sketch, Player::sketch, World::seed, and buyers in the trial market.
- ways: limited haul, wayleave, no bridges for wires and pipes. scene: one line, from the builder before me.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid/hand/done.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid/hand/tip_cost.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid/hand/laid.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid/pics/net-1753.png

**for the manager**

- Main is merged and everything is committed.
- The pictures show a drawn railway that joins no two towns, so the lines for traffic, tolls and savings are not in them. I did not photograph a way between two towns, nor a finished railway or canal from close by: the one close picture I took shows the sea, because it looked at the road over the ferries.
- Whoever does gas, water and current in towns should know that a trunk wire or pipe now ends at a plain junction on open ground at the edge of the town, on the side facing the other town. The market joins the town by whose ground that is.
- Three new numbers are guesses to look up: ON_FOOT_KM (60 km a head a year), WAYLEAVE (0.05) and, from the builder before me, FERRY_SERVES_M (400 m).
- Next I would mend the roads over the sea and then watch one line of each kind lose its traffic: `iso-run ways --trial canal --years 12 --stops 1755`.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

3550717063120a5fed771180991825ad7f3ccb53

**smoke**

passed   17.2 s  one way of each kind is laid by hand, and taken up: canal 75 km, dirt_road 89 km, electric_railway 51 km, gravel_road 53 km, motorway 55 km, paved_road 52 km, pipeline 49 km, power_line 49 km, railway 60 km, stone_road 65 km, tramway 50 km
passed   14.9 s  a world put away in the middle of a year goes on the same: 1090741e3ea6cefe on 1750-03-31
passed   33.9 s  a game saved, closed and opened goes on the same: left on 1750-02-10, the same on 1750-03-17
passed   97.8 s  a region begins settled and lives: 5 towns, until 1750-03-31
passed   52.9 s  one thread and eight live the same history: 37ff1467bd118e71 on 1750-03-01
All of the 16 passed, in 166 s

**refuted**

- "What is laid is what was shown." Not so. An electric railway shown over one strait was laid over the next, about 4 km off by the picture, and past the bend that had been drawn. The edit looks for its line anew on its own day, and two crossings cost nearly the same. Mended. (The message of commit 0aa1e76 says eight kilometres; the picture says about four.)
- A power line, once open, is used. It was not used for long. On the branch as handed in, the line carried 991, 6, 197 and 0.3 MWh a day at the end of its first four years, while the town still wanted a thousand. `asks_anew` in links.rs, new in this branch, asked whether carts go by the wire. None ever do, so the toll was set every year by the price of the road. Mended: 984, 965 and 933 in the same trial.
- A railway's bill comes out close to what was thought. On the last code one railway of 27,940 pounds is booked at 419,697, and one of 76,541 at 1,260,280. The new rule buys a whole works when the line takes a corner of it. The line finder did not know that price, and the new price was held neither against the worth of the line nor against the purse. The purse pays only what it has, so the owners got less than was booked. Mended.
- The canal, on the last code. The same trial on the branch as handed in stood at 65 of 100 from March 1752 to the end of 1754 ("No lime to be had") and never opened. The report does say that not every kind was seen again on the last build.
- Three railways opened, as proof that a railway is laid for a reason. In my run of the last code, the one from Osricwood to Amberholt was laid for 17,972 t a year and carried 0.2 t a day and nobody. Promoters took farm carts, which are on every stretch, for loads that go all the way. Mended: that line is no longer thought of.
- "The smoke test checks that each stored line is a real curve." It checked the number of bends, the heights and leaps, and no angle. In the builder's own picture `done.png` the railway turns by about a hundred degrees on one spot. Lines drawn by hand were laid end to end without rounding, and ended in the market place without a station. Mended, and the test now measures the turn.
- "The OPEN.md note on `by_hand` in bill.rs is not settled." The code already does what the note asks. The note is removed.
- "No way was seen given up of itself." This now holds only for canals and railways. With its demand stopped in 1752, a power line opened in August 1751 was closed in January 1757 after five lean years ("Tolls brought £0 a year and repairs cost £44.39"). Toll roads nobody used were closed in 1757 to 1759.

**held**

- Kinds really laid by the economy. I ran the ten kinds of the trial for 3 to 10 years on planet 7. Companies or councils opened canal, railway, electric railway, pipeline, power line, tramway, gravel road, paved road and stone road, some on the builder's last program and the others on mended ones. Only the motorway was not laid.
- Earth beyond 540 m is tipped and dug beside the line. The number follows from 1.5 h/t and 1.8 t/m3 in the facts. Finder and bill count it alike, except for the digging named under left.
- Stakes are pulled out first and another place is looked for the next day. Read in the code, and seen in runs where a second line was found.
- Owners put up all of it where a bank asks more than the line earns; arrears are asked for along with the rest; the last crumb is asked for at once. Read, and seen in the traces.
- Fields are priced by the market they lie in. Read in cost/src/ground.rs.
- Walkers are not counted twice. `legs::journeys` halves the kilometres and both ways are passed, so 60 km a head stays 60 km.
- The preview answers in 0.25 to 0.31 s for lines of 54 to 62 km.
- Bends given in an edit file work, and an offered line is taken up by a company. An offered railway began and stood at 50 of 100 in October 1752. The builder had never run these.
- No slower day: two years of the region alone took 26 s with the builder's last program and 22 s with mine, one after the other on a full machine.
- The same twice: one thread and eight give the same history, and a game put away and opened goes on the same.
- Words: no key used by building or by the way panel is missing from words/en.

**mended**

- 66983bd: the toll of a wire or pipe follows the prices in its two towns.
- 57d483c and 30453e3: nobody is bought out before all of the ground can be paid, and a line that has become too dear is looked for elsewhere before it is given up.
- 231f35e and ed5566f: the line finder reckons a yard at its whole price, a corner of it as well. A wide curve that would cut into a yard is tried tight. A station whose track to the town cannot be trodden gets one to the nearest road.
- 3aa4cd5 and 48f3ad8: a drawn line is found through all its bends at once (`LineAsk::via`), keeps its direction there and is rounded. In a town it ends at a station, a quay or the edge of the town, with the lake a canal needs, and all of that is in the cost shown. A thing put down by hand whose first place is taken no longer waits for ever.
- 0aa1e76: the edit is told where the shown line goes, every few kilometres. Checked with pictures before and after.
- 25db52d: the ways keep apart what goes no further than its own market (`Link::near`), and promoters leave it out.
- 006c0fe: a promoter tries other places for his stations when no line leads to the first.
- 9948f30: a road that would lie mostly on ferries is not laid in the old country. The smoke test draws a bend and fails when anything on rails or water turns on the spot. `iso-run ways` tells where its two towns lie and of stations without a road.
- a9ca63c and 35d635c: OPEN.md and the treaties say what is true now.
- Merges with main three times over: the treaties of this branch are now 78 and 79, `world::FORM` is 7 because ways and plans remember more, and the way panel follows the new colours of the screens.

**left**

- A canal can stand still for good for want of a little lime. I saw it twice, in the run named above and in one of an earlier state of my own mends (63 of 100, three years), and could not make it happen again under watch. Five other runs opened. In OPEN.md, with where to begin (`project::go_on`).
- From founding to the first spade a railway often takes one to two years. Its first place is refused, prices have risen meanwhile, and coin is raised again. In the last run on the final code one line was given up after its tries ("Somebody else built there first"), another began only in September 1752, and none had opened within three years. A run a few commits earlier opened one in May 1753, which carried 146 t and 400 people a day.
- A new line opens with the toll of its plan, and its owner looks at it once a year. A canal carried 0.5 t a day four months after it opened. When a toll creeps above what the road costs everybody leaves at once, which may also be why the builder's canal emptied in 1754. With the mends that canal kept 400 t a day in both years.
- Promoters expect far too many travellers from a cheaper journey: 29,000 a year become 487,000 in the panel (`TRIPS_BEND`, `takings` in traffic.rs). It was so before this branch.
- A branch into a works' yard is reckoned with a cart and two loadings at the works' own gate as well (`with_ends`), so a short one can never pay.
- The bill of a line leaves out the hours to dig the earth that is brought to a bank. The finder counts them.
- A public building that nobody can build again costs a line only its ground when a court forces the sale (cost/src/ground.rs).
- A road may set out along a street, go some metres up it and back again (`bends::round`). In OPEN.md.
- A line of several links is given up link by link, with a news item for each.
- A line put down by hand still pays nobody whose ground it takes. The panel says so.
- The programs and trial planets of my checks are still in the scratch folder C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes; my clean-up was refused, so somebody can delete it by hand.

**missing**

- A branch of rails into a works' yard: planned in the code, never seen laid. I tried it with two large quarries and two large brickworks set down by command.
- A motorway laid by the economy. In the trial nobody has the traffic for one, even with 4,000 t and 20,000 people a day added.
- A canal or a railway given up of itself after its traffic has gone.
- A smoke test that goes through a company, its coin, its ground and its builders. The one there lays by the player's hand alone.
- Whoever goes round a toll gate by a lane, and a toll by the length of the road: in OPEN.md, not built.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes/hand4/d2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes/hand4/f2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes/hand/e2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes/hand/f2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes/pk/rail-1753.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/ways-laid-eyes/pk/canal-1752.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **Ways that get built (24 December 2026).** In a run left alone nothing beyond stone on short stretches is laid before the
  country is richer; each kind was watched in a country that is given what it lacks (`iso-run ways --trial KIND`). There
  companies or councils laid every kind but the motorway, which nobody there has the traffic for. Motorways
  are seen in an opening of 1990, airfields nowhere (see **Nobody lays an airfield**); no live year has been watched in which one was laid.
  A pipeline takes about half a year from the first spade, a canal or a railway one to three. With true bills the trial of a
  railway opened two lines in each of two builds, four to five years after the first day, and with posted prices one within
  seventeen months. A canal is thought of there only with 2,000 tonnes a day (`--tonnes 2000`), since the councils have bettered
  the roads first; it was thought to cost 507,365 pounds, met four troubles, opened after four years of work for 470,453 and
  carries 860 to 930 tonnes a day.

* **A canal once stood still for good** (planet 7, `--trial canal`, an earlier build): 63 of 100 done, "no lime to be had" for
  three years, though lime was sold and the company had coin. Four other runs of the same trial finished in one to two years
  and it could not be made to happen again under watch. Lime spoils in the yard and is bought anew each week, and clay at
  twice its remembered price is refused for some two months before it is paid (`project::go_on`, `waited`): begin there.
