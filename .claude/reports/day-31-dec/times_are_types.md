# times are types

## What the builder said

**commits**

- 635dd20d5 The types ByDay, ByWeek, ByMonth and ByYear in crates/base/src/rate.rs, on every page of the board, in what books, cost and the calls hand on, and in the record. Same history to the last bit.
- ebdedd254 The constants for the lengths of a week, a month and a year that came to the same to the last bit are now those of base::rate. Same history.
- 250aac0de The plan of the first day (board/src/opening.rs), the two pages of the fields and the traffic measures of the record are typed. Same history.
- 525ca2bed A screen hands a figure over as it is and names only what there is so much of; 'a year' follows from the type (base::Counted). Treaty 'So much in so long a time' added without a number, treaty 19 corrected. THIS IS THE COMMIT UP TO WHICH HISTORY IS THE SAME TO THE LAST BIT.
- 836df6fec Mend: learned people wanted in vain are counted at one market, not at all markets of a month
- 25e747713 Mend: an attorney who would be a banker counts each refused borrower once
- 00b207826 Mend: what a wage buys goes by working days, not by 365 days
- cabd00a53 Mend: a founder who wants to hire one room can find one; one empty room used to count as 0.99 of a room
- 5ab2503d6 One sum for one turn: the differently rounded doubles of the same turn are gone; only last bits change
- 41d45c3c2 Merge of main as it stood at f858dca07 (two pages of text)
- 6d34d0ef0 Mend beside the task, in ways/src/line/mod.rs: a carter whose track turns out too steep looks closer instead of getting no track
- 578f3cde0 Mend: the months of study asked for in vain are no longer added to the heads of the students
- c2392cd90 LAST, so that it can be left out: a month is a twelfth of a year (30.42 days) and a year has 365 days everywhere

**done**

- Types. Cause: the board told rent of land by the year, rooms by the month and poor relief by the week, all as the same bare number, and only a comment said which. Now each is a type round f32, f64, Amount or Coin. Two of one kind add up; a week and a year together do not compile, which a compile_fail test on the page shows. In a save it is the bare figure.
- Record. A measure either stands (Measure::new) or passes, always by the year (Measure::passes), and the unit follows from which it is. Traffic was labelled in tonnes although it is tonnes a year; its unit is now tonnes a year.
- Screens. Where a typed figure is shown, the unit is no longer written beside it. The poor relief on the government page was told with a year of 52 weeks and is now told with 365 days, three parts in a thousand more.
- Read wrongly and mended: (1) state/chores.rs added up the hours of doctors, clerks and engineers lacking at all markets of a month and took them for people lacking today, about 4.3 times too many. (2) banks/found.rs did the same with refused loans, although banks/together.rs always took one market of the same figure.
- Read wrongly and mended: (3) people/town.rs multiplied hours per working day by 365 instead of 313, a sixth too much; it is shown beside the first year of the country, which was as much too high, so the reader sees no difference. (4) works/premises.rs asked whether at least one room is offered and got 0.986 for ever where one stood empty. (5) state/visits.rs added months of study to heads of students, and only people who already live there as students ask for them.
- Lengths, last commit. The board had months of 30 days, the record 12.17 months a year, the works months of 4.345 weeks, builders, banks and relief years of 52 weeks, farms months of 30.4 days and 4.35 weeks. There is one length of each now. What is done every thirty days, such as the rent of rooms, is still done every thirty days: that is a schedule.
- Found because the lengths commit failed a smoke test (565 of 633 villages with a way to market, where the test wants nine in ten). The cause was older: the line finder took a track after a look from afar, found it too steep when it worked out its heights, and then gave no track at all. One such lane cut off 45 villages. It looks closer now. In the same test 608 of 633 villages have a way (583 before), and 1,019 of 1,033 where all land is settled (1,012 before).

**not done**

- Inside the first-day plan, hours a head (HandHours, SpentHours) and the farm calendar (LiesYear) are still bare figures by the year. They only meet others of their own kind.
- 53 places outside base and ui, of the 114 I began with, still write Unit::PoundsAYear by hand. Most are figures that a crate keeps for itself as bare numbers by the year (cards of works, builders and towns), or units of graphs.
- Interest rates, hours on a working day, prices, wages an hour and lengths of time have no such type, on purpose; the treaty says so.
- planet/src/ice/sheet.rs line 60 still has a month of 30.4 days. Changing it would change every planet, so I left it.
- Whole-number schedules (every 7, 30 or 365 days) and a few whole counts of 52 weeks stay written out.
- I did not make a branch on the old game in the hot lands: nothing here needed a large country to be shown.

**measured**

- Same history: tools/alike.sh with the program built from 02e8d2d71 against the builds behind 635dd20d5, 250aac0de and 525ca2bed: the same to the bit in all eight countries (planets 5 and 7 with luck 1 and 2 for one year, one year from 1900 and one from 1990, small countries over 8 and 14 years). Printouts: D:/WS/isostate-work/scratch/times-are-types/alike1.txt to alike3.txt.
- Smoke tests: all 61 passed at the last commit (tools/prove.sh tat-final) and all 61 passed at 578f3cde0, the state without the last commit (check-mended.txt).
- Everything against the old program, five years, six kinds of luck, cool country (planet 5): wild share of the land 39.2 to 39.7 per cent (t 3.1, marked worse), purses that stand per living 2.13 to 2.19 (t 3.7, marked worse) and stores 2.14 to 2.20 (t 4.0, marked worse). No other figure was marked as more than luck. Hungry people, mean of the years, 1,722 to 2,483 (t 1.0, mostly one kind of luck).
- Everything against the old program, five years, six kinds of luck, planet 3: rooms in the streets 66,464 to 68,234 (t 2.8), promises that stand per living 26.13 to 24.55 (t -3.4, marked better). Hungry 1,000 to 920 (t -0.2).
- The last commit alone, held against the program just before the two later mends, same twelve lives: one figure beyond luck, a room in the streets on planet 3 at 0.70 instead of 0.67 pounds (t 4.1), and 0.57 instead of 0.58 in the cool country. With some fifty figures in two countries, one such is about what chance gives.
- The first four mends and the last-bits commit against the old program, same twelve lives: in the cool country 13.4 instead of 14.1 per cent have their work in a town (t -2.8, marked worse) and a new room has to bring 0.62 instead of 0.66 pounds (t -2.9); on planet 3 nothing was marked.
- Villages with a way to market on the first morning, half settled land, planets 2 to 6, before the lane mend: 3,681 of 3,880 without the lengths commit and 3,694 with it. So the lengths commit did not lose lanes as a rule.

**goals**

Nothing that I would call a change, and none was the aim. Over five years and six kinds of luck, against the old program: land under the plough 290,127 to 287,507 hectares in the cool country and 210,472 to 209,656 on planet 3, both within luck; the wild share in the cool country is 0.4 points higher, which the tool calls more than luck. Ideas that some town knows (8) and that somebody works by (3) are the same in both. Works at work 3,627 to 3,580 and 3,537 to 3,596, and invested 2.9 to 2.8 per cent and 4.7 to 4.8 per cent of all that is made, all within luck. People living off the land 38.6 to 38.5 per cent and 34.5 to 34.7 per cent, within luck. In the one year from 1900, one life only, people in towns went from 50.5 to 51.5 per cent.

**same history**

False

**changes what is kept**

False

**weak**

- same_history is false for the whole branch because of the mends and the last commits. Up to and including 525ca2bed it is true.
- Harder to read in places: some 250 lines outside the developer's tools now carry `.0` or `.to_f64().0` where a figure is taken out of its type to be multiplied by a price or a share. The conversions themselves read better than before. Whoever writes `.0` can still go wrong; the type does not stop that.
- The 0.4 points more wild land in the cool country were positive in five of six kinds of luck. The lengths commit alone gives 0.5 points there (t 2.1). I did not look for the cause.
- That a refused borrower asks for the same pounds again at the next market I took from how the board describes such figures and from how banks/together.rs reads them. I did not follow single borrowers.
- The closer look for steep tracks costs a second search where the first one fails. I did not measure its time by itself; thread seconds a day were 2 to 9 per cent higher in five of the six single lives and slightly lower in the sixth, with other work going on on the computer.
- The five mends of misreadings were weighed together and not each by itself.
- I looked at three pictures (government page, traffic map, card of a works) and not at every page that shows a typed figure.

**elsewhere**

- crates/first_day/src/laid.rs line 33: the result of laying an old road or lane is thrown away (`let _ =`). None was refused in the region I looked at, but a refusal would go unnoticed.
- After the mend 25 of 633 villages in the half settled region of the smoke tests still have no way to their market. I did not look into those.
- Seen on a picture, planet 7, June 1752: the works Hartman in Orchidlanding has 98 people at work, uses 1.4 per cent of its capacity for want of woollen yarn, and loses 1,221 pounds a year (crates/works). I did not look into it.

**ready**

True

**pictures**

- D:/WS/isostate-work/scratch/times-are-types/pictures/government.png
- D:/WS/isostate-work/scratch/times-are-types/pictures/works.png
- D:/WS/isostate-work/scratch/times-are-types/pictures/traffic.png

## What the second pair of eyes said

**commits**

- ccaae59b0 Three lengths of a month that were still thirty days (fields/src/prices.rs, fields/src/yards.rs, banks/src/papers.rs) follow base::rate, and comments and treaties that said 'the last thirty days' say a month. It belongs to c2392cd90: whoever leaves out that commit leaves out this one too.
- 4454197ed Merge of main: version 0.18.35.
- eb1875e5c The treaty 'So much in so long a time' says that what is done every 7, 30 or 365 days is a habit and no length of a month; two developer's tools (morning.rs, gaps.rs) follow the month of the board. No rule changes. If c2392cd90 is left out, look at this one as well.
- 30686e0db Merge of main: HANDOVER.md only. This is the head.
- Before mine, by the builder: 635dd20d5, ebdedd254, 250aac0de and 525ca2bed (types, same history), 836df6fec, 25e747713, 00b207826, cabd00a53, 6d34d0ef0 and 578f3cde0 (mends), 5ab2503d6 (last bits), c2392cd90 (lengths of month and year).

**done**

- Cause: three rules still had a month of thirty days after the commit that gave everybody one length. The worst was known_for in fields/src/prices.rs, which has to run in as the month of the board fades; the board now fades by 30.42 days and it went on with 30. The other two were the stuff that a farm yard wants for a month and what a rising house still costs in a month. All three now take rate::MONTH. The difference is about 1.4 in 100 of each figure. I did not weigh this commit by itself, only together with the whole branch.
- The page general.md, the treaty on a year's loads and some fifteen comments still said 'thirty days', and crates/world/src/wares.rs explained the old sum (7/30). They say now what the code does.
- In the developer's tool `morning`, thirty days of the plan were held against a month of the board. It is a month on both sides now.

**not done**

- I did not put the piece on the old game in the hot lands. Nothing here needed a large country to be shown, and the types were proven on 25 years of a small one.
- I did not follow single borrowers through a run. I read the code of those who ask for loans instead (see held).
- I could not clear away everything I made: the command that deleted it was refused by the permission check, and I did not try another way. These may go: the seven programs *.exe and runs/keep-1751.* in D:/WS/isostate-work/scratch/times-are-types/eyes, and D:/WS/isostate-work/proofs/tip1, D:/WS/isostate-work/proofs/main (only my lives lie in it) and D:/WS/isostate-work/proofs/alike/main-types-106488. The second worktree that I built the old programs in is gone.

**measured**

- Same history: tools/alike.sh with programs that I built myself from f858dca07 (the main it branches from) and 525ca2bed, in eight countries the builder had not used: planet 7 luck 3 and planet 3 luck 5 (2 years each), cool country luck 6 (2 years), new land on planet 2 luck 3 (3 years), full land on planet 6 luck 4 (1 year), 60 by 80 km from 1900 on planet 5 luck 3 (3 years) and from 1960 on planet 7 luck 2 (1 year), 40 by 60 km on planet 5 luck 7 (25 years). All eight the same to the bit. Printout: D:/WS/isostate-work/scratch/times-are-types/eyes/alike-eyes.txt.
- Cost of the types, same runs, same history: between 0.986 and 1.017 times the seconds of the old program, so nothing that can be told from noise.
- Whole branch up to 4454197ed (tip1; after it come only words, two tools and HANDOVER.md) against f858dca07, five years from 1750, kinds of luck 7 to 12, cool country: under the plough 286,964 to 292,534 hectares (t 1.1), wild 39.4 to 39.1 per cent (t -0.9), works at work 3,580 to 3,563, invested 2.7 and 2.7 per cent, people in towns 10.4 to 10.5 per cent, hungry 1,161 to 1,276 (t 0.6), thread seconds a day 0.1854 to 0.1806. Marked as more than luck: 365 fewer rooms given up in the streets (t -3.4).
- The same on planet 7 (hard ground), luck 7 to 12, five years: under the plough 99,744 to 97,787 hectares (t -1.2), works at work 1,636 to 1,623, people in towns 16.0 to 15.8 per cent (t -1.2). Marked: invested 5.1 to 5.6 per cent of all that is made (t 3.2, better), hungry 138 to 64 (t -3.4, better), homes use 6.53 to 6.40 pounds a head (t -3.0, worse; in the cool country it went the other way, 6.89 to 7.13, t 2.3). Thread seconds a day 0.1511 to 0.1429.
- Begun in 1900, planet 5, 80 by 100 km, three years, against f858dca07. Luck 1 to 4: under the plough 204,762 to 193,920 hectares (t -2.7). Luck 5 to 10: 186,774 to 186,665 (t 0.0), so that did not come again. People in towns 43.5 to 42.7 per cent (luck 1 to 4, t -1.2) and 45.7 to 44.5 per cent (luck 5 to 10, t -2.1). Rooms in the streets, luck 5 to 10: 249,984 to 242,887 (t -3.2, marked); luck 1 to 4: 1,622 more (t 0.3).
- New land, planet 7, four years, luck 1 to 4: hungry 87 to 213 (t 1.7), under the plough 3,963 to 3,664 hectares (t -1.7), invested 4.5 to 3.1 per cent (t -1.6). Some 4,850 people; nothing marked.
- The second, closer look for steep tracks, counted with a program that I had made to print it (at 578f3cde0, two years from 1750). Planet 5 luck 1: of 1,390 looks 80 found nothing at first, 6 of these had a track after the closer look; first looks 5.17 s in all, second looks 0.13 s. Planet 7 luck 3: 903 looks, 26 and 3; 3.27 s and 0.17 s.
- Smoke test of half settled land: 608 of 633 villages have a way to their market on the first morning, and 1,019 of 1,033 where all land is settled. Both are the builder's figures again.

**goals**

"Land taken in, technologies used, works built and people drawn out of the fields: from 1750 I find no change that holds over both countries and other kinds of luck, and none was the aim. On planet 7 investment was half a point higher (5.1 to 5.6 per cent of all that is made, luck 7 to 12) and in the cool country the same. Ideas that some town knows (8) and that somebody works by (3) are the same in both countries. In a start of 1900 about one point fewer people live in towns after three years, over ten kinds of luck; see weak."

**same history**

False

**changes what is kept**

False

**weak**

- In a start of 1900 the share of people in towns fell in eight of ten kinds of luck, by 1.0 point on the mean (t about -2.5 by my own sum over both groups). With some forty-five figures in five tables one such is about what chance gives. I did not look for a cause and cannot say which commit it would be.
- The mends were weighed together with the lengths of the months, by me as by the builder. What each does alone nobody has measured.
- All weighing was done before my last commit of words and tools; the rules are the same since.
- The room mend rounds what was offered to the nearest whole room, so a room that has stood empty for about three weeks counts already. I think that is right, but it is a choice.
- `.0` takes a figure out of its type without a word. I went through all such places on the pages of the wares, works and flows outside the tools and found none read wrongly; in people, fields and trade I read the changes and not every line around them.
- The compile_fail test on the page runs with `cargo test -p base` and passes. No smoke test runs it, so nobody would notice if it stopped to hold.

**elsewhere**

- tools/weigh.py makes missing planets with the program BEFORE only (`planets(program(before), ...)`). Main raised the version from which files are read to 0.18.35, so the newer program found none that it could read, several copies made the same planet at once, and one life stopped with 'this cannot be read'. Lived again it went through. Whoever weighs 0.18.34 against a later version will meet it.
- Start of 1900, planet 5, 80 by 100 km, luck 5 and 6: students fall from about 550 and 470 in 1900 to between 6 and 18 in 1903, in the old program as in the new one. It goes with line 6 of open/FIRST.md (doctors die out).
- crates/first_day/src/laid.rs line 35: the result of opening an old way is thrown away (`let _ =`), as the builder says (he wrote line 33). I read it and did not count refusals.
- Money page, planet 5, June 1751: beside 'Pensions, relief, family' the share '1 in 3,300' breaks into two lines and runs into the sum (crates/screens/src/pages/money.rs). It was so before this piece.

**ready**

True

**head**

30686e0db1 on piece/times-are-types (git log shows 30686e0db)

**smoke**

"passed  359.7 s  a country that is given what it lacks founds a company, pays for a railway and opens it: 37 km, founded 1750-06-16, begun 1750-12-13, opened 1752-04-19; 133.3 t and 135.3 people a day so far / All of the 61 passed, in 543 s; one after another they are 1360 s / exit 0 at eb1875e5c. The head 30686e0db differs from eb1875e5c in HANDOVER.md only, and the program built from it is the same file to the byte (md5 941c03a41c367c9a48bca376fc843efc), so I did not run them a third time."

**refuted**

- 'There is one length of each now.' Three rules still had thirty days (see done). They follow now. What is left: GLIDE_DAYS = 30 in crates/ways/src/given.rs, which only smooths a figure by the day, so I corrected its reason and left the number; and 30.4 in crates/planet/src/ice/sheet.rs, which the builder named.
- '0.4 points more wild land in the cool country' and '13.4 instead of 14.1 per cent have their work in a town', both marked worse over luck 1 to 6: with luck 7 to 12 they are -0.3 points (t -0.9) and +0.3 points (t 0.9). It was luck.
- '2 to 9 per cent more thread seconds in five of six lives', with the closer look for tracks as the suspect: with luck 7 to 12 the new program was 2.5 per cent quicker in the cool country and 5 per cent quicker on planet 7, and the closer look costs under a tenth of a second for each year lived.
- 'Same history' in the short form of the report is false for the branch, as the builder says himself. Up to 525ca2bed it is true.

**held**

- The types change no history up to 525ca2bed: eight more countries, other luck, from 1900 and 1960, new and full land, 25 years, all the same to the bit.
- What is kept does not change: a world put away by the old program in 1751 was taken up by the old one and by the typed one, and both came to the same marks after a year. The newest program reads it too.
- Screens: twelve pages of one country (town, group, firm, bank, tract, road, wheat, goods, people, money, graphs, matter; planet 5, June 1751) from the old and the typed program are the same picture to the last point.
- A week put to a year does not compile: the test on the page runs and holds.
- Refused loans were counted 4.3 times: works, farms, builders, the state, and families with a field or a house to pledge all ask again at every market on which loans meet, for as long as they lack the coin. So one market is the right figure.
- Learned people lacking and students: hours are asked for again at each weekly market, and months of study only by groups that already live there as students (people/src/learning.rs line 72). Both were counted too often.
- What a wage buys: the hours of a day are those of the year over 313 working days, so 365 was wrong; it is only shown beside the first year, so no reader sees a difference.
- The room mend: the old sum came to 0.986 for ever where one room stood empty. That follows from 30 against 30.42 days.
- The lane mend mends the cause: a track taken from afar came to nothing when its heights were worked out. 608 of 633 villages have a way, as claimed.
- No coin, goods or hours come from nowhere: the smoke tests on food, matter, promises and purses pass, and leases, jobs and dues are still reckoned by the days that have gone (books/src/deal.rs).
- Every field of the board whose comment names a day, week, month or year has its type, but for those named under missing.

**left**

- The one point fewer people in towns in a start of 1900 is not explained (see weak).
- 25 of 633 villages in the half settled region still have no way to their market. Neither the builder nor I looked at why.
- GLIDE_DAYS in crates/ways/src/given.rs is still thirty days beside a month of 30.42. It does no harm where it is used.

**missing**

- 49 lines outside base and ui still write Unit::PoundsAYear by hand (some of them in the developer's tools), for example in screens/src/pages/people.rs, goods.rs and good_card.rs. The brief wanted the unit to follow from the type wherever the record, the screens and the maps tell a figure.
- On the board WishStep (pounds a year or pounds for a measure, depending on the good) and the private figures of Quote in hearing.rs are bare numbers. The second turns them back into months itself, so nobody else can read them wrongly.
- In the plan of the first day the hours a head, the farm calendar and what somebody at rest lives on (Households::at_rest) are bare figures by the year.
- Whole counts of 52 weeks are still written out in world/src/wares.rs, fields/src/tools.rs and the developer's market tool. They count markets, so I think they are right.

**pictures**

- D:/WS/isostate-work/scratch/times-are-types/eyes/pics/sheet-tip2.png
- D:/WS/isostate-work/scratch/times-are-types/eyes/pics/sheet-types.png
- D:/WS/isostate-work/scratch/times-are-types/pictures/government.png
- D:/WS/isostate-work/scratch/times-are-types/pictures/traffic.png
- D:/WS/isostate-work/scratch/times-are-types/pictures/works.png
