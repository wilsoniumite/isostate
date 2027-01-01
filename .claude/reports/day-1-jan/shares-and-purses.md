# Shares that a small purse can buy, and public purses that give back

Built and read a second time in the night to 1 January 2027, merged the same night (brief `shares-and-purses.md`, `world::FORM` 81). In short: in a new land some hundreds of hands are in works by 1784 and 1,600 to 2,100 by the end of the century, where `main` had a few dozen to 1,400; no council and no government keeps a hoard. The price, seen with six kinds of luck in an old country of 1750 to 1775: homes use 7 in 100 less, 2.5 to 2.7 in 100 more die, a quarter to a third fewer rooms are finished, and works are less busy. The likely cause is founders who reckon with too many buyers, which is a step of its own in the order of work.

## built

**commits**

- e55ed8a4b (tag ready/purses-1): a council that hears a dearer price asks again whether the house is worth it; four unit tests
- 9097b96dd (tag ready/purses-2): what comes in on a debt that was marked down is taken off what the bank has lost; two unit tests. Changes what is kept
- 77f1399f8, 617d06291, 2571a7cac, 279d194bc: tools only, picked from look/money-that-stands-judge (iso-run coin writes paid.csv, works.csv, ended.csv and --state-at; tools/money.py, tools/whose.py)
- 4c3b2ea5d: the least share. A home joins when its part is worth the hours that it costs (cost::Part), and a firm pays papers for homes and not for groups. Changes what is kept
- d3dd8b018: a public purse that needs nothing more gives back what is over, one sum for councils and the government (hall::Raises, Hall::back); treaty, town card, News. Changes what is kept
- 0bc0ce381: the government lends and borrows from cost::least_deed up, and not from one pound
- 6c5a2ff1c and 0641d5399: the News of what is given back comes once a year; an unused function goes
- 8b2f93ebd: no more houses are begun along a lane out on the land than have their front on it (a plain fault in towns, met by a smoke test)
- ff4226755 and cf8d76aaa: a bank that is gone, or that shut with its town, names nobody as turned away who is no more (a plain fault in banks, met by a smoke test)
- 65adb8329, 60b924b2d, 790b5c5ae, 38cb2c6a6: the pages open/money.md, OPEN.md and open/FIRST.md
- 891b93bcb, 0e8aa60cc, 53ff47566: main taken in, the last time with the one door for works. Head 38cb2c6a6 stands on main c467d0a93

**done**

- A council that asks again. Cause: `start` in state/src/build.rs wrote the mason's new sum into the wish and nobody asked what the house was worth. Change: one measure (`sum_of`) is used on the day of choosing, once a year at the prices of that day, and whenever the mason names more. What is not worth it is dropped, what was laid by is free again, and the News says so. What the law orders stays ordered. Seen after: in new_land luck 1 on 5 October 1767 Larkbay gives up water works that would cost 12,164 pounds and not 57.45. Under main it would have saved for them.
- A banker who writes back. Cause: of 100 pounds owed and 60 counted on, the 40 marked down stayed a loss for ever, also when all was paid. Change: the note of a loan keeps what was owed at the last look. Payments come first out of what was counted on, and what comes beyond that comes back, at the next look or when the loan ends. What is let go is no payment. Proven by two tests; no figure of a run is promised.
- The least share. Cause: 880 hours of pay were asked of the mean home of a group. Change: a day when one joins (10 hours, for which as much is asked as for coin laid out) and two hours a year for the papers. `to_spare` takes the least part as an argument, and the week, the line on the board and the founders all call it. The three sums in pounds in works/src/found.rs became the same part. joint_stock makes the hours a tenth. A firm pays papers for the homes that have a part. My first count of these homes was too high: lawyers sold 42,000 hours in one land in 1784, where main sold 850. It now goes by what one home usually puts in, and only lives with that count are reported.
- A public purse that gives back. Cause: what had to be raised came out below nought, the rate stopped at nought, and the rest lay there. Change: councils and the government reckon with one sum, which counts woods, firms and interest as income. What is over goes back within about a year, by the head, on the tax rounds. Loans come first, then what towns would borrow for water and schools, then a month of the mint's silver. Where no law taxes anything nothing is given back. Seen in new_land, 1825-28: the government held 4 to 39 in 100 of all coin in main and 0.2 to 1.6 after.
- What the government only takes to the bank, lends, moves between its own purses or gives back no longer counts as an outlay. It had kept months of that in hand. The second count of what was shared out (`State::shared_out`) is gone.
- A lane out on the land. Cause: whoever laid it reckoned with the lane he had in mind, also where only a shorter one could lie. Seen: 56 sod houses, 638 m of front, on a lane with room for 216 m. Now as many as fit, as in the town. The smoke test failed before and passes after.
- A bank that shut with its town went on naming dead farms as the last it had turned away. The smoke test on the names of the dead failed before and passes after.
- open/money.md: the line on the great farms' fourteen weeks is struck, and lamps at any price, coin in works still going up, and new silver with a few owners are added.

**not_done**

- Stella's late country (try/purses on look/hot-lands) was not run. The lives to 1851 show the hoards and their end already, so I did not use 7 to 11 GB for it.
- A way by the towns for what the government has over is left to a later law, as the brief says.
- No source was found for how long it took to join a partnership or to have a deed written. I searched twice, and the given says so. The source for the United States of 1836 and for Maine, which shared it out by the head, was found and stands in the treaty (Bourne 1885, read through a tool).
- The fourth commit was not weighed by itself on planets 5 and 7 after main came in with the one door for works. I lived the whole piece again on planet 5 (three kinds of luck) and in new_land (four kinds), and ran all smoke tests.
- The comparison with main after 1831 was lived for lucks 5 and 1 only. The third commit alone was carried on for the same two.
- packing notes and whats_new have no line for this piece; the version is the manager's.

**measured**

- New land, `iso-run coin --world new_land --before 0 --luck N`, lucks 1 to 6, held against main 19ed5c602. Hands in works, mean of 1780-84: main 34, 29, 75, 174, 37, 70; with the least share 365, 567, 835, 811, 411, 381. Mean of 1795-99: main 160, 62, 576, 1,146, 206, 1,025; with the least share 1,788, 1,231, 2,023, 1,802, 1,222, 1,504. With all of it, lucks 1, 2, 4, 5, 6: 1,600, 1,431, 1,650, 1,320, 1,864.
- The same after main with the one door came in (c467d0a93), lucks 1, 2, 3, 5, mean of 1795-1800: main 480, 122, 59, 131; the whole piece 1,510, 1,605, 2,563, 1,387. Nobody hungry to speak of in either.
- The government's part of all coin in 1825-28, lucks 1, 2, 4, 5, 6: main 7.7, 4.4, 23.7, 39.1, 5.1 in 100; with all of it 0.3, 0.2, 0.3, 0.3, 1.6. From 1831 to 1850 it stays under 2 in 100 on the mean of every five years in these five lives, and the councils under 1.
- 1831-40, lucks 5 and 1, main beside the whole piece: hands 4,954 and 6,483 beside 8,345 and 7,750; the government's part 59 and 20 beside 0.4 and 0.2 in 100; coin goes round 3.0 and 5.9 beside 6.6 and 5.8 times a year; hungry 17 and 995 beside 124 and 142 a year. 1841-50: hands 9,076 and 8,264 beside 12,009 and 9,661; hungry 1,105 and 2,917 beside 874 and 2,058.
- The council's mend alone. Lucks 1, 2, 3, 4, 6 had fewer hands than main in all five, and that was luck: with lucks 7 to 12 as well the mean of 1780-89 is 81 hands without it and 96 with it, over eleven kinds of luck. So no steady effect, and no harm.
- The hoard of luck 4 from 1776 to 1787 does not appear in today's main either: councils held 0.2 to 0.5 in 100 of all coin there. So that life no longer proves the mend; the tests and Larkbay do.
- Planet 5, `tools/weigh.py 5 1,2,3,4`, five years, main beside the whole piece: hands 7,479 and 8,452; invested 4.5 and 4.9 in 100; in towns 13.7 and 15.5 in 100; homes use 6.70 and 6.52 pounds a head; hungry 603 and 667 a year; deaths 33,111 and 33,396.
- Planet 7, the same: hands 4,534 and 5,255; invested 5.1 and 5.7; in towns 15.3 and 17.6; homes 6.69 and 6.73; hungry 152 and 220; deaths 20,911 and 20,877. The differences in hunger are within luck.
- Planet 5 after the last merge, lucks 1 to 3: hands 7,423 and 8,534; homes 6.63 and 6.51; hungry 567 and 596.
- Old country from 1750 to 1775, planet 5, 80 by 100 km, lucks 1 to 3: hands 8,455 and 10,026; who lives off the land 32.5 and 27.5 in 100; in towns 20.9 and 23.5; ideas worked by 8 and 10; homes use 7.06 and 6.56 pounds a head, which is 7 in 100 less; deaths 93,239 and 95,770, which is 2.7 in 100 more; hungry 36 and 99 a year. Lucks 1 and 2 to 1774: works opened 1,138 and 1,237 beside 2,581 and 2,561; firms failed 2,864 and 2,534 beside 4,062 and 3,046.
- A year from 1900, planet 7, luck 1: hands 22,180 and 21,814; deaths 7,789 and 7,802; hungry 16 and 105 of 466,000.
- A year from 1990, planet 7, lucks 1 to 4: hungry 23,311, 9,394, 575, 792 in main and 35,357, 15,959, 3,525, 2,475 with the piece, of some 967,000; deaths 6,883, 6,938, 7,096, 6,469 and 8,205, 6,980, 7,114, 6,484.
- Smoke tests: all 62 passed for the first two commits; all 63 passed for the whole piece on the newest main (`check --all`, before the last two commits, which only change pages in open/). On the way two failed, and their causes are mended.

**goals**

Land taken in: no steady change on planets 5 and 7 (from 1,700 hectares more to 900 fewer, within luck). Technologies: in the old country of 25 years two more ideas are worked by, and the first hands stand at engines (79, where main has none); nothing to see in five years. Works: this is what changed most. In a new land there are 365 to 835 hands in works in 1780-84 where main has 29 to 174, and 1,222 to 2,023 in 1795-99 where main has 62 to 1,146. The share invested rises by about half in most lives until 1830. On planets 5 and 7 hands rise by 13 and 16 in 100 in five years. Out of the fields: in new lands 21 to 29 in 100 live in towns by 1825-28 where main has 13 to 18; in the old country those who live off the land fall from 32.5 to 27.5 in 100. The price of it: in the old country homes use 7 in 100 less, deaths rise by 2.7 in 100, twice as many works open, and 1.2 to 1.4 times as many firms fail.

**same_history**

False

**changes_what_is_kept**

True

**weak**

- 1990 leans worse: the figure for hungry is higher in all four kinds of luck, the mean 8,500 against 14,300 of 967,000. Deaths rise clearly only in luck 1 (by 19 in 100), else by 0.2 to 0.6. The swings are as large between programs that hardly differ: luck 1 gives 23,000 in main, 8,000 with the first two commits and 84,000 with the third. What I suspect and did not prove: small savers of old age now put into shares what they meant to live on, for `to_spare` knows only the drawer. Coin of those who live on savings is 0.70 to 0.77 times that of main in lucks 1 to 3.
- In the old country homes use 7 in 100 less, a little more than the 6 that the brief expected. I did not look for another cause than the founders who reckon with too many buyers.
- The ten hours for joining are a guess without a source. The home prices them, and the lawyer's two hours, at common pay, though a lawyer's hour is dearer, so small partners are still a little too cheap.
- How many homes have a part in a firm is reckoned each time from what one home of the group puts in today; nobody writes down who really joined.
- What the founders reckon with is exact for a thing that earns twice what is asked. For others the homes that come are a few more or fewer than the board says.
- A wish does not know what the ground will cost. A house that is worth its walls but not its ground can be dropped on the day of beginning and wished for again a year later. I saw no such circle but did not count.
- Councils of new lands still hold up to 5 or 6 in 100 of all coin in the 1770s and early 1780s in lucks 1 and 5. In luck 5 it is three months of a rate of 2,000 to 3,500 pounds; I take that for the lamps that burn at any price, which the brief leaves out.
- On planets 5 and 7 the coin that has not moved for a year is 2 to 4 in 100 of all coin higher. I did not look into whose it is.
- Tills hold 30 to 72 in 100 of all coin in most five-year spans from 1831 to 1850, as the brief foresaw.

**elsewhere**

- crates/works/src/masters.rs:173: a small shop pays its lenders nothing as long as the part is under one pound. In a poor land it never pays.
- Other sums of one pound that stand in rules: crates/works/src/firm.rs:193 (an owner hands on his part), crates/works/src/market_day.rs:534 (a works asks for a loan), crates/trade/src/looking.rs:103 and 196 (a merchant's papers), crates/towns/src/purses.rs:309 (who builds houses), crates/banks/src/fail.rs:536 (what partners are called on for). One line in OPEN.md names them.
- crates/state/src/chores.rs, `plan`: lamps burn at any price. A rate that brings 3,477 pounds a year in a land with some 10,000 pounds of coin, new_land luck 5, September 1773; I take the lamps for the cause.
- crates/people/src/purse.rs, `reckon`, beside stakes.rs, `to_spare`: the old mean to live on what they put by, and the same coin counts as to spare for shares, loans and houses. Worth a piece of its own.
- tools/weigh.py has no line for works opened and firms failed, so an old country has to be lived twice to see them.

**pictures**

- D:/WS/isostate-work/scratch/purses/pics/town-pays-back.png
- D:/WS/isostate-work/scratch/purses/pics/walk/government.png
- D:/WS/isostate-work/scratch/purses/pics/walk/money.png

**ready**

True

## second reader

**commits**

- 69bf616f6: a town pays its lenders back out of what it has for the day, and not out of what it saved for its water works (a small slip in the fourth commit; the government kept to this already)
- e9190d30a: the page of laws no longer warns in red of an empty treasury when the government only gives back what is over; a figure on the board that nobody read (TreasuryLine::gives_back) goes. Changes what is kept
- 6ff8ac1e3: the treaty 'What a family would put into one thing' still described the old least share
- a8d75f220: groups that are gone have their number of partners set back with the rest
- ea60d914d: a government without a tax gives back as well, when its woods bring in all that it lays out. Alone this made things worse in the one life tried; 64b31c082 completes it
- e26137059: OPEN.md, one line: fewer houses are finished in an old country since small purses join in works
- e4af22f22: main c3385facf taken in (each part writes its own pages at night). Two conflicts, in people/telling.rs and state/lib.rs; main's shape was taken and this piece's lines put back
- 64b31c082: a government stands on what its woods, firms and savings bring as well as on taxes; treaty 'When a government begins'

**done**

- Coin that lies in a government's chest when no tax is laid. Cause: the builder gave nothing back 'under a law that taxes nothing', and whether a government can stand was asked of its taxes alone. Seen in new_land, luck 7, both taxes struck off in 1800: with the builder's program the government held 8 in 100 of all coin in 1810-14 and 14 in 1825-30. With my first mend alone it gave the chest away, fell, nobody followed it, and the rent of its woods piled up to 32 in 100 by 1836-40. With both mends it stands, lives on its woods and holds 0.3 to 1.1 in 100 in every five years up to 1840.
- A false warning on the page of laws. Cause: what is given to everybody counted as spending, so a government giving a hoard back was told 'At this pace the treasury is empty in 15 months'. Seen before and after on one page in September 1777, in a land whose government was given 3,000 pounds by hand: the red line is gone and all figures are the same.
- A council could pay its oldest loan back with the coin it had laid by for its wish. Read in the code, not caught in a run.

**not_done**

- Stella's late country (try/purses on look/hot-lands) was run neither by the builder nor by me. The small new lands show the hoards and their end.
- The program with 64b31c082 was not weighed again on planets 5 and 7. Instead tools/alike.sh says that this commit changes no history in eight trials there, 1900 and 1990 among them. The five commits before it were not held against the builder's program by alike.sh.
- No life went beyond 1840. The builder's figures for 1841-50 were not lived again.
- The third and the fourth commit were not weighed apart. I lived only the whole piece.

**measured**

- New land, `iso-run coin --world new_land --before 0 --luck N --to 1841`, lucks 7, 8, 9, which the builder did not use. Main c467d0a93 / the builder's head 38cb2c6a6 / the final program. Hands in works, 1780-84: 22, 65, 160 / 701, 390, 605 / 655, 445, 648. 1795-99: 42, 138, 1,395 / 2,002, 1,891, 1,650 / 2,110, 2,048, 1,626. 1825-30: 3,833, 4,881, 4,787 / 6,107, 7,028, 7,351 / 7,031, 6,275, 7,975. 1836-40: 6,258, 9,661, 7,711 / 9,948, 9,938, 10,426 / 9,612, 6,241, 9,949.
- The same lives, the government's part of all coin in 1836-40: main 29, 7 and 22 in 100; builder 1.3, 1.4, 0.7; final 0.5, 0.8, 0.9. Councils: main held 30 in 100 in 1810-14 in luck 7; the builder's stay under 2 in 100 in every year. The final program has one luck (9) with councils at 4.0 in 1780-84 and 2.7 in 1795-99.
- Years up to 1840 with more than 4 in 100 of all coin at the government: main 35, 13 and 29; the builder's program 0, 2 and 2, the worst 8.6 in 1780 (luck 9).
- Planet 5, `tools/weigh.py 5 5,6,7,8`, five years, main against the builder's program: hands 8,226 and 8,913; invested 5.0 and 5.8 in 100; in towns 13.6 and 14.9 in 100; homes use 6.44 and 6.32 pounds a head; hungry 125 and 404 a year (one luck of four makes it: +1,001); deaths 32,754 and 33,068.
- Planet 7, lucks 5 to 8, the same: hands 4,484 and 5,290; invested 5.8 and 6.4; in towns 15.1 and 17.3; homes 6.35 and 6.29; hungry 56 and 51; deaths 20,729 and 20,863, higher by 128 to 143 in each of the four.
- Old country 1750 to 1775, `weigh.py 5/80x100+25 4,5,6`: hands 8,472 and 10,541; who lives off the land 32.3 and 27.0 in 100; in towns 21.4 and 24.8; homes use 7.00 and 6.49 pounds a head (7 in 100 less); deaths 91,254 and 93,500 (2.5 in 100 more); hungry 25 and 77 a year; works do 32.5 and 27.3 in 100 of what they could; rooms finished in streets 34,343 and 26,309, in lanes 27,217 and 18,883.
- A year from 1990, planet 7, lucks 5 to 10, main against the builder's program: hungry 1,249, 47, 171, 562, 302, 32 (mean 394) and 375, 98, 102, 188, 488, 54 (mean 217); deaths 6,365 and 6,376 on the mean.
- Two years from 1900, planet 7, lucks 2 to 4, main against the program with main taken in (e4af22f22): hands in 1901 15,881, 14,862, 12,956 and 15,971, 15,725, 13,343; hungry in 1901 462, 343, 141 and 260, 239, 339; deaths within 0.5 in 100.
- Speed, processor seconds a day, five years with both programs side by side: planet 5 0.183 and 0.202, planet 7 0.108 and 0.118, about 10 in 100 more in all eight lives. A kept year is 12 to 15 in 100 larger. In the old country of 25 years a day takes 13 in 100 less.
- Smoke tests: all 63 passed at 64b31c082 with two threads (`check --all`). Before the last merge the unit tests of state, banks and people passed (6, 2 and 7 in the three lines printed).

**goals**

Land taken in: no steady change on planets 5 and 7; in the old country 2.4 points more of the land is wild after 25 years. Technologies: in five years nothing to see; after 25 years one more idea is worked by on the mean and 70 hands stand at engines where main has 3. Works: the large change, and it holds for kinds of luck the builder did not use. In a new land 390 to 700 hands are in works in 1780-84 where main has 22 to 160, and 1,650 to 2,000 in 1795-99 where main has 42 to 1,395. By 1840 main catches up in one land of three. Out of the fields: in new lands towns have 2 to 9 points more of the people by 1825-30; in the old country those who live off the land fall from 32.3 to 27.0 in 100. The price in the old country: homes use 7 in 100 less, 2.5 in 100 more deaths, a quarter to a third fewer rooms finished, and works that are less busy.

**same_history**

False

**changes_what_is_kept**

True

**weak**

- 64b31c082 changes a rule (when a government begins and ends) and not only a slip. It follows the brief's own sentence that woods count before taxes, but it was lived in new land with three kinds of luck and one life without taxes only.
- With the final program luck 8 has 6,241 hands in 1836-40 where main has 9,661 and the builder's program 9,938. Lucks 7 and 9 do not show it. I take it for luck and cannot prove it with three lives.
- How many homes have a part in a firm is a guess from what one home would put in today, as the builder says. A founder who owns much of his firm alone counts as many small partners, and his firm buys a lawyer's hours for them.
- The ten hours for joining are asked for in the sum but nobody spends them: no hour goes out of anybody's day.
- A wish still does not know what its ground will cost. I counted plans given up: none in three new lands of 50 years, one in three countries of 1900 in two years. So the circle that the builder feared is rare at most.

**elsewhere**

- The page Money, income by kind: a very small share is written '1 in 5,400' and breaks over two lines in its narrow column (seen in the builder's picture money.png); the line below it says '<0.01%'.
- crates/screens/src/pages/government.rs, `balance`: coin that the government takes to the bank counts as spent and what it draws from there as taken in, so 'Left over' says little in such a year (1,070 pounds of 2,928 spent in September 1777, in the land given coin by hand).
- crates/building/src/company.rs, `savings`: what is laid by in later years is added without asking whether a home's part is worth its hours. Small, and older than this piece.
- tools/number_treaties.py raises world::FORM when it is run only to look. It did so in this copy, and I took it back.

**ready**

True

**head**

64b31c082baaa650977c8f9f4514debc78a66bb4

**smoke**

passed    1.1 s  every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -7.2 dB
All of the 63 passed, in 261 s; one after another they are 992 s

**refuted**

- '1990 leans worse.' It does not hold for other kinds of luck. With lucks 5 to 10 the mean of the hungry is 394 in main and 217 with the piece, and deaths are the same. The builder's four lucks were luck.
- 'What is not worth it is dropped, and the News says so.' Only when the mason names a higher price. What is dropped on the yearly day of thinking is told to nobody. I left it so: on the same day the hall often wishes for a smaller house of the same kind.
- 'Where no law taxes anything nothing is given back', given as a sound limit. It let the hoard come back: 14 in 100 of all coin by 1825-30 in the land I tried. Mended.
- The report leaves out costs that its own weighings show: on planet 5 about 10 in 100 more processor time a day in the last weighing, kept years 10 to 15 in 100 larger on planets 5 and 7, works less busy, and twice as many promises of those who are gone. `iso-run dead` and `rows` on planet 7 after 900 days say that nobody's name stays longer than 31 days and that there are 7,497 shares where there were 1,636, so I take those promises for shares of failed firms on their way out of the books, and no leak. It also does not say that far fewer houses are finished in the old country.

**held**

- Hands in works in new lands: tried with three kinds of luck that the builder did not use, up to 1840. It holds in all three until 1835.
- No council and no government keeps a hoard: looked at every year up to 1840 in three lives, and under three other laws on taxes and on what is left over. It holds but for the law without taxes, which is mended.
- No coin from nowhere: read every payment. What is given back goes out as an ordinary payment from the chest, no more than lies there. The one function that makes coin (World::every_purse) is called by the trial of `iso-run coin` only.
- The banker who writes back: went through part payments, debts let go, loans paid out in pieces, loans that pass to another bank, and new loans. The sums agree; what is left is the interest not yet earned on a loan paid out in pieces, a matter of pence.
- Joining home by home: I suspected that several ventures in one week were offered the same coin twice. They are not, since each payment is taken off before the next sum.
- Larkbay and its water works for 12,164 pounds and not 57.45 stand in the builder's printout for 5 October 1767.
- The price in the old country (7 in 100 less used, 2.5 to 2.7 in 100 more deaths) comes out the same with three other kinds of luck.

**left**

- In an old country a quarter fewer rooms are finished in streets and a third fewer in lanes within 25 years, while works stand idle more. Rents have not risen by it. One line in OPEN.md.
- Homes in an old country use 7 in 100 less. The brief puts this down to founders who reckon with too many buyers; nobody has shown that it is the whole cause.
- A day takes about 10 in 100 more processor time on planets 5 and 7 in the first five years. I take the larger number of works, merchants and shares for the cause and did not measure it part by part.
- Sums of one pound still stand in seven places in rules (OPEN.md names them), lamps burn at any price, and the same coin counts as savings for old age and as to spare for shares.

**missing**

- A source for how long it took to join a partnership or have a deed written. The given says so itself.
- A way by the towns for what the government has over: left to a later law, as the brief says.
- A line in the packing notes and in what is new: the manager's, with the version.

**pictures**

- D:/WS/isostate-work/scratch/purses/eyes/pics/gift-both.png
- D:/WS/isostate-work/scratch/purses/eyes/pics/final/taxes.png
- D:/WS/isostate-work/scratch/purses/pics/town-pays-back.png
