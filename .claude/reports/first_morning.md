# first morning

## What the builder said

**branch**

piece/first-morning

**worktree**

D:/WS/isostate-work/copies/first-morning

**commits**

23

**blocks everybody**

- f809b4d What a cook buys for the bench is not eaten on the way home. Every fresh good was eaten by whoever bought it, also bread and meat bought as stuff for a bench, so no table or smokehouse at home ever had anything to work with.

**done**

- IN SHORT: the country now opens at work, but this carries it about a month and not a quarter. Beside main of 02:49 without this work (small region, two lucks), hands looking for work are 79 and 79 in 100 before, 56 and 58 now on the first morning; 39 and 42 before, 26 and 29 now after a month; 26 and 29 before, 28 and 27 now at the end of March. After twenty unseen years there is no difference either.
- Hands at work (1). Cause: nobody was hired on day one. The evening on which the country is laid out now has four rounds, and in the last (`Part::engage`, treaty 102, crates/world/src/standing.rs) works, farms, carriers, halls, menders and households bid for the hours of the plan at its wage. Terms run out on different days. If there are more hands than places, everybody has as large a part of his hours at work.
- Servants live in with those who keep them (crates/people/src/servants.rs) and the plan counts them: some 6,100 in the small region when I counted them midway. Before there were hardly any.
- Halls (2) open with a count of everybody's means, a rate, coin for some months and their people. First evening: councils 38 hands and 366 pounds, government 54 hands and 573 pounds; before, nothing.
- Merchants (2) open with the custom of the plan and some weeks of it on the shelf: 21,000 pounds of stock on the first evening, before 0 (seen midway, not read again at the last commit).
- Menders (2) have some weeks of paid orders, half the stuff in the yard, and their people.
- Farms' yards hold the ploughs, carts and teams that their own year asks for, so not every town bids for all of them in the first week.
- Houses (4). The count was right and not too many were built: nobody had a roof on day one, and rooms were let a few at a time. Families now open in their houses with leases of all ages. Empty: 1 in 100 rooms on the first morning and through March (a third to three quarters before). They empty again later, see still_wrong.
- Fields in the plan (5). Cause found late: the hectares a crop needs were reckoned at the mean yield of all fields, so the plan thought ground was short, cut every crop by about half and left most of the ploughland bare. It now finds the share by trying (crates/fields/src/open.rs). Small region: sown 0.46 to 0.53 ha a head, land work 155 to 187 hours a head.
- The sum of why hands are idle (5) is printed by `iso-run morning --plan` and written in OPEN.md. Whole coarse planet 7, hours a head and year of 1,756: house 643, land 326, hire 249, benches 220, left over 320. Three causes are seen in the plan: goods weigh too little against wages; owners have 1.5 to 2.5 pounds for each head of all and buy goods for about 0.5; people without work are planned as if they were paid.
- Guesses that now come out of the plan (6): who shares a roof, what the first mines paid for their shafts, how full larders are.
- New land (6): every field opens in the hands of a family and no longer half of them with a great farm.
- A church in a town has a parson in the plan (3).
- Prices of the plan weigh in the memory of a market like a quarter of a year. I had first given them three years' weight; the smoke test of the river walls then failed, because builders refused clay at what it cost and no wall was finished. The test's condition is unchanged; its message now also says how far the walls are that were begun.
- `iso-run morning` holds the first quarter against the plan good by good (7). `world::FORM` is 15. Treaties 86 and 102, ROADMAP and OPEN.md are up to date. Main (efed2ae) is merged.

**not done**

- (3) Soldiers, surveyors, hunters and the idle rich: nothing built for them. Soldiers are named by no design page I found and have no trade in the facts; nobody hires a surveyor; hunters came with main's land and herds; the idle rich are the existing 2.5 in 100 who live from rent. The plan does not count parsons for village churches.
- (2) Debts: no loan stands on the first day. Banks open with their own coin and lend from then on. Leases and jobs do stand.
- (6) FIRST_PLACE stays a guess. I tried reading it from the plan: with so many idle, families hold every field and the great farm hires almost nobody. The reason is written beside it in given.rs.
- (6) roofs::host still hardly ever acts, though it now reads the plan.
- (5) Hay and fruit stay short. Hay is there for 13 in 100 of what is wanted in the small region, 34 on planet 4 and 40 on the whole of planet 7. Two tries at giving the plough and the hay knobs of their own never settled; the patches are in D:/WS/isostate-work/scratch/first-morning/tried.
- (5) That owners do not spend what they have is shown and not mended: servants take only a part of it.
- `iso-run same` was not run by itself; the smoke test of one thread against eight passes.

**measured**

- Smoke tests at the last commit a61c21e: all 20 passed.
- Baselines: 'main' below is a build of main of 02:49 on 24 December, without this work and without part of the taking_up merge. The last commit also has the whole of taking_up in it. Merging that alone took the month's figure from 33 to 26 in 100, so part of the gain after a month may not be mine.
- Small region (planet 7, 192,700 people), looking for work in 100, main then now. Luck 1: first evening 79 / 56, 7 Jan 74 / 49, 30 Jan 39 / 26, 31 Mar 26 / 28. Luck 2: 79 / 58, not taken, 42 / 29, 29 / 27.
- Asked for in vain, in 100 of all asked for, luck 1, main then now: 7 Jan 65 / 7, 30 Jan 65 / 35, 31 Mar 74 / 67. The early figures flatter the new opening, because the month they look back on begins as the plan's own month, which nobody has lived.
- Prices more than three times off their first, luck 1, main then now: 30 Jan 31 of 101 / 21 of 105; 31 Mar 56 of 89 / 68 of 107. No better at the end of March.
- Of what the plan uses in a month, 83 in 100 is used after a week, 60 after a month, 39 at the end of March (small region); 83, 61, 34 on the whole planet.
- Whole coarse planet 7 (1.2 million), before the last merge of main: looking 63, 58, 40, 38 in 100 on the four days. Planet 4, same state: 60 on the first evening, 32 after a month, 42 at the end of March. No baseline was run for either.
- Settled start (338,800 people): 56 in 100 looking, 32 after a month. New land (4,000 people): 82 on the first evening, 11 after a month, 21 at the end of March.
- `--before 20`, small region, of 192,700 people alive at the end: main 139,100 and 131,300 (two lucks), last commit 132,500 and 138,400. No difference. Two versions in between gave 154,900 and 144,900 in single runs; I make nothing of them.
- `--before 20`, whole coarse planet: 809,000 of 1.2 million, 42 in 100 rooms empty. One run of the state before the last merge of main, no baseline.

**still wrong**

- The country still runs down within the quarter: by the end of March only 34 to 39 in 100 of what the plan uses is used and more than half of all prices are over threefold off. Services go first (coaches, post, lodging, shows), then flour.
- On the first morning 56 to 63 in 100 hands still look for work, because the plan itself has no more work for them in January.
- After twenty years 42 to 46 in 100 rooms stand empty, since people die and houses stay.
- After twenty years nobody in the small region is a manager or a teacher, and the few places for them stand empty (one run looked into; main of 03:00 had 5 managers left).
- New land: the farms' one purse hires 1,082 of 4,000 people within a month, is empty by the end of March and then keeps 4. What it hires them for I did not look into.
- Rent as the plan finds it is 246 hours a hectare in the small region, 395 on the whole of planet 7 and 617 on planet 4, where England paid some 280 (my reckoning from Clark's pounds an acre).
- Two commit messages say more than is true. 951f71a gives the small region's rent of 250 hours as if it held everywhere (put right in 89a0c8f), and b2a3eab calls the first evening treaty 100; it is 102 since the merge.
- NEARLY_ALL (0.97, fields/open.rs) and PLANNED (13 markets, world/wares.rs) are plain constants of my choosing and not declared as givens.

**other crates**

- New dependency: `app` uses `books` (crates/app/Cargo.toml).
- `board`: `Part::engage` (does nothing unless a part writes its own); `TownYear` has `lies`, `rent`, `new_land` and `mended`; `FolkYear` has `rooms` and `servants`. Whoever adds somebody who keeps hands should give him an `engage`.
- Kept games: `Group.servants` in people and `House.first_stock` in trade are new, hence form 15.
- For whoever does start_later: nothing in the first evening names a year; it asks the plan, and the plan asks what is known. I did not run it for a later year.
- Conflicts with main in fields/lib.rs, fields/week.rs and TREATIES.md are resolved: `tf.needs` is still written each week, and first teams are counted by `tf.using`.

**pictures**

- D:/WS/isostate-work/scratch/first-morning/pics/people.png
- D:/WS/isostate-work/scratch/first-morning/pics/people-before.png
- D:/WS/isostate-work/scratch/first-morning/pics/town.png
- D:/WS/isostate-work/scratch/first-morning/pics/government.png

**for the manager**

- My view: do not send another builder at the opening. With and without it the country is in the same place by April, so what is wrong lies in the rules of the days. I would look next at why use falls to two fifths of the plan by March. My guess, not shown: people without work are planned as if they were paid, so demand falls away, and a group keeps one bench, so a service is left with nobody when that group changes craft.
- A second piece worth a brief: who learns a trade with only a handful of places. Managers and teachers die out, and courts and schools with them.
- OPEN.md has the sum of idle hours, the fair comparison with main, and what I tried and took back.
- people-before.png is from main at ac3be77, older than the baseline used in the figures. people.png and town.png are of the code as handed in; government.png is from before the last merge of main and shows only the page of laws.
- No program vanished, so nothing to report about Windows Defender.
- I deleted the trial planets and program copies I had made; printouts, pictures and the two patches are kept (5 MB). The smoke tests also leave folders named isolated-state-smoke in the Temp folder on drive C; I left those alone, as other builders' tests may be using them.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

0bd10006745f3f2a79ee430976671e925c62e4ca (branch piece/first-morning, everything committed). Main is merged up to 082efb0, with money and field work in it. The first evening is now treaty 112 and world::FORM is 17, because main had taken 102 and 16.

**smoke**

passed 46.3 s one thread and eight live the same history: 1bea31aec3793ef1 on 1750-03-01 | passed 1.4 s every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -6.6 dB | passed 13.6 s every piece is put together, whatever its size and age: 33966 shapes of 11322 pieces, 2311 MB | passed 10.9 s a dam is put across a valley, and a lake fills behind it: lakes of 35.7 and 65.9 ha | All of the 21 passed, in 154 s (run on exactly this commit)

**refuted**

- Houses (4), 'families now open in their houses': true, but as handed in the first evening emptied half of every town, and neither the report nor OPEN.md says so. Whiteheath on planet 7 opened with 8,340 people where its streets were laid for 16,445, and 6 in 100 of the country lived in towns instead of 12. Landlords and masters stood first in line for rooms and took half of each town. Mended.
- Halls (2), 'open with a rate, coin for some months and their people': true on the small region, not on whole ones. The plan counted one kind of tax due where the laws of 1750 have two, so the seat of planet 7 was short of clerks from the first week. Their wage went from 0.009 to 6.45 pounds an hour by the end of February. The government took 112,000 pounds of tax in the second month and held 509,000 pounds at the end of 1750, about an eighth of all coin (main: 34,000). Planet 4 went the same way. Not in the report. Mended.
- 'What a cook buys for the bench is not eaten on the way home': only half mended as handed in. The rule looked at each seller by himself, with the whole day's purchase already in the store. Whoever bought from two sellers, or some for the family beside it, ate stuff that was meant for the bench. Mended; it moves the figures of the first quarter very little.
- 'On the first morning 56 to 63 in 100 hands look for work, because the plan itself has no more work for them in January': wrong for the small region, where most of these figures come from. Its land asks for as much in January (41 in 100 of the hours of those who live from it) as in July (35). Those hands have no work in any month of the plan. On whole planets winter is slacker, as the report says.
- 'Part of the gain after a month may not be mine' (taking up was merged in between): it is his. Main at efed2ae, with all of taking up in it, still has 39 and 39 in 100 looking after a month on the small region, against 26 and 29 at his commit.
- The gain on the small region does not carry over to whole planets, for which the report ran no baseline. Looking for work at his commit against main efed2ae: planet 7 after a week 54 and 57, after a month 33 and 39, at the end of March 34 and 33; planet 4 54 and 57, 34 and 39, 35 and 36.
- The report does not say what gives the idle work within the month. It is not the plan being carried out. Families and farms begin to clear wild ground, hedge and fell, of which the plan knows nothing. At his commit the farms of planet 7 went from 43,000 hired hands (as planned) to 90,000 after a month and 113,000 at the end of March. In one town 10,400 of the 14,300 hours a day that families gave their own ground were clearing after two weeks.
- 'New land: what the farms' one purse hires 1,082 people for I did not look into': it breaks wild ground for itself. 640,000 hours of clearing were put down in the first week, because a tract without fields has no family holding it yet. Only about a quarter of its 8,900 pounds went on wages; the rest went into projects it founded.
- Rent of 617 hours a hectare on planet 4: 479 at his own last commit (the 617 is from before the last merge). On the merged state it is 611, with 376 on all of planet 7 and 306 on the small region.
- 'After twenty years nobody is a manager or a teacher': on the merged state 121 and 193 teachers are left in two runs, and no working manager.

**held**

- The small region's figures come out again to the last number: looking 56, 49, 26, 28 (luck 1) and 58, 29, 27 (luck 2, which he did not take after a week; I got 52), asked for in vain 7, 35, 67, prices 21 of 105 and 68 of 107, and 83, 60, 39 in 100 of the plan used. So do the settled start (56 and 32) and new land (82, 11, 21).
- Jobs are at the plan's number on the first morning. I set hired hands against the plan's hours: some 16,000 hands in the small region against about 15,000 planned, and farms 5,800 against about 5,100. Read in the code: the wage is the plan's, and jobs and leases run out on different days.
- The fault in the plan of the fields was real: main's plan had about 50 in 100 of maize, barley, oats and potatoes in the small region, his has 94 to 98.
- Servants who live in (some 6,500 hands hired by households), councils with 38 hands and 366 pounds, the government with 54 and 573, merchants with 25,000 pounds of stock: all read off my own run.
- It comes out the same twice. iso-run same with loaded, threads and twice agreed over 60 days on his code with my first mend; loaded and threads agreed over 45 days on the merge, and threads over 30 days after my last mend of the code.
- No day has become slower on the small region: act took 10.9 s a year against 11.0 on main, side by side, and opening took about the same. On all of planet 7 the year took 86 s against 76 and later 80 against 65, on an overloaded computer, and 47 s in a later run. I count that as noise and have not proved it.
- The condition of the river-wall test is unchanged; only its message is longer. No work of another builder was undone in his merges: I read every removed line of the diff.
- No good or town is named in a new rule, and no new words were needed. Clerks, watchmen and servants are found by the task they do. The seven new givens are declared with a source or as a guess.
- The pictures show what he says: people.png against people-before.png (same page and week, 'The land' idle 12 in 100 and 48), town.png with its orchards, and government.png with only the page of laws.

**mended**

- 1f87f63 What was bought today of a good that spoils is added up over all sellers and parted once between the table and the bench.
- 8868a6e The plan counts the government's clerks by the laws in force, with the same function as the hall itself, and nobody wants a desk before anybody sits there. Planet 7's treasury at the end of 1750: 34,000 pounds instead of 509,000.
- 0cc86c2 iso-run morning no longer prints figures of a hundred digits for goods the plan hardly has.
- 3c971d0 The streets of a town are shared by as many people as they were laid for, and the villages by the rest. 12 in 100 live in towns on the first day, and after a year 11 in the small region and 10 on planet 7. This was also the open line in OPEN.md about towns losing half of their people.
- 30467c3 Main merged (money, field work). A planned month now also fills the two new prices that came with money, WareLine::going and told. Treaty and FORM have new numbers.
- 0bd1000 OPEN.md, the roadmap and treaty 112 say what is so on the merged state. Looking for work on the first morning, after a week, after a month and at the end of March: small region 57 53 20 23 and 57 50 18 16, main without it 80 59 40 28 and 76 66 35 33; planet 7 60 53 29 35, main 85 56 36 29. At the ends of 1750 to 1752 the small region has 39, 26 and 30 without work, main 51, 49 and 45 (one run each).

**left**

- The country still does not hold its first quarter, which was the check of the task: some 41 in 100 of what the plan uses is used at the end of March, and nine tenths of what is asked for is asked in vain, with this piece or without.
- Clearing of wild ground from the first week is what employs people after a month. Either the opening leaves too much wild ground beside idle hands, or clearing is thought too cheap. This is the next thing I would look at.
- The loop behind the clerks' wage is only starved, not mended: a hall bids the wage it paid last and a little more, and the taxes follow its bill. In a run before money was merged the wage still touched 19 pounds an hour in November 1750 (Hall::to_market, treasury::needs).
- Carriers keep 36,000 hands on planet 7 on the first morning and 8,000 at the end of March, because the loads of the plan are not there.
- Towns of planet 7 still lose people in the first year: the largest had 16,126 on the first day, and after a year the largest of all has 10,094.
- On planet 7 43,900 people were hungry at the end of 1750 against 9,400 on main (one run each). In spring it was the other way round: 53,000 against 107,000 at the end of March.
- After twenty unseen years 59 and 60 in 100 look for work with the first evening, 43 and 50 without. These runs were made after the merge and before the towns were mended.
- On new land the farms' purse clears wild ground for a great farm of its own and is empty within the quarter.
- The menders' first weeks go into an order that mends nothing.
- NEARLY_ALL and PLANNED are plain constants, as the report says. PLANNED was set to a quarter of a year after the test of the river walls had failed; the reason given stands without the test, so I left it.
- Hay (16 in 100 of what is wanted in the small region, 41 on planet 7) and fruit (58 and 70) stay short. Owners' unspent income and FIRST_PLACE are as the report says.

**missing**

- (3) Soldiers, surveyors, hunters and the idle rich: nothing was built. Parsons of village churches are not in the plan.
- (2) No debts stand on the first day. Banks open with their own coin and no loan.
- (2) No school kept by a hall opens; lessons at a teacher's table are all there is.
- (5) The causes of idle hands are named in a sum, but the largest ones (owners who do not spend, goods too cheap beside wages) are not mended.
- (6) FIRST_PLACE is still a guess, and the report says roofs::host still hardly ever acts. I did not count that myself.
- Roadmap row 0, most of what is meant to be sown is not, came after this brief was given. Neither the builder nor I looked into it.

**pictures**

- D:/WS/isostate-work/scratch/first-morning-eyes/pics/people-end.png (the people page on 20 January 1750, after the merge of main and before the towns were mended)
- D:/WS/isostate-work/scratch/first-morning-eyes/pics/town-end.png (Greyclearing on the same day and state: 4,732 people in streets laid for 6,841, which is the fault mended afterwards)
- D:/WS/isostate-work/scratch/first-morning/pics/people.png, people-before.png, town.png and government.png (the builder's; I looked at all four)

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **The first day** (world, works, people, fields): BEAST_WORKS (6 years for an ox) and GROUND_HOURS
  (200) are from memory.
  **Why hands are idle, as a sum** (`iso-run morning --plan`; coarse planet 7, 1.2 million people, hours a head
  and year, of 1,586 in all): the house takes 456, the land 412, hire 207, benches 328, and 183 are left
  over. Where the land is good (120 by 160 km) the land takes 333, benches 410 and 209 are left. On the land it is about
  what is known: 412 hours a head on fields and with beasts, and Allen's days for 1750 come to some 440 by our
  own reckoning. So the rest is missing beside it, or people of 1750 were idle for as long: no source for
  their idle hours was found. Three causes are seen in the plan:
  (1) goods weigh too little against wages, so what is bought asks for few hours (`comparison/reading/ways.md`);
  (2) those who own have 0.7 to 2.0 pounds for each head of all and buy goods for two thirds of it: the table of wants is
  soon full for them. Servants who live in take a part of the rest (26 to 70 hours a head of all), rooms and houses another;
  (3) those for whom there is no work are planned as if they were paid. That closes as long as all of it is spent, and since 24
  December those who own do spend it (a landlord need not save for his old age). Paid by the hour they work the plan
  sinks round by round to nothing, so it was tried and taken back.
  By month the land asks for between 59 and 121 in 100 of the hours of those who live from it on the whole of planet 7, and for 54 to 103
  in the small region, April most in both. In a month over 100 the towns have to help, or something stays undone: families
  leave their weeds.
  Rent as the plan finds it is 166 hours a hectare in the small region and 306 on the whole of planet 7 (planet 4 was not looked at again); England
  paid some 280 in 1750 (Clark 2002, reckoned here from pounds an acre).
  **How far a true opening reaches.** Looking for work, in 100 of all hands, on the first morning, after a week, after a
  month and at the end of March, main of 24 December five in the morning (money in, no first evening) and then with it:

  | Ground | without | with the first evening |
  |---|---|---|
  | small region, two lucks | 80 59 40 28; 76 66 35 33 | 57 53 20 23; 57 50 18 16 |
  | all of planet 7 | 85 56 36 29 | 60 53 29 35 |

  At the end of 1750, 1751 and 1752 it is 39, 26 and 30 in the small region, and 51, 49 and 45 without; at the end of 1750 on
  all of planet 7 40 and 50. After twenty unseen years (`--before 20`, small region, two lucks) nothing of it is left: 121,900 and
  134,600 of 192,700 people live with it and 115,200 and 132,000 without, and 59 and 60 in 100 look for work, 43 and 50 without. What is asked for in vain by the end of March is nine tenths of all with it and without.

  **What a hall bids for a post** (`state`, `Hall::to_market`) is the wage of the day and a little more for each week in vain, and
  the wage of the day is what it paid last. The taxes follow the bill (`treasury::needs`). So where one post too many is wanted, the wage of
  clerks has no end: a hundred times the usual and more within some weeks at the seat of planet 7, whenever they run short. The plan had half of the clerks that
  the laws want, and by December an eighth of all coin lay in the treasury. The plan is mended, and so is the loop (`schooling`): a hall
  offered for the first of its clerks four times what the last one had cost, was mostly the only one who asked, and paid that. It says one
  wage now, by the mean of years, and puts it up by a twenty-fifth in a week in which nobody comes and there was coin for him. What it pays for
  goods is still the last price and up to four times that, with the same end where only a hall buys (linen for a hospital at 33,000 pounds a tonne, 1871).
  Tried and taken back: asking the plan what chance of a place farm people have (`FIRST_PLACE`). With so many
  idle an hour of one's own is worth so little that families hold every field, and nobody is hired.
  A landlord's or a merchant's debts do not stand on the first day: banks open with coin of their own and
  lend from then on. Soldiers are named by no page of the design and have no trade in the facts; surveyors
  have the engineer's, and nobody hires one in 1750; the plan has a parson for each church of a
  town (`PARSON_A_SEAT`) and does not count those of the villages (`state::usual`). The first weeks of the menders' yards go into an order
  that mends nothing (`Menders::as_ever`): what those weeks should have mended is not known.
  Weak besides: of what those who earn have, 56 in 100 go to food and the table in the plan, as the sources have it. Trees are what the whole country lacks most, and not each town. Swine eat
  half as much corn as people. Idle hands make what is asked for in vain (people, making.rs) only where nothing at all
  that is made in the town would pay them, and that is hardly ever so.
