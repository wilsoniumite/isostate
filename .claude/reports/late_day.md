# late day

## What the builder said

**commits**

- TAG ready/late-day-1 = 7f9d1c391. It stands on main alone and is in main already. It is the ten cuts and the sheet of the day, and the history is the same to the last bit.
- 1406dbb38 Finer steps on the stopwatch, and base::timed! to time one call in one line
- fcc2b267e One sheet of the day (Board::today, crates/board/src/today.rs): how old news is between any two towns, the oldest news, weekdays, the living households and plans
- 9d5d36af4 Founders look things up (crates/works/src/overview.rs): beds that still hold something by good, who makes what in a town, each question about ore once a day
- b897db179 Where an outcrop lies is remembered from day to day
- f8ef8bdef Each town asks for its own pits; the diggers of an evening are taken together
- f7c0626c7 Ground let afresh: the landlord is asked for his old lease and not the farms for all of theirs. It clashes with piece/own-country, where theirs should stay.
- 4ffa11af9 Half-built rows find their heaps together
- 427f9e2d6 Banks enter the losses of an evening together
- 3560991bd The loads of a day take their places on the road together
- 7f9d1c391 The sheet has the households of each town
- TAG ready/late-day-2 = 7db384c7f, with main of 28 December about 04:00 merged in. What is kept changes from 2156f80c2 on.
- ee461b2d4 Outcrops are remembered for every town from which somebody asked
- 2156f80c2 A household that is gone leaves a stone on the board (crates/base/src/life.rs)
- 5ba8d41dc The dead have their heirs told once (Board::heir_of)
- a8c43c5ec Works and firms that are gone leave a stone on the board
- 1e7ec52b2 The sheet has the beds that still hold something and the land of each town
- 332f8263f Whoever thinks of boring asks the holes near by
- 5d901534c In a frost each road of a way is marked by its number
- 8b794d95c Banks take up all that was built in a day together
- 1a58af144 What the menders' orders still want is added up once
- 34929303e Whoever pays with what others owe him looks each debtor up once
- bdd574fe6 Works and firms long gone let go of what they only needed while they were there (crates/works/src/long_gone.rs)
- 2e22ea740 The lows of all purses are noted on all threads
- 65a26c601 Works hear the markets on all threads; only those near a tract that changes its market are asked where they lie
- 7db384c7f SPEED.md brought up to date, two treaties with names and no numbers, five lines in OPEN.md
- Second branch try/late-day (copy D:/WS/isostate-work/copies/late-day-old): the same commits on look/hot-lands, with the second mark, and one commit at the end that lets it read worlds of 0.17.0. It is for trying only and not for merging.

**done**

- Merchants, and what everything costs in a town. Cause: how old the oldest news is, and by way of which third town news comes, was worked out anew for every gap between two markets. Change: a square of all pairs of towns is made once a night. Merchants' houses went from 1,802 to 696 thousandths of a second a day, costs from 392 to 155, and to 71 with the later sheet of beds (June 1854, one thread).
- Founders. Cause: each walked through all 187,430 beds for each good and place, and nearly nine in ten of those beds are heaps of rubbish. Change: an overview is made before the first founder looks and thrown away after the last, and where outcrops lie is remembered. Founders went from 3,090 to 1,027, then to 671 on the mean of 16 days of June 1854, and to 479 over 32 days of January 1844.
- Pits of the villages went from 445 to 44, the diggers of an evening from 91 to under 1, farms hearing of ground let afresh from 786 to 37, half-built houses from 209 to under 1, banks hearing of unpaid bills from 245 to 47, and loads taking their places from 151 to under 1. The unit is again thousandths of a second a day in June 1854.
- One home for what follows from last night's board: Board::today. The nine parts and the screens reach it through the board, so no maker of a Look had to change. While the board is being written the same functions ask the pages themselves, so nobody can read a stale sheet. The smoke test on hearsay checks every ten days that the sheet says what the pages say.
- Whoever is gone leaves the board. A line is now a stone and a Life that is let go of, and the rest reads through as before, so hardly any reader had to be changed. The kept year fell from 1,280 to 1,192 MB in January 1844, of it the board from 224 to 155 MB. Memory held did not fall (5.7 GB before and after).
- Two mistakes of mine were found by the marks and mended. Letting go on the first New Year gave another history from the next day on. Letting go of where a household had lived gave another history on planet 5 with luck 2 in September 1752. I then built a program that named everybody who asked a stone for more than it has. In three countries (3, 8 and 14 years) nobody else was found whose answer would differ.
- Smaller searches of the same kind: bore holes, roads in a frost, loans asked for each finished building, menders' orders (113,336 in 76 yards), and the same few debtors looked up hundreds of times. After these cuts no single line of the program takes more than 2.2 in 100 of a late day.
- A plain fault beside my task, mended: the board of an earlier day left out households that had ended since then. It now has a sheet of its own (crates/record/src/then.rs).

**not done**

- Hearing town by town on all threads is only begun: works now hear the markets that way. People and merchants did it already. The farms are the longest, and piece/own-country rewrites exactly those lines (owners.rs, estates.rs, lib.rs). By my reckoning, not measured, what is left there is some 30 to 50 thousandths of a second of the clock a day. Calls and trades are not yet sorted once by whom they concern.
- Finished plans keep their full lines on the board. What they were is just what people ask of them, and I reckon a stone would save only some 6 MB of a kept year.
- Used-up heaps are still on the list of the villages' pits (189,291 of 195,636 rows). I tried to drop them and it was another history in the first year, so that commit is out.
- The hidden list of pages in crates/cost/src/page.rs was not moved to the sheet. A sheet made at night would give other answers after a player's edit in the morning.
- Ended merchant houses in the trade part, and the places of rows in the books (desks, purses, stores), are left to piece/what-is-over.
- There is no figure by the clock with eight threads. The computer stood at 100 in 100 all night.

**measured**

- HISTORY. ready/late-day-1 against main: tools of the manager's alike.sh, the first year of planets 7 and 5 with two kinds of luck and the years 1900 and 1990, all the same to the bit (with the program one commit before the tag). Planet 3 with luck 3 and planet 12 with luck 1, 1750 to 1753: four equal marks each (with the tagged program). Late country: 7 days of June 1854 mark 3d54798ae8049665, and 7 days of January 1844 mark bb23721a11400c09, old and new.
- HISTORY. ready/late-day-2 against a program of piece/proof (main's history with the second mark), tools/alike.sh: 5:2+3, 7:1+3, 3:4+3, 7/40x60:2+14, 5/60x80:1+8, 7/60x80@1900+3 and 7/60x80@1990+1. All say THE SAME AS FAR AS ANYTHING IS TOLD, KEPT OTHERWISE. Late country on the second branch: January 1844 (32 days) and June 1854 (16 days), 253 figures told in each month, none other.
- TABLE, thousandths of a second of work a day, one thread, --work, old then new program, both on a full computer.
- The whole day: January 1844, mean of 32 days, 8,270 to 4,840 (an earlier pair, whose new program still had the two mistakes, gave 9,270 to 4,520). June 1854, mean of 16 days, 10,660 to 5,640.
- Works with founders: January 2,360 to 940; June 3,440 to 1,170.
- Trade: January 1,970 to 870; June 1,920 to 810.
- Banks: January 290 to 240; June 340 to 220. Knowing: January 155 to 90; June 150 to 90.
- Everybody hears: January 1,100 to 480; June 1,630 to 630. Of it the farms: January 500 to 140; June 880 to 270.
- Night: January 600 to 260; June 790 to 280. Markets are unchanged at some 460 to 490, acts carried out at some 210 to 260.
- WHAT A YEAR COSTS NOW: some 1,800 seconds of work for a year like 1844 and 2,060 for one like 1854, where it was 3,000 and 3,900, on one thread of a full computer. By the clock I expect about half of the 560 seconds that SPEED.md gives for 1854. That is reckoned and not measured.
- A kept year: 1,280 to 1,192 MB in January 1844. In June 1854 it is the same (1,485 MB), because stones are only set on a New Year. Memory at the most: 9.0 and 8.9 GB in January 1844.
- Smoke tests: all 53 passed with the program of ready/late-day-1, all 52 with that of ready/late-day-2 (iso-run check --all, two threads). Only pages of text changed after that.

**goals**

Nothing changed for the four goals, and nothing was meant to. Land taken in, technologies used, works built and people drawn out of the fields are told figure for figure as before in every country and both late months that I compared. What Stella gets is time: a late year for a little more than half of the work.

**same history**

True

**changes what is kept**

True

**weak**

- To the last bit holds only up to ready/late-day-1. From the stones on the kept bytes differ on purpose, and the proof is the second mark over what is told. A difference that no figure and no happening tells would not be seen.
- The stones rest on nobody asking a household, works or firm that has been gone for more than a year for something the stone lacks. I looked for such askers in three small countries only. The late country shows it for one month after the New Year of 1844 and not for a whole year.
- All seconds come from a completely full computer. The same program differed by up to a fifth between runs, so trust the ratios and not the seconds.
- The commit on ground let afresh (f7c0626c7) will clash with piece/own-country. Take theirs.
- Each household's stone still holds its temper, by my reckoning some 40 MB of a late kept year. I did not try to take it out.
- Accounts, shelves and the founder's sums of works gone for more than a year are no longer there for iso-run ventures. I did not hold its printout before and after against each other.
- The sheet's memory of outcrops starts empty when a game is taken up, so the first days after that are somewhat slower.
- For the workflow waste-paper-basket, quicker with another history and not built: used-up heaps leaving the lists of pits and beds, menders closing orders that lack only a trifle, and fewer founders looking about each day.

**elsewhere**

- crates/knowing/src/telling.rs, about line 63 (houses), with crates/judging/src/told.rs (risked, began): firms that are gone are heard for ever with all they once had. On the board of June 1854 that is 103 million pounds of dead firms beside 28 million of living ones, so what is lost or won today is hardly heard. Broken; mending it changes histories. In OPEN.md.
- crates/works/src/commons.rs, places_of: villagers who come back to a pit pay the cart and the owner of the day on which they left it, until their town looks again. Small; in OPEN.md.
- crates/fields/src/held.rs, about line 231 (hands): where a household that is gone still has a row of ground, its hours go on ploughing. About 1 of 43,000 hours a day in the worst town of 1843. Small; in OPEN.md.
- crates/building/src/menders.rs (closes): a yard has some 1,500 orders open, most of them nearly done but for a trifle, 113,336 in 76 yards in June 1854. In OPEN.md.

**ready**

True

## What the second pair of eyes said

**commits**

- TAG ready/late-day-3 = 396059230: the builder's ready/late-day-2, my three mends, and main of 28 December 04:21 (fae1f2084) merged in. This is what I would merge.
- 6502a40d2 A household that had been gone for years has its wants again on the board of an earlier day (record/then.rs)
- 7d96db8eb The cards of a firm and of a household that are long gone no longer show invented noughts, and a works that is gone keeps its founder's sum (works/card.rs, works/long_gone.rs, screens/pages/card_things.rs)
- e1b75f0a5 iso-run mine: a mine that is long gone keeps what it dug (app/alone/mine.rs)
- 31eb8e124 Merge of main (two shores). One conflict, in TREATIES.md; both sides are kept.
- 396059230 SPEED.md: some 10 MB of a kept year went back to the founders' sums
- Read and left as they are: all commits of the builder after ready/late-day-1, that is ee461b2d4 and 2156f80c2 to 7db384c7f.

**done**

- I read every line of the change (41 files) and could not refute its main claim. No history changed in ten small countries whose kinds of luck the builder did not use, nor in 100 days of the late country with another luck. No coin, goods or hours come from nowhere.
- MENDED: the board of an earlier day. The builder took it that such a day is always told from the end of its own year. That is not so in a long game: above 8 GB old years are thinned out, and the day is told from the next kept one. Households that were stones by then lost all their wants, though the record has them. June 1752 told from December 1756 (planet 7, 40 by 60 km, luck 8): 1,128 of 1,404 rows of wants before, 1,404 after, so 23 of 117 households had lost theirs.
- MENDED: the cards of the long gone. By the code, the card of a firm said that it wanted a return of 0 in 100, and gave a profit and a worth from one part beside noughts from another. That of a household said 0 rooms and 0 years of school over an empty list of wants. Both now stop after who it was, when it ended, its heirs and its story. I changed this from reading the code and did not look at the window.
- MENDED: works that are gone keep the founder's sum. The builder had let it go, though the card and iso-run ventures, fears and opened ask for it long after the end, and the card shows who founded a works only beside that sum. iso-run ventures --list --every over six years now prints the same as the program before the piece, but for one figure: a works that is gone earns 0 instead of the -40 pounds a year of its last year.
- MENDED: iso-run mine. The list asked stones for tonnes and metres, so a pit of building stone that had dug 60 tonnes was said to have dug -6,240 (planet 5, 60 by 80 km, luck 3, 1750 to 1756). Tonnes and metres are again as before the piece. The column of years no longer counts on after a mine is gone.
- CHECKED and found right: who takes over from the dead between two ends of months; that finished building work is now told to the banks before the answers of the books; the order of sums over towns, land and beds; the bore holes by boxes; ground that is cut up; the first day, new land and settled land; a start in 1900 and in 1990; a game kept and taken up again; one thread against four.

**not done**

- I did not measure the builder's table step by step again. I have the clock for 100 days of 1844 and the work of two years from 1900.
- Main moved on while I worked (fa5305425, true_figures, FORM 53). I tried that merge and took it back: it has no conflict in the text and cargo check passes. I did not build or run it.
- What the builder left stays left: farms hearing town by town, calls sorted once by whom they concern, finished plans with full lines, used-up heaps on the list of pits.
- I put none of my mends on try/late-day, since they change nothing that happens there.

**measured**

- HISTORY, builder's last program against main before the piece (94b886388, the same code as d5882a7d2), tools/alike.sh, one thread each: 7/40x60:5+16, 5/60x80:6+10, 9/60x80:3+7, 7/60x80@1900:4+6, 5/60x80@1900:2+5, 7/60x80@1990:3+4. All six: the same as far as anything is told, kept otherwise.
- HISTORY, with my mends and main merged, against main fae1f2084, tools/alike.sh: 7n/60x80:2+4 (new land), 5s/60x80:3+4 (settled), 3/60x80:6+5, 7/60x80@1990:2+3. All four: the same as far as anything is told, kept otherwise.
- LATE COUNTRY, 1843.world of Stella's game taken up with luck 5, 100 days from New Year 1844, the builder's old and new program (iso-oldp, iso-old9) one after the other on three threads: all 760 rows of what is told are the same. By the clock 642 seconds before and 346 after, on a full computer. This is longer than the builder's 32 days.
- KEPT AND TAKEN UP: planet 7, 40 by 60 km, luck 5, 1750 to 1756, taken up again from the state kept at the end of 1753: the marks of 1754, 1755 and 1756 are those of the life in one go, to the last bit. Four threads give the same marks as one in all seven years.
- WHO ASKS A STONE: a program that writes down every line of code that asks a stone for what it lacks, planet 7, 40 by 60 km, luck 8, 1750 to 1756, and planet 5, 60 by 80 km, luck 7, 1900 to 1905. Eight places ask in all (banks, building, knowing, state, towns); by reading, each gets the nought or the empty list that it got before.
- NOTHING IS SLOWER: planet 7, 60 by 80 km, luck 4, iso-run run --stopwatch --work, one thread: 1900 took 53.2 seconds of work before and 47.0 after, 1901 57.2 and 52.5. The six lives of the first comparison together took 1,603 seconds before and 1,602 after.
- SIZE of a kept year in small countries: 7.96 to 7.72 MB (planet 7, 40 by 60 km, end of 1765), 24.9 to 24.6 MB (planet 7, begun in 1900, end of 1905), with the builder's last program. The founders' sums that I gave back are some 10 MB of a late year; that is reckoned from 39,238 such sums in June 1854 and not measured.
- SMOKE TESTS: iso-run check --all, two threads, with mends and main merged: all 53 passed in 737 seconds. Only SPEED.md changed after that.

**goals**

Nothing changed for the four goals and nothing was meant to: land taken in, technologies used, works built and people drawn out of the fields are told figure for figure as before in every country compared. What Stella gets is time. A hundred days of 1844 took 54 in 100 of the clock's time that they took before.

**same history**

True

**changes what is kept**

True

**weak**

- world::FORM has to be raised at the merge. The branch carries 52 from main and main stands at 53, so this piece needs the next one. Without that a kept game would be misread.
- same_history is true in this sense: from the stones on the kept bytes differ on purpose, so the proof is that every figure and happening told is the same. A difference that nothing tells would not be seen. Up to ready/late-day-1 it is the same to the bit by the builder's runs, which I did not repeat.
- The stones rest on nobody asking the long gone for more than a stone has. Some twenty countries of up to 16 years and 100 late days say so. A whole late year or a decade with stones has not been lived.
- On an earlier day told from a much later kept year, households that were stones by then have their whole income under wages and no figure for skill or for what they fear to lose. The record does not hold these. Main's cellar says that ten kept years now stand some eleven years apart in Stella's game, so there this is the usual case. It is only what is shown; nobody decides by it.
- A firm that is a stone in the later state shows only its name and home on an earlier day on which it still lived.
- f7c0626c7 (ground let afresh) will clash with piece/own-country. Theirs should stay, as the builder says.
- All seconds come from a full computer. Trust the ratios.

**elsewhere**

- crates/people/src/telling.rs, line 168 (card): the card of a household that is gone shows below its own name the figures of whoever took its people in, without saying so. Small, older than this piece, not mended.
- The builder's four points stand rightly in OPEN.md: firms that are gone are heard for ever (knowing/telling.rs, houses), villagers who come back to a pit pay the old cart and owner (works/commons.rs, places_of), fields of the gone are ploughed by their hours (fields/held.rs, line 231), and menders' orders that lack a trifle stay open (building/menders.rs, closes).

**ready**

True
