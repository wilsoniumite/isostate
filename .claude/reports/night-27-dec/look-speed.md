# look: speed

## The story

All times are seconds or thousandths of a second of work on one thread, measured on a computer that others kept 32 to 46 of 48 threads busy on, so single figures may be off by a seventh. In January 1753 a day took about 1.25 seconds of work for 675,000 people in 28 towns, and most of that was families, works, fields and towns, each looked at once a week. By January 1756 it was 1.5 seconds and by January 1761 about 2.1, for 766,000 people in 32 towns; what grew first were the merchants' houses (100 to 300 thousandths) and the founders of works (23 to 150). At the turn of 1843 to 1844 a day took 9.8 seconds of work for some 2.6 million people in 74 towns, and in June 1854 some 12.2 for 2.84 million in 76. So from 1753 to 1854 people grew 4.2 times and the work of a day about ten times. Nearly all of the surplus is a handful of searches that go through lists which only ever grow: founders of works went from 23 to 3,300 thousandths a day, merchants from 100 to 1,900, what farms hear from nought to 940. The lists: running promises went from 195,000 (end of 1752) to 367,000 (1760), 2.2 million (1843) and 2.7 million (1854); purses from 50,000 rows to 2.48 million; beds of ore from 23,000 to 187,000, because every heap of rubbish is kept as a bed; pits that villages have left to 189,000. Families are not to blame: groups went only from 2,700 to 5,700, and all people together take 0.4 of the 12.2 seconds. The computer's memory went from 2.0 GB held (2.6 at the most) in 1753 to 6.4 GB (10.9 at the most) in 1854, and one kept year from 210 MB to 1,490 MB before it is packed. By the clock 104 years took 400 minutes, 230 seconds a year on average; reckoned from the measured work that is about 40 seconds for 1750, 80 for 1760, 220 for 1800, 330 for 1830, and for 1854 the quiet stopwatch says 560. I could not read the clock of each year from the save, because the copied files all carry the time of copying (23:08) and the original was not to be touched. Ten small cuts tried in a copy of my own halve the work of a late day (12.2 to 6.2 seconds) and leave the history the same to the last bit in five states of the game. With them the day grows about as the people do.

## three-seconds-needs-design: A year in three seconds cannot be had for a country of this size by better code alone: holding today's markets costs 62 seconds of work a year by itself, and three seconds on eight cores are 24 at the very best.
(speed, severity 5, cause proven; known: SPEED.md says a whole region is far from three seconds; that the markets alone go beyond it, and that weeks would save little, is new)

**Evidence.** Work a day on one thread in June 1854 with my ten cuts in: 6.2 s, so some 2,260 s a year; three seconds on eight cores are 24 s of work, and 14 to 18 at the sharing the program reaches. That is a factor of 100 to 150. For January 1753 (675,000 people, 28 towns) it is still 1.25 s a day, a factor of 20 to 30. The markets alone: held 169 thousandths a day (62 s a year), who trusts whom 126 (46 s), desks 114 (42 s), loan papers 63 (23 s). Threads, 7 days of June 1854 by the clock while others kept 32 to 46 of 48 threads busy, 1 / 4 / 8 / 12 / 24 threads: 0.17.0 75.3 / 26.3 / 25.0 / 22.3 / 31.8 s; with the cuts 47.7 / 17.4 / 11.3 / 13.3 / 10.2 s. So eight threads are 3 to 4 times as quick as one (SPEED.md had 4.5 on a quiet computer) and more than eight to twelve help little. How sure: the ratios of old to new are good to a seventh on one thread; the clock with many threads is not to be trusted beyond a third. Scripts: speed/threads.py, py/SPEED_steps.py; printouts speed/th-last-*.txt and y*.txt.

**Cause.** Nearly everything is already done once a week for each thing, spread over the days. So going from days to weeks saves only what is done every day for all: the builders' and other night pages, desks, some hearing, lining up. I reckon that at about a tenth to a fifth. What is large is the number of things: 336,323 shelves of 3,226 merchant houses, 409 goods in 76 towns each meeting once a week, 42 founders a day who each think through a dozen goods in several places, 15,071 works, 2.7 million promises.

**In main.** The same in main (0.17.1) and in piece/as-many-as-eat: the order of the day (crates/world/src/day.rs) is unchanged in both. Main no longer lets merchants sell to one another, which should shorten trust and markets; I did not measure that.

**Next.** My view, in this order. (1) Take the ten cuts and clear the dead: a late year goes from some 560 s to about 250 to 300 on this computer, later perhaps 150 to 200. (2) Fewer, larger pieces, as families already are: one trading body for each town and family of goods with a number of shops in it (some 25,000 shelves instead of 336,000), and small shops alike in one town as one row with a count. (3) What everybody works out for himself worked out once: a page for each town of which goods pay, made once a week or month, from which founders and merchants draw. (4) A good that hardly moves meets once a month and not once a week. Reckoned, not tried: (1) to (4) could bring a country of this size to 20 to 40 seconds a year on eight cores. Three seconds is a fair aim for the small region. I would write the aim down as two: three seconds for the small region, half a minute for 3 million people.

## ended-houses-keep-a-fifth-of-the-coin: Merchant houses that have ended hold 9.0 of the 40.7 million pounds of coin in the country and are never struck off, because their coin is swept into one purse while their debts stand on the purses that were emptied.
(fault, severity 5, cause proven; known: new; OPEN.md knows that coin lies still (line 988, nothing_stuck) but not this reason)

**Evidence.** On 16 June 1854 there are 42,565 houses in the trade part's own list, 39,339 of them ended (state-last/trade/houses.json). 39,142 have open purses with £9,001,377 in them; £8,985,310 of it lies in the first purse of each. They owe £10.33m on 461,511 bills, £10.29m of it late, on average for 36 years; £9.97m of that stands on a purse with less than a penny in it, while the houses have £8.93m of the same debts lying in another purse. One of them: house 25655 has £77,092.326339 in purse 1283754 and owes exactly £77,092.326339 on 446 bills, those looked at from 1834, all missed 80 times. A second way: the record has still_merchants (coin nobody touched for a year) at £9 thousand in 1760, 1.79m in 1820, 3.99m in 1840 and 8.55m in 1853. py/SPEED_ended3.py, SPEED_endedcoin.py, SPEED_still.py.

**Cause.** crates/trade/src/purses.rs:324 clear() books a payment of all coin from every desk to the first purse and then ends each debt; BookAct::End pays out of the debt's own purse (crates/books/src/act.rs:582 end, 647 settle: from_purse), which is empty by then. crates/trade/src/founding.rs:525 does not even ask to close the house while it has coin and debts. forget_ended (crates/trade/src/lib.rs, struck off only when purses_of is empty) then keeps it for ever, and a bank gives the solvent debtor another quarter each time (crates/banks/src/fail.rs, judge).

**In main.** The same code in main and in piece/as-many-as-eat: founding.rs, purses.rs, act.rs and fail.rs compared.

**Next.** Debts of a house that ends have to be paid from the purse that has its coin: move them to the first purse before they are ended, or leave each desk what it owes and sweep only the rest. Then see whether living houses suffer from the same in small: £83,000 of their late debts stand on empty desks, and £30,000 of that could be paid from another. It frees a fifth of the coin, so prices will move: a history change to be tried under several lucks. It also takes some 39,000 houses, 436,000 purses and about a million promises out of the books.

## ten-cuts-halve-a-late-day: Ten small cuts halve the work of a late day and move nothing in the history.
(speed, severity 4, cause proven; known: new, all ten; SPEED.md of 25 December measured small regions of up to eleven years, where none of these shows)

**Evidence.** TABLE, thousandths of a second of work a day in June 1854, one thread, 0.17.0 -> with the cuts (measured) -> what I think can still be had without another history (guess); how; how hard.
1. A founder looks about: 3,306 -> 1,149 -> 300; ore by good and only what still holds some, each question once a day, makers of a good listed once a day; to come: the ground under each bed remembered from day to day; easy.
2. Merchants' houses: 1,907 -> 716 -> 500; how old news is worked out once an evening for all pairs of towns; to come: bills of a house looked at once a day; easy. To 100 only with pooled houses, another history, hard.
3. Farms hear of new leases: 795 -> 39; the leases of a town sorted once an evening; easy.
4. Pits of the villages: 496 -> 111 -> 30; easy.
5. What everything costs in a town: 467 -> 194; comes with number 2.
6. Half-built houses told at night: 280 -> under 1; easy.
7. Banks hear who was not paid: 249 -> 69; easy.
8. Loads on the road put in their places: 155 -> under 1; easy.
9. Families dig in pits: 93 -> under 1; easy.
The whole day: 12.2 -> 6.2 s (without 0.6 s a day that a seven-day run adds because fields wake once after taking up). In January 1844 9.8 -> 6.2, in January 1761 2.1 -> 2.0, in 1753 no change: these are faults of age. By the clock 7 days on 8 threads 25.0 -> 11.3 s. Marks after seven days are the same with and without in 1752, 1755, 1760, 1843 and June 1854 (3d54798ae8049665), and in June 1854 also with 1, 4, 8, 12 and 24 threads. Not shown: a whole year, other planets, a beginning in a later year.

**Cause.** Searches through lists that were short when they were written. Each is a finding of its own below.

**In main.** All ten places stand unchanged in main and, but for a rewritten line in fields/src/owners.rs with the same search, in piece/as-many-as-eat.

**Next.** Take them over from branch look/hot-lands-speed (copy D:/WS/isostate-work/copies/hot-lands-speed, commit d311d35aa; the finer steps of the stopwatch are the commit before it, d816cbc90). They are crude in places and want a second reader. One of mine was wrong at first (makers of a good without the plants still being built) and only the mark showed it, so hold marks over some years and other planets before merging.

## founders-walk-every-rubbish-heap: The dearest single thing in the late game is founders looking for ore: each walks through every bed in the country, and four beds in five are heaps of rubbish.
(speed, severity 4, cause proven; known: new)

**Evidence.** 298 founders in seven days of June 1854, 47 thousandths of a second each, 2.0 to 3.3 s of the 8.4 to 12.8 s of work a day in several runs; in January 1753 it was 23 thousandths a day in all. In the first profile mine::lodes_of is 85 in 100 of a founder's look (1,349 of 1,594 samples). board/lodes has 22,961 rows in 1749, 162,838 in 1843 and 187,430 in 1854; there are 70,588 heaps. With the cuts it is still 1,149 thousandths a day, nearly all of it asking on which piece of ground a bed lies (land::tract_at). speed/prof-last-t1.txt, prof-new-t1.txt, ask.py.

**Cause.** crates/works/src/mine.rs:247 lodes_of goes through land.beds, asks of each whether somebody has heard of it before it asks whether anything is left in it, and finds its ground anew each time; crates/works/src/prospect.rs:754 asks it twice for each thing that a plant needs, for each place. crates/works/src/found.rs:85 sends out founders by heads of people, so their number grows too.

**In main.** The same: mine.rs, found.rs and commons.rs are identical in main and in the branch.

**Next.** Keep beds that hold something in a list of their own by good, and with each bed the ground it lies on, which changes only when a tract is split. Whether a rubbish heap should be a bed that a mine founder weighs at all is a question of design: some 15,500 founders look about in a year, and in the last years the number of works grew by 24 to 203 a year.

## oldest-news-worked-out-each-time: Two fifths of a merchant's day went into working out anew how old the oldest news in the country is.
(speed, severity 3, cause proven; known: new)

**Evidence.** 43.4 in 100 of all samples inside trade::house::House::day lie in crates/board/src/hearing.rs:264 (profile of seven days in June 1854, speed/prof-last-t1.txt). Two in three pairs of living towns (3,876 of 5,700) have no word of each other directly, since each town hears 24 others, so the way round is asked nearly always. With both figures worked out once an evening, merchants fall from 1,907 to 716 thousandths a day and what everything costs in a town from 467 to 194.

**Cause.** Hearing::oldest() goes through the ears of all 151 towns, and Common::coming and letter_weeks (crates/trade/src/common.rs:289 and 420) call it for every gap between two towns that no news joins.

**In main.** The same line in main (hearing.rs:274) and in the branch.

**Next.** Hearing::by_heart in my copy: the news between all pairs of towns once an evening, under a thousandth of a second. Nothing new is kept in the save.

## farm-leases-only-grow: There are 974,763 farm leases for 25,547 pairs of a farm and a family group, and each new lease looked through all of its town.
(missing, severity 4, cause read_in_code; known: new)

**Evidence.** Farm leases running: 197 on the first evening, 736,028 at the end of 1843, 974,763 in June 1854 (py/SPEED_years.py). A pair of farm and group has 38 on average and up to 4,502; 290,727 of them bring less than a penny a month, and a tenth of them bring 86 in 100 of all rent. None is past its day: each is renewed for another year. What farms hear of new leases took 795 of 12,200 thousandths a day, all on one thread while others wait, and takes 39 with the leases of a town sorted once an evening.

**Cause.** Speed: crates/fields/src/owners.rs:336 let_afresh lists all leases of the town for each piece let that day. Growth: every sale, letting and inheritance writes a lease of its own, let_ground (owners.rs:298) prolongs each that nobody takes by a year, and I found nothing that joins two leases of the same ground between the same two.

**In main.** Main the same; in piece/as-many-as-eat let_afresh is rewritten (owners.rs:338) but still lists all leases for each trade.

**Next.** Join leases of the same family on the same farm and tract when they are prolonged, with the rent added up. That would take most of a million rows out of the books and changes histories a little, since fewer lots stand at the market. How many tracts a pair really has was not counted.

## the-dead-keep-their-purses: Of 1.38 million open purses at least 1.17 million belong to families and merchant houses that are gone.
(fault, severity 3, cause read_in_code; known: SPEED.md, What to change, 4, says rows of the dead should leave the lists; that half of the dead are never closed is new)

**Evidence.** June 1854: 857,231 open purses of groups, 737,883 of them of 211,865 groups that are gone (£109 in all of them); 472,169 of merchants, 435,660 of them of ended houses; 707,728 open stores of gone groups, only 1,554 with anything in them. Nearly half of all groups that ever ended (211,865 of 454,051) are never closed, in every decade alike. py/SPEED_dead.py, SPEED_seats.py. Group 92916, gone since 4 April 1854, has 62 open purses and no promise left.

**Cause.** crates/people/src/passing.rs:577 asks the books once, the day after the last emptying, to close a dead group; crates/books/src/act.rs:130 close() refuses if any store still holds a crumb or a claim is open; the request is then forgotten and nobody asks again. Which of the two refuses most often I did not count.

**In main.** The same in main and in the branch (passing.rs and act.rs identical).

**Next.** Ask again each month until the books say yes, and hand on what lies there each time, as merchants do; then let closed purses and stores give their places back as promises do (books::RESTS). It costs little time today, but it is most of 2.48 million purse rows and 2.43 million store rows in memory and in every kept year.

## holes-left-are-kept-for-ever: Every heap that villagers ever dug in stays on a list of pits: 195,636 of them, 189,291 already left.
(speed, severity 3, cause proven; known: new)

**Evidence.** state-last/works/commons.json: 195,636 entries, 189,291 with left = true, for 76 towns. The step takes 496 thousandths a day in 1854 (7 in 1753) on one thread, 84 in 100 of its samples in crates/works/src/commons.rs:125; and each family that digs looked through the list as well (commons.rs:198), 93 thousandths a day. With an index by town 111 and under 1.

**Cause.** crates/works/src/commons.rs:139 keeps every place from which anything was ever dug, heaps as well as beds, although a heap that is used up holds nothing that could be remembered of it.

**In main.** The same in main and in the branch.

**Next.** The index is in my copy. The cause is to let an emptied heap go from the list, and from the beds; then the founders' walk gets shorter too.

## half-built-and-hurts: Two more squares: each half-built house looks for its heap among all heaps every night, and each unpaid bill sweeps the whole list of whoever was ever hurt.
(speed, severity 3, cause proven; known: new)

**Evidence.** June 1854, one thread, thousandths a day: half-built houses 280 -> under 1, what banks hear of unpaid bills 249 -> 69. Both run on one thread while the others wait. The quiet stopwatch of the first look (24 threads, 1.54 s a day) has the builders' night page at 174 of the night's 273 thousandths.

**Cause.** crates/building/src/ruins.rs:36 there() searches land.heaps from the start for each ruin, called for all of them each night (ruins.rs:172). crates/banks/src/on_trust.rs:79 remember() throws out old entries and searches the list for every call NotPaid.

**In main.** The same in main and in the branch.

**Next.** Both mended in my copy in a few lines without a change of history.

## loads-inserted-one-by-one: Every load handed to a carrier was squeezed into its place in one long list, one after another.
(speed, severity 2, cause proven; known: new)

**Evidence.** 155 thousandths a day in 1854 (7 in 1753), 92 in 100 of it in crates/trade/src/common.rs:280, on one thread; under 1 when the loads of an evening take their places together.

**Cause.** common.rs:280 is_sent inserts into a sorted list that holds the loads of as long as news still travels and a month beyond. hear_books (crates/trade/src/lib.rs:425) still searches the same list from the start for every load that left smaller than meant.

**In main.** The same in main and in the branch.

**Next.** In my copy (Common::are_sent). The search in hear_books wants the same treatment.

## too-many-small-agents: Much of the work is done for merchants, works and firms that hardly do anything.
(open_question, severity 4, cause suspected; known: OPEN.md and SPEED.md on shops say that the number of sellers grows and that who trusts whom goes with its square; the idle works are Stella's own observation)

**Evidence.** June 1854: 3,226 merchant houses for 2.84 million people, one for 881; 104 shelves each, 80 of them selling, so in every town some 3,400 shelves for 409 goods; half of the houses gained nothing in their last year (gains at or below nought: 50 in 100). 15,071 works with 1.9 hands each by the board, 11,041 with less than half a hand and 13,899 busy less than a tenth of what they could (masters at their own bench may be missing from the board's hands). 19,211 firms alive, 6,098 without any works. py/SPEED_last.py, SPEED_shops.py. By the same table a works costs some 27 millionths of a second a day and a family group, looked at once a week, some 70.

**Cause.** Why idle works and houses that gain nothing do not end is for the sides that look at works and at trade. For speed it means that each still asks all its questions each week and month, whether anything has changed for it or not; builders' plans already sleep when nothing is new (project::Nap), works and shelves do not.

**In main.** Main lets merchants no longer sell to one another, which should thin out shelves; not measured. Otherwise the same.

**Next.** First let the idle ones end for reasons of their own, which is worth more to the game than to speed. Then let a shelf and a works sleep until a price or a stock that it goes by has moved, and pool alike houses of a town.

## memory-and-save: A kept year weighs 1.49 GB, seven times that of 1752, for four times the people, and much of it is people and houses that are no more.
(speed, severity 3, cause proven; known: SPEED.md, What to change, 4, foresaw it for a late year)

**Evidence.** Memory held / at the most, on one thread: 2.0 / 2.6 GB in January 1753, 2.3 / 3.2 in 1761, 5.4 / 9.2 in 1844, 6.4 / 10.9 in June 1854; the most is reached while a year is kept. A kept year unpacked: 210 MB at the end of 1752, 1,486 MB in 1854, of which the books 484 and the board 314; on disc 34 MB for 1749, 690 MB for 1843, 766 to 810 MB for 1852 to 1854. Rows and living rows in June 1854: groups 459,781 and 5,730; firms 119,451 and 19,211; purses 2.48 and 1.38 million; plans 241,432 and some 4,500. The list of merchant houses is 604 MB as text, 107 of it houses that have ended. Keeping a year takes 2.2 s once a year on 24 threads. py/SPEED_last.py, SPEED_years.py; speed/y*-speed1.txt.

**Cause.** Rows of what is over stay for good in groups, firms, works, plans, purses and stores; only promises give their places back (crates/books/src/lib.rs, RESTS).

**In main.** The same; branch piece/heap-room gives back the room of thrown-away files on disc, not rows.

**Next.** Close the dead first (the two findings above), then give purses and stores a rest like promises, and keep of a dead group, firm or plan only what a card shows, in a list of its own that is written once and not each year. I guess half of a kept year; not tried. While a year is kept the program holds it nearly twice, which writing part by part would end.

## what-only-one-thread-can-do: With the cuts in, half of the clock's time of a day is outside the hour in which the parts act side by side, and most of that half has one thread working.
(speed, severity 3, cause read_in_code; known: SPEED.md, What to change, 5)

**Evidence.** June 1854, program with the cuts, 24 threads on a full computer: 1.32 s a day without the keeping of the year, of which the parts act 0.66, hearing 0.19, the night 0.17, acts carried out 0.16, markets 0.15, morning 0.09. On eight threads acting takes 0.88. By work on one thread, what still runs one after another is some 0.6 to 0.8 of the 6.2 s: farms hear calls 128 thousandths, builders hear 105, desks 114, night pages 125, pits 111, and part of carrying out and of the morning. speed/th-last-speed3-24.txt and -8.txt.

**Cause.** Each part hears by itself on one thread (crates/world/src/parts.rs:120, and the loops over calls and trades in fields/src/lib.rs:388, building/src/hearing.rs:82), and the parts post their pages one after another because they share one board (parts.rs, post).

**In main.** The same.

**Next.** After the cuts: calls and trades sorted once by whom they concern, and each part hears town by town on all threads. A tenth to a fifth of the clock's time on eight threads; some days of work, no change of history.

## same-to-the-last-bit: The game gives the same history with any number of threads and after every honest cut, and the tools make such an afternoon possible.
(works_well, severity 4, cause proven; known: SPEED.md, How to measure)

**Evidence.** The mark of seven days of June 1854 is 3d54798ae8049665 with 1, 4, 8, 12 and 24 threads, old and new program, ten runs. When one of my cuts left out plants still being built, the mark said so after three days, and four runs side by side named the guilty one in half a minute. A world of 1.8 GB is taken up in 14 to 20 seconds. Finer steps cost one line each.

**Cause.** Acts are drawn by keyed luck and carried out in one order (crates/world/src/acts.rs), the stopwatch costs one look at a flag (crates/base/src/watch.rs), and --take-up, --marks and --work are there.

**In main.** The same.

**Next.** Keep it. Add one habit: every speed piece is measured on last.world or 1843.world of this game as well, since none of these ten faults shows in a small region of eleven years. A seven-day run overstates fields by some 0.6 s a day, because they wake once after taking up; it wants a day of warming up that is not counted.

## people-and-markets-scale-well: Families, markets and builders' plans grow no faster than the country does.
(works_well, severity 2, cause proven; known: SPEED.md of 25 December for the cuts that made it so)

**Evidence.** January 1753 to June 1854, people times 4.2, towns times 2.7. All people act: 181 to 434 thousandths a day (2.4 times). Markets held: 50 to 168 (3.4 times). Acts carried out: 79 to 294 (3.7 times). Builders' plans each by itself: some 17 thousandths a day in 1854. A group stands for 496 people now and for some 250 in 1753, so a larger country costs less a head.

**Cause.** People are kept as groups of alike families, each settled once a week (crates/people/src/town.rs); plans sleep while nothing is new for them (building project::Nap); markets are held town by town on all threads.

**In main.** The same.

**Next.** Take it as the pattern for merchants and small shops.

- SHE SAID: The game was still slow, and each year took very many seconds. -> right: 104 years took 400 minutes, 230 seconds a year on average. The last years took 1.54 seconds a day on a quiet computer, 560 seconds a year. Reckoned from the work measured in five states, 1750 took about 40 seconds and 1800 about 220. So it was not evenly slow: it got more than ten times slower while people grew fourfold, and most of that surplus was unnecessary.
- SHE SAID: The game ran for many hours, perhaps overnight. -> partly: By the figure I was given from the original save's file times it was 11:26 to 18:06, six hours and forty minutes in one day. I could not check it myself, because the copy has lost those times.
- SHE SAID: Lots of works were not up to capacity, just sat there and were not recycled. -> right: Seen from the side of speed only: in June 1854 13,899 of 15,071 works are busy less than a tenth of what they could, 11,041 have less than half a hand by the board, and 6,098 of 19,211 firms have no works at all. The same holds for merchants, which she did not mention: 39,339 houses that have ended are still in the trade part's list.
- SHE SAID: There was a lot of shipping of silver around as coinage was put into circulation. -> cannot tell: Not my side. But one thing touches it: £9.0m of the £40.7m of coin lies by 1854 in the purses of merchant houses that have ended and no longer goes round at all; coin of merchants untouched for a year was £1.8m in 1820 and £4.0m in 1840.
## Oddities
- The years/*.kept and .rest files in the working copy of the save all carry 23:08 of 27 December, the time of copying, so the time of each year can no longer be read from them; the original under AppData would still have it.
- 42.6 founders look about on a day, some 15,500 a year, while the number of works grew by 24 to 203 a year in the last five years.
- 577,357 of 2,674,776 running promises have nothing owed, no rent, no wage and nothing lent.
- 374,413 of 525,827 savings books are empty; 399,672 books belong to merchants, 32,705 of those to houses that still exist.
- 344,660 bills had on trust have been missed more than 50 months in a row, £8.3m of £14.9m owed on trust; six of the debts still running are from 1750 to 1752 alone on ended houses' books by the hundreds, the oldest rows from 1750.
- 14,445 of 126,821 jobs are for nought hours a day, and 7,134 have been unpaid more than 50 times.
- One merchant house has 1,491 shelves and 80 desks; the median has 58 shelves and 9 desks.
- Farm rent that is behind comes to £11.1m, four and a half months of all farm rent (£2.48m a month).
- The board keeps 38,332 routes from town to town with 11.3 million links on them, 42 MB, for 76 living towns, since routes of the 75 towns that are gone are among 151 rows.
- The living over again in the background took 51 to 302 seconds a year for 1751 to 1762 on a full computer, so do not read the cost of a year from it.
- A house that pays late bills looks at every bill it has each week (cost/src/trust.rs:314), 16 in 100 of a merchant's day after the cuts.
- The stopwatch counts 9.7 million askings for memory in seven days of acting; none of the cuts changed that much.