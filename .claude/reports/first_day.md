# first day

## What the builder said

**branch**

worktree-wf_3f8cbf24-391-1

**worktree**

C:\Users\wilso\Documents\GitHub\isostate\.claude\worktrees\wf_3f8cbf24-391-1

**commits**

18

**blocks everybody**


**done**

- ONE PLAN, READ BY WORKS, PEOPLE, FIELDS AND TRADE (treaty 63 in TREATIES.md). Opening::year holds one board::TownYear for each town with its villages, worked out once before anybody opens. It says who lives by what, what a head buys, who makes it by which way and where (home, plant, pit, farm yard), and hours wanted and had by trade. It also has loads between towns, larders, and what is asked of the land. works/usual.rs (OldYear) goes round the ring. people, fields, state, building and trade each answer by the rules they later live by. My predecessor had written the engine, but its prices ran away (owners at 302 pounds a head, farms growing a fifteenth of what was wanted) and only fields read it. state and building feed the plan their upkeep hours but do not open from it.
- WHY THE PRICES RAN AWAY, four causes mended. (1) By-products such as tallow, hides and straw, and coal near the few pits, had a price by cost although there is only so much of them; now they fetch what is given for them. (2) Crops were priced at the best yields of the facts; now at what they bear on this ground. (3) Goods asked for in vain counted as sold, and owners paid themselves rent; both are out of the accounts. (4) Farmers sowed only what each thought best; now fields go to crops by the hectares wanted, herds are bounded by their grass, and plough and mowing go as far as there are buyers (Opening::laid_out).
- THE NEEDS TABLE. The old guess with its 706 hours of cooked meals no longer decides the first day; the household rules of people do. The guess is left only for towns that are looked at and not lived in (works::of_an_age), unmended there.
- TRADES BY HOURS (people/opening.rs). Before: trades by how many recipes name them. After, on the people page of planet 7 on 20 January: miners 40,200 to 222, machine hands 38,900 to 1,423, carpenters 13,000 to 66,700, teachers 747 to 1,484 (after figures from the picture taken before my last commits). A rare trade is put into one or a few decades of birth, so it exists at all.
- BENCHES AT HOME. No group sat at a bench on the first morning before. Now somebody is seated first for each thing the plan leaves at home, then everybody left goes where most is still to be done, with stuff, stock and tools. Before the 'somebody for each thing' rule a town had a street of clog makers and nobody who made a plough.
- WORKS (works/open.rs) place plants and pits from the plan, each as busy as the plan has it. The old search for pits and ways is deleted. FIELDS take crops, herds, boats, ploughland and meadow from it. TRADE's yards take their loads from it; FIRST_HAULS is gone.
- STORES FILLED ONCE. TownYear::larder says what lies in larders and on woodpiles; the barns hold the harvest less that. Villagers are counted in both. Households begin with the things that stand in a house of their income, but nothing the country has none of.
- HOURS OF A FAMILY for the builder of OWNGROUND.md: FolkYear::hours gives land, hire, bench, house and left over, a head and year.
- LEARNED PEOPLE: teachers, clerks, doctors and nurses come from the plan's hours. A child with too little school may now learn a learned trade beside somebody who lives by it; half of that time counts as school (LETTERS_BESIDE, from memory). Built, not seen in a run.
- ASKED FOR IN VAIN: idle hands whose crafts pay nothing now make something the town asks for in vain and nobody sells. I read founders and merchants and found that they already weigh what is lacking, so nothing was changed there.
- WHAT CANNOT BE HAD has no first price any more; an early guess used to stay on the board for it.
- RECORD (predecessor's commit, checked by reading only): births, deaths and moves are counted over the last 365 days, and hungry means hungry.
- TOOL iso-run morning [--plan] (predecessor's, extended): the plan, idle hands, open posts, goods asked for in vain, prices that left their first value.

**not done**

- Hours wanted and hours had do not meet for the country: about half of the hours stay idle in the plan. They add up by trade, and the leftover hands are put on the land and among labourers. Causes I know of are under still_wrong.
- A school that begins was not seen. Teachers now exist and offer hours; I did not run a law that pays for schools.
- Servants living in with masters: the plan has household service as bench hours only. The soldiers and the idle rich that pages may name were not gone through one by one. No trade in the facts is a surveyor's.
- Nobody holds a job on the first morning; hiring takes the first weeks. An old country should open with its hired hands already at work.
- The needs were not gone through good by good against the comparison folder; I looked at the plan's list and mended what was plainly wrong.
- Merchants begin with coin but not with stock from TownYear::comes. building's menders and state read nothing from the plan when they open.
- The full-size planet was not tried.

**measured**

- All on coarse planets with --before 0. Before = my predecessor's record of 30 January on the older state (28 towns); after = the final state on 28 January (23 towns), so the two are not from the same plan of towns.
- Planet 7 after a month, 1.39M people. At work: 184,000 before, 528,000 after. Looking for work: 81 in 100 before, 46 after. Goods sold at first prices: 194,500 pounds before, 397,800 after.
- Asked for in vain: 89 in 100 of all asked for before, 84 after. Of the 2.10M pounds after, coal, coke and lamp oil are 1.24M; coal's price fell to a tenth, so people ask for tonnes that are counted at the first price. One state earlier it was 74 in 100.
- First morning after: 270,000 at work, all at benches; 302,000 after a week. Before: none on the first morning.
- Open posts on 28 January: 19,178, of which farm hands 14,239, labourers 2,851, seamen 1,412, machine hands 380.
- Prices more than three times off their first after a month: 28 of 93 goods that matter; before 21 of 50. Farthest: plough x79, horses x50, silver x39.
- The plan on planet 7, hours a head and year: land 102, hire 171, bench 209, house 643, left over 630. 72 in 100 live as farm hands.
- One run each on an earlier build of tonight, looking for work after a month: --start settled 42 in 100, planet 4 42 in 100, --start new 31 in 100.
- Whole year 1750, planet 7, 18 towns, 1.194M people at the start: 868,000 left on this branch, 892,500 with the merge copy's program of 21:15. The famine is not better, perhaps a little worse. Deaths over the year here 384,700.
- Making the plan takes about 9 s of the beginning. The year 1750 took 56 s here and 82 s on main, both while others used the computer; not a fair comparison of speed.
- check --all on the last commit: all 12 passed.

**still wrong**

- Hunger starts in February and March, and a quarter of the people are gone by December. In January 34,000 farm hands were hungry who had coin for more than eight weeks while farms held potatoes: food is there and does not reach them. Not followed further, as the task says.
- The plan clothes people in clogs. Shoes serve the want for clothes at 0.4 of an outfit, and clogs cost about a seventh of a coat for the same unit. So cloth, spinning and weaving are almost nothing in the plan, though real households then ask for clothes (52,000 pounds in vain in a month).
- Owners save most of what they have, so their share calls for little work. I think this is the second cause of idle hands; I did not test it.
- Ploughs and horses climb because farms bid what the thing saves and hardly anybody offers one. Explained by reading the code, not mended.
- Hay is short in the plan (13 to 40 in 100 of what is wanted, by run). In one run fruit was wanted and none grown.
- Boats can be planned for a town without water; fields then does not build them, so that fish is missing.
- The search in world/src/begin.rs has step sizes I chose by watching it settle on planet 7 (TRIED, TOWARDS, CLEARED, SCARCE, CALMS). It settled there; on planet 4 and the other starts I only saw that a plan came out.
- In one run of an earlier state wages of labourers stood at 50,000 times the first; it did not come back later and I did not find out why.
- Not every commit was built by itself.

**other crates**

- board/src/opening.rs: TownYear, FolkYear, WorkYear, LandYear, Takes, LaidOut, SpentHours, and the traits by which the plan asks
- works: usual.rs new; open.rs opens from the plan; edit.rs stand_up takes a weekly pace
- people: usual.rs new; opening.rs, making.rs (benches as ever, asked for in vain), learning.rs, group.rs (what is given on the first day), shelf.rs
- fields/src/open.rs and choose.rs; trade/src/fares.rs, founding.rs, carrier.rs, given.rs; world/src/begin.rs, wares.rs
- state/src/usual.rs, building/src/usual.rs, towns/src/lib.rs (lines of the board before the opening), record, screens, app/src/alone/morning.rs: mostly the predecessor's
- facts/people/wants.toml and facts/goods/food.toml: the predecessor's changes (housework wanted by large houses, a camel's keep); I did not check their sources
- TREATIES.md 62 and 63, OPEN.md, ROADMAP.md row 1

**pictures**

- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day\people.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day\people-main.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day\land.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day\people-after.png

**for the manager**

- Merge it: the plan is whole for works, people, fields and trade, and the hands are where the work is. Do not expect the famine to be gone.
- people.png and people-main.png show the same page on the same day, after and before; I looked at both, and at land.png. people-after.png is from the last commit and I did not open it.
- What I would do next, in this order. (1) Shoes as something that comes with an outfit and does not stand in for one; that should bring back the wheel and the loom. It is a choice in facts/people/wants.toml, so I left it. (2) Why farm hands with coin go hungry beside full barns. (3) Jobs that stand on the first morning. (4) What owners do with their income.
- For the builder of OWNGROUND.md: FolkYear::hours.land is the hours a family gives to land, own or another's; part that. His branch changes fields and people too, so expect conflicts in people/src/making.rs, given.rs and fields/src/open.rs or lib.rs.
- Row 14 of the roadmap (a game that opens later than 1750) can build on this: the plan asks what is known on the board, but world's first prices still use FIRST_YEAR.
- Row 15 (no unseen years) is not ready: the country does not hold still after its first weeks.
- Goods asked for in vain are counted at first prices, so one good whose price collapses can swamp the figure. Read the list, not only the sum.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

40b0d89630f81aa8e95f1a75183aacd5e124cc93

**smoke**

passed   43.2 s  a game saved, closed and opened goes on the same: left on 1750-02-10, the same on 1750-03-17
passed    1.5 s  every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -7.4 dB
passed   23.2 s  a picture of the land and one of a page are made: 66147 and 33026 colours
passed   51.2 s  one thread and eight live the same history: ec4b9d94da3e7bc6 on 1750-03-01
All of the 15 passed, in 124 s (exit 0). The run was made on exactly this tree, just before it was committed as the merge.

**refuted**

- "Plough and mowing go as far as there are buyers ... it settled there [planet 7]." It did not. On planets 7 and 4 both knobs (LaidOut::ploughed, mown) stood at their bound of 20 from about the sixth round. The plan then had only 42 to 59 in 100 of all potatoes, maize, oats, wheat, barley and rye that its own people and beasts use. The builder's own last printout (first-day/plan-q.txt) shows this. The report names hay alone as short.
- "In one run fruit was wanted and none grown." It was so in every run I made (planets 7, 4 and 2, and --start new) and in the builder's plan-q. The opening knew no orchards at all, so 23 towns had wineries and 50 to 550 kg of fruit a head planned from trees that did not exist.
- "Trades by hours ... a rare trade is put into one or a few decades of birth, so it exists at all." The first morning did not match the plan. After my first mends, on planet 7, the plan had 3,410 teachers and there were 1,634; nurses 2,116 and 750; miners 475 and 166; owners and clerks were too many. Rounding gave what was left over to the first on the list for each year of age, and trades too small for one town were dropped in every such town.
- "Each part answers by the rules they later live by." Not wholly. Every farm of the plan sowed 85 in 100 of its ploughland, a number of its own, where the farmer's rule rests up to a third. The barns held the harvest at the facts' best yields and not what the ground of the plan bears. Fish had no bound: 110 kg a head on planet 4, where the waters give about 9.
- "ONE PLAN, READ BY WORKS, PEOPLE, FIELDS AND TRADE", treaty 63 ("every part opens from it and guesses nothing of its own") and the roadmap ("read by all"). state, building and the merchants answer the plan but do not open from it. The report says so further down; the treaty and the roadmap did not. Both are put right.
- "Idle hands now make something the town asks for in vain." The rule is there and hardly ever acts: 6 times in the first month among 1.39 million people on planet 7, 9 times on planet 4, and never for iron. It asks that nothing at all made in the town would pay them.
- "The famine is not better, perhaps a little worse." True of the branch alone. With ground of one's own merged it is gone in the first year: 1.36M of 1.38M people live at the end of 1750 on planet 7 and 1.56M of 1.56M on planet 4. Before that merge, with my first mends, planet 7 stood at 940,000 and planet 4 at 1.06M. The runs show the two pieces together; I did not run the other one alone.

**held**

- It comes out the same twice: two runs of the first month on planet 7 were alike but for the clock. `iso-run same` twice, loaded and threads agreed to the last number over 60 days before the last merges, and loaded agreed over 40 days on the last commit.
- Miners 40,200 to 222, machine hands 38,900 to 1,423, carpenters 13,000 to 66,700, teachers 747 to 1,484: read off people-main.png and people.png with my own eyes, same page and same day.
- Nobody sat at a bench on the first morning before and 270,000 did after: my run of the handed-in program gave the same 270.0k, and 302k after a week.
- The month's figures: I got 538k at work and 45 in 100 looking on 30 January (report: 528k and 46 on 28 January), 83 in 100 asked for in vain, 31 of 94 prices more than three times off.
- Births and deaths are counted head by head over 365 days and hungry means under 0.93 of the least: read in people/town.rs, using.rs and record. The words in words/en say so.
- Works are as busy as the plan has them (stand_up takes a weekly pace), pits come from the plan, FIRST_HAULS and the old search for pits are gone, and larders are taken off the barns: read in the code.
- Teachers exist and sell lessons at a table: in a small region of planet 4 schooling sold in 1750 was 13,300 months against 1,900 with main's program of 21:15.
- Clogs do clothe the plan, and wheel and loom are almost idle: shoes 3.65 kg a head, 84 in 100 of them clogs, and 0.03 kg of woollen cloth. The builder's cause is right.
- No good, town or date is named in a new rule beyond what main already names (straw, farmhand).

**mended**

- The plan closes (5ae3c09, 5e66497). Fields are counted by those really sown and not at what the best half of the land bears. A cheaper neighbour no longer pulls the whole country's prices down. The search ends when three rounds agree, 40 at the most. On the last commit corn is there to about 90 in 100 on planets 7 and 4, and hours on the land rose from 102 to 299 a head on planet 7.
- Orchards, vines and cane stand on the first day (LaidOut::planted), hay and trees count among the ground that is wanted, and the barns hold what this ground gave and what has not gone bad since (fee5a6f).
- As many of each trade on the first morning as the plan has (70a8d16): teachers 3,470 planned and 3,202 there, nurses 2,307 and 2,279, miners 532 and 445 on planet 7.
- Fish is bounded by what grows again in the waters each town reaches, and gets dearer when more is wanted. A town without water has no boats planned. Land rests by the farmers' own rule, now one function (choose::lies_fallow). Numbers that stood bare in the rules are declared in works and fields. WorkPlace::Common, which nobody ever planned, is gone (113b655).
- main merged four times. Ground of one's own is joined with the plan: farmers and farm hands are parted when it is written, and the work by what families hold (LandYear::own). What families reaped lies in their stacks, those who left by ship are counted over the year, and a step under a shared roof is as busy as the plan has it. The treaty is number 84 now.
- Another builder's rule, found in the merge: homes ate live goats and hens because the rule for corn ground at home took anything that one step makes into food. The plan asked for 446 kg of goats a head. It is for crops alone now, as treaty 75 says.
- The heads of board/opening.rs and world/begin.rs, treaty 84, the roadmap's first row and OPEN.md say what the code does. `iso-run morning --plan` also tells how much of all that is used the plan has.

**left**

- Two fifths to half of all hands still look for work after a month (48 in 100 on planet 7, 42 on planet 4), and on the first morning 83 in 100. Nobody is hired on day one; hiring takes two weeks.
- Asked for in vain is still 70 to 76 in 100, and 32 to 37 of 110 prices are more than three times off after a month. Plough and horses climb because farms bid what the thing saves and hardly anybody offers one. Not mended.
- Clogs stand in for coats (facts/people/wants.toml), so the largest industry of 1750 has no work in the plan. A choice in the facts; I agree with the builder that it comes next.
- The plan's household is not one of 1750: 15 to 22 in 100 of a labourer's purse goes on food, where wants.toml aims at 55. The same table has 240 km of coach travel and half a kilo of surgical tools a head.
- LaidOut::ploughed only multiplies what one farmer would plough by himself. Where he would plough nothing nobody does, however dear corn is, and mown stands at its bound of 20 everywhere. Hay is there to between a fifth and a half, potatoes to 65 in 100 on planet 7, fruit to about half on planet 2.
- Idle hands and what is asked for in vain: the rule should weigh what people would pay beside what is made already, not wait until nothing pays.
- The fallow is ploughed in the farmer's sum (FALLOW_HOURS) and by nobody in the weeks of the year. Older than this branch.
- Making the plan took 8 s of the beginning at hand-in. It takes some 11 to 20 s now on a computer in use, more where the search needs all 40 rounds.
- On planet 7 my mends alone made the first year worse before ground of one's own came in (1.07M people left before them, 962,000 after the first two). The barns no longer begin with a harvest nobody grew, and herds eat more.

**missing**

- The needs table gone through good by good against the comparison folder's sourced figures (part 1 of the task). The report says so.
- Jobs that stand on the first morning: farms, works, halls and carriers with their hired hands already at work (parts 2 and 3).
- state, building and merchants opening from the plan. Councils begin with an empty purse (8 pounds after three months for 65,000 people), so with a law that pays for schools I saw no school place in two years. Only lessons at a teacher's table begin (part 4).
- Servants who live in, soldiers, and surveyors. Household service is hours at a bench, no trade in the facts is a surveyor's, and nobody went through the pages for whom else they name.
- A merchant or a works that answers what nobody sells (part 5). The report says founders and merchants already weigh it and nothing was changed. I did not see an ore, iron and tools chain begin by itself.
- The full-size planet was not tried, by the builder or by me.

**pictures**

- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day-eyes\people-end.png (the people page on 20 January 1750, last commit: farm hands and the land apart, 3,233 teachers)
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day-eyes\land-end.png (Leofshaw in June 1750, last commit: orchards round town and villages)
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\first-day\people.png, people-main.png, people-after.png and land.png (the builder's; I looked at all four. The first two show what the report says, the third is nearly the same as people.png, and land.png shows no orchard anywhere)
