# what is over

## What the builder said

**commits**

- aa627144e A debt is owed by somebody and not by one of his purses: the purse a promise names pays first, the owner's other purses bring what it is short of (books/act.rs, books/due.rs).
- 03b32fa68 Whoever is over is seen out of the books in one place and by one rule: Books::winds_up and BookAct::Cede in books/over.rs, asked once a week by world/over.rs for everybody of whom Board::gone_since says he is no more. The lists in people, building, banks, trade and works are gone, and so are the court in state/estates.rs and the net in world/purses.rs. A council that a town can no longer pay for gives its chest to the government.
- 7350321eb Whoever has the coin pays before a judge gives him time, time runs from today, and it is given once. A house that has given up is not taken over and is no news.
- b4eb9b2bf The holding of a family that moves in with another goes along the same evening, beasts and all.
- fb85a4181 A works that nobody builds any more is folded up; its owner asks once a year whether anybody still builds.
- 8afb7d748 Empty purses and stores away from home are closed after a year, and their places in the lists are used again after two years (books/places.rs).
- 9866202a9 What is built for a family that has moved in with another is built for those from then on.
- 0676fb9ca iso-run run --books says who is still in the books though he is no more, and the treaty 'What is over' (a name, no number).
- a72abdec5 A bank hears what it loses by somebody who is no more.
- 49c69fa33 What a bank cannot pay out of its till is a claim like others, so a short bank keeps nobody's books open.
- 6d03785fe Whoever was given time for a loan is asked three times before it is called in vain, like a buyer on trust.
- db022b586, 997cbfde9, 2f8f9ef2e and eaf91fb31 merge main (sorted papers, the ten cuts, the parts of the proof). The third one also makes main's own count of the dead and mine one question. The branch piece/what-is-over ends at eaf91fb31 and carries the tag ready/what-is-over-1; it holds main as of d5882a7d2.

**done**

- (1) Dead houses with coin beside debts. The cause was that the house gathered its coin at home and the books then paid each bill only from the purse it named, which was empty. I chose one rule in the books for everybody: a debt is owed by the owner. In Stella's country, lived on from June 1854 for 36 days with her program and 43 days with the new rule, unpaid bills past their day fell from 484,965 worth 10.79 million pounds to 27,886 worth 0.34 million. Coin lying still with merchants fell from 10.26 to 1.95 million pounds, and all coin that is stuck from 16.97 to 8.12 million.
- (2) Rings of ended houses. What two owe each other is set off, and what coin does not reach is paid with what others owe the dead one, late or not. So each dead house ends without waiting for the next. A smoke test without a world has eight houses in a ring and finds them out of the books within 374 days, with no coin made or lost.
- (3) Merged families. The one request to close was refused for crumbs of milk, because the row with the beasts stood on for some days. The row now goes along the same evening, and closing is asked for every week until it is done.
- (4) Judges. Whoever has the coin in any purse of his, or a works whose firm has it, pays what is behind at once. Time runs from today or to the old last day if that is later. Whoever is late again is judged by the rest of the function. I first gave borrowers only one month and bank losses doubled, so both kinds are now asked three times.
- (5) A house that has given up is no longer taken over or told as bankrupt.
- (6) Works rising for ever. The side steps of a plant that was given up stood on the list with no builder called for them. They now go with the plant, and the owner asks once a year whether anybody still builds. Firms without works sell off for at most a year and then end: firms standing in her country fell from 19,251 to 14,485.
- (7) Empty purses away from home are closed after a year and places are used again after two. I went through every keeper of a purse number. Two kept one for years, the lenders a bank collects for and the mint's debts for silver; both now write down who it is. Building sites pick their owner's present purse when the old one is closed.
- (8) What sellers remember of buyers who are gone goes when their books are closed. Merchants of whom anything is still said fell from 40,952 to 3,577 in her country.
- The watch: iso-run run --books prints who is still in the books though he is no more, in all and for more than a year. The smoke test that watches coin over two years now fails if anybody is there after a year and some weeks.

**not done**

- The rows of the board, and what parts remember of families, firms and works that are gone, still only grow. That is the second half of the brief late-day, and I left it there.
- Farm leases and old rents are untouched, as the brief says. In her country about 975,000 of the 1.83 million promises that still stand are farm leases.
- I did not live decades with the freed coin, because the computer was full all night (often more than thirty lives at once). The longest comparison is fifteen years of planet 7 with two kinds of luck.
- The program that was handed in has all smoke tests behind it, and the step before the last merge has two lives of four years. The larger comparisons were made with the steps before it, named in each line under 'measured'.

**measured**

- Smoke tests: iso-run check --all with RAYON_NUM_THREADS=2 on the final merged program, all 53 passed in 739 seconds. Among them are saving and opening, a world put away in mid-year, and one thread against eight.
- Her country, one thread, iso-run run --take-up last.world --stopwatch --work --books. Her program 0.17.0 for 36 days against branch try/what-is-over for 43 days, one run each: open purses 1,381,613 to 209,128, open stores 1,371,620 to 247,230, standing promises 2,683,056 to 1,826,528. The books balanced over the month's end in both.
- Same runs: of those gone for more than a year 14 parties were left after six weekly rounds, with 117 purses, no coin and 2.61 pounds of debts, and the number was still falling (35 a week earlier, on the step before).
- Same runs, cost of a day: 12.5 seconds of one thread before, and 12.5 after once the one-off closing is taken out (about 65 seconds in all). So a day costs no less for it. A kept year weighs 1,318 megabytes instead of 1,487, and the books in it 346 instead of 485.
- Planet 7, 1750 to 1755, lucks 1, 2 and 3 (--quick --cut 120,160 --before 0), main against the program at 6d03785fe: mean yearly hands in works 1,503 for 1,520; mean of hungry at the year ends 66 for 127 (not beyond luck); losses of banks summed 23,700 pounds for 18,500 (t 0.9).
- Planet 5, same years and lucks, main against the first merge with main: mean yearly hands in works 2,262 for 2,157; hungry 285 for 885 (t -2.4); losses of banks 34,100 pounds for 58,900 (t -0.7).
- Bills of merchants not paid on their day, as people remember them at the end of 1755, planet 7, lucks 1, 2 and 3, main against the step before the last three corrections: 6,889 to 172 pounds, 4,566 to 759, and 4,278 to 854.
- Planet 7, 1750 to 1764, lucks 1 and 2, main against the step before the loan correction: mean yearly hands in works 3,062 for 2,804, investment 1.45 for 1.39 million pounds. That step had bank losses of 46,700 pounds for 29,600, which the correction addresses; I did not repeat the fifteen years.
- At the end of 1755 and of 1764 on planet 7 and of 1991 in a start from 1990, nobody was in the books who had been gone for more than a year. The lists held about twice as many rows as open purses after fifteen years and no longer grew.
- News on planet 7, luck 2, 1750 to 1753, one run each: 'could not pay what it owed and failed' was told 73 times for 168; merchants gone bankrupt 134 for 89.

**goals**

Over five and fifteen years nothing here moves the four goals beyond luck in either direction. Land: fields were 10.2 in 100 of the ground at the end of 1755 for 9.4 on planet 7 (t 2.8, three kinds of luck) and 8.0 for 7.8 on planet 5 (t 1.3); after fifteen years they were the same. Technologies: as many ideas are known, and the share of work done by water and wind rose on planet 7 by 1755 and was a little lower by 1764, so I read nothing into it. Works and investment: works standing are up by 24 on planet 7 and 52 on planet 5 at the end of 1755; what was invested in six years is 6 and 3 in 100 lower, which is inside the luck, and 4 in 100 higher over fifteen years. People out of the fields: people in towns changed by +2 in 100 on planet 7 and -1 on planet 5, and mean yearly hands in works by -1 and +5. The use for a first century is that coin no longer dies: in Stella's game a fifth of it had by 1853. What the freed coin does over decades has not been seen.

**same history**

False

**changes what is kept**

True

**weak**

- More living merchants are told as bankrupt: 134 for 89 in four years of planet 7, one kind of luck. A house that is worth more than it owes but is late a second time now passes to a new owner for nothing, as the rest of the judge's rule has it. In life a bailiff would sell a part of its goods. This stands in OPEN.md.
- Goods, late bills and shares in others go whole to the owner who has most parts, so small owners lose a little by it.
- What a dead house had at a bank behind shut doors is taken by its lenders at its full worth.
- Lenders and those who sold on trust now share alike in what a dead house has. Before, a bank's loan was drawn on the home purse and was paid first. So banks may lose somewhat more by merchants, and sellers less.
- A merchant house that ends without any owner leaves what is over to the council of the town, and no longer to a family drawn by luck.
- Whoever is behind with a loan pays it out of all he has when the judge comes, families too, without anything being kept back for their living. The day on which it falls due already did the same.
- The number of a closed purse is given to somebody else after two years. I read every keeper of such numbers, but no test would catch a new one that keeps a number for longer.
- The late country was lived with one kind of luck and with the program just before the last correction on loans.
- My first idea of what this would save in time was wrong: closing over a million purses made a late day no faster.

**elsewhere**

- banks/src/fail.rs, judge: nobody takes goods in place of coin for a debt. It is known in open/money.md and is what the bankruptcies above wait for.
- books/src/due.rs, falls_due: arrears of rent of any age rank before lenders and take whatever a tenant has on each rent day. A firm that ends therefore pays its landlord's old arrears before those who let it have wool. This belongs to own-country.
- books/src/act.rs, join: farm leases of the same landlord and town are never joined, and they are now more than half of all promises in her country. This belongs to own-country.
- trade/src/sack.rs:384: every merchant still counts the whole offer of a town as his own to buy, which presses his purse; seen in the findings and not touched here.

**ready**

True

## What the second pair of eyes said

**commits**

- e17237624 Two slips of the piece mended. Leases and jobs of somebody who has ended now end only after his coin and his claims have been shared out (books/over.rs). A dead lender's part of what owners pay goes to whoever goes on in his place, and never to the other lenders (banks/fail.rs, call_in). The smoke test of the ended has a new case with two landlords.
- 6a9267ee0 Merges main as of fa5305425 (two shores, true figures, FORM 53). Only OPEN.md and TREATIES.md clashed, where each side had added lines, and all of them stay. The branch piece/what-is-over ends here and carries the tag ready/what-is-over-2. Main has moved once more since, to d8aed40b2, which is not in it.
- The builder's commits aa627144e to eaf91fb31 stand as they were reported.

**done**

- I read the whole change with the code around it and tried to refute it. It does what the report says and mends the cause: a debt is owed by its owner and not by one of his purses, and whoever has ended is seen out by one rule in one place. It adds no cap and no number picked for an outcome. I found no way in which coin comes from nowhere, and in every run that printed its books they balanced.
- Mended: arrears of rent of somebody who had ended were lost although his customers owed him enough. The cause was that his lease was ended first, and a promise that has ended can be paid with nothing, so the claims meant for the landlord went to lenders a week later, who rank after him. I found this by reading. The new case in the smoke test (two landlords, one lender, two customers) passes with the mend; I did not run it against the code before the mend.
- Mended in the same place: among hands or landlords of one rank, whoever's promise was ended first took the pay of the last days out of the common purse before the others had their share, though the treaty says one share for all. Now everybody has his share of what was behind first. Only the pay of the last days before the end still goes in order.
- Mended: when owners were called on for a debt of their house, the part of a lender who had died was given to the lenders still there, who could so get back more than they had lost. The piece had brought this in when it wrote down the lender instead of his purse. Now it goes to the family or bank that goes on in his place, and where there is nobody it is not asked for.
- Checked and found sound: everybody who writes down the number of a purse or a store. None that I found keeps one for two years without looking whose it is. A line of a dead firm on the board is no longer written after the day it ended, so it cannot show the coin of whoever has its old purse.

**not done**

- I did not live the late country again. The builder's two runs (36 and 43 days, one kind of luck) stand as the only proof there. In the parts I looked up (stuck coin of merchants, all stuck coin, open purses, promises, those gone for more than a year) their output agrees with the report.
- I did not live decades with the freed coin. My longest comparisons are six years.
- The lives were made with the program before the last merge of main, against main as of d5882a7d2. The merged program has all smoke tests behind it and no lives.
- The second half of the brief late-day (lines of the board that only grow), farm leases and old rents are left, as the builder says.

**measured**

- Smoke tests: iso-run check --all with RAYON_NUM_THREADS=2. All 53 passed in 733 seconds on my mends, and all 54 passed in 460 seconds on the merged program.
- Planets 7 and 5, 1750 to 1755, lucks 1 to 6 on each, main as of d5882a7d2 against the program with my mends (tools/weigh.py). Land under the plough: planet 7 from 85,418 to 86,058 hectares (t 0.4), planet 5 from 128,532 to 127,511 (t -0.8).
- Same runs, works that stand: planet 7 from 1,152 to 1,173 (t 1.0), planet 5 from 1,926 to 1,885 (t -1.5). Hands in works: 1,925 to 2,040 (t 1.5) and 2,165 to 2,028 (t -2.0). Invested, of all that is made: 5.3 in 100 in both, and 5.0 to 5.1.
- Same runs, people in towns: planet 7 from 10.2 to 10.6 in 100 (t 3.6, more than luck), planet 5 from 9.6 to 9.9 (t 0.8). Hungry, mean of the years: 62 to 72 (t 1.0) and 345 to 349 (t 0.2). Deaths in all: 29,858 to 29,941 and 47,410 to 47,382.
- Two of the builder's figures did not hold with six kinds of luck. The report had hunger on planet 5 falling from 885 to 285 (t -2.4), and I find no change. It had 24 and 52 more works standing on planets 7 and 5, and I find 22 more and 41 fewer, both within luck. The report itself called neither a gain beyond luck in its goals.
- Same runs, purses of the dead for each who is living: 0.83 to 0.05 on planet 7 and 0.92 to 0.05 on planet 5. Purses that stand: 2.69 to 1.55 and 2.96 to 1.78.
- Same runs, cost: thread seconds a day 0.2059 to 0.2133 on planet 7 (t 2.1, within luck by the tool, on a very busy computer) and 0.3620 to 0.3622 on planet 5. So it is no faster, and I cannot rule out that it is a few in 100 slower on planet 7.
- New land with settlers, 1750 to 1755, lucks 1 to 6: people 5,248 to 5,300 on planet 7 (t 0.7) and 5,438 to 5,446 on planet 5 (t 0.1); hungry 57 to 49 and 83 to 38, both within luck. One figure is worse beyond luck on planet 7: the share of work done by known ideas fell from 63.9 to 62.7 in 100 (t -2.8). I did not look into it.
- Start of 1900, six years, one luck on each planet. Planet 7, luck 4, end of 1905: works standing 1,313 to 1,353, people 460,910 to 458,690, purses of the dead 16,046 to 595. Planet 5, luck 5: works standing 2,300 to 2,244, people 709,905 to 711,907, hungry in the mean of the years 711 to 1,171. One run each is no proof.
- Start of 1990, two years, planet 7, luck 4, main against the mended program at the end of 1991: people 814,774 to 818,000, works 1,547 to 1,580, hungry 520 to 1,048 (at the end of 1990 it was 3,967 to 1,640).
- Kept and taken up again: planet 7, 70 by 90 km, luck 1, put away at the start of 1754, when old purses are already used again. Lived on to the end of 1754 it has the same fingerprint of the whole country as the one lived without a break (5b796d65e59ac56c).
- Nobody who had been gone for more than a year and three weeks was left in the books at the end of 1754 (old country and new land on planet 7) or at the end of 1991.

**goals**

Over the first six years the piece moves the four goals hardly at all, and that is the honest reading of six kinds of luck on each of two planets. Land taken in, technologies used and what is invested are the same within luck. Hands in works are 6 in 100 more on planet 7 and 6 in 100 fewer on planet 5, both within luck. People in towns are 0.3 in 100 of all people more on planet 7, which is more than luck, and not beyond it on planet 5. Hunger and deaths are unchanged. The gain is for the later part of a first century: coin of the dead no longer lies dead (it was a fifth of all coin in Stella's game by 1853), and the purses of the dead fall to about a twentieth. What the freed coin does over decades nobody has seen yet, so the long lives of the night should be read for it.

**same history**

False

**changes what is kept**

True

**weak**

- A house or firm that is worth more than it owes, but is late again after it was given time, passes whole to a new owner for nothing. The brief asked for this and it stands in OPEN.md, but it is harsh on whoever invests. It now holds for loans too, after three months in vain. I would mend it next: sell a part of the goods, or let the old owners keep what is over.
- A family that borrowed on its field and was given time still loses the field without being asked first whether it has the coin by now. Everybody else is asked. I left it, because the books ask for the coin each month anyway.
- What others owe a dead house is given as whole claims to whoever has had the least so far, and not split among all. With one large claim and several creditors of a rank the first takes it.
- The pay of a landlord or a hand for the days since the last payday can still be lost or be paid in order and not by shares. That is less than a month.
- Those who owned a failed house and have died are not asked through their heirs. That was so before.
- Hands in works on planet 5 were fewer in four of six kinds of luck (t -2.0). It is within luck, but worth a look in the long lives.
- My comparisons of 1900 and 1990 have one kind of luck for each country.

**elsewhere**

- trade/src/founding.rs, town_gone: when a town ends its old carrier gives his coin to the carrier of the next town on the same day, before those whom he owes are paid. It was so before. I read it and did not try it.
- banks/src/fail.rs, near line 699: when a bank is wound up and no other bank can take over its ledger, all who owe it are let off. The code says so itself; I only note it.
- The builder's points on rents that rank before lenders at any age (books/src/due.rs), on farm leases that are never joined (books/src/act.rs, join) and on merchants who each count the whole offer of a town (trade/src/sack.rs) were not checked again here.

**ready**

True
