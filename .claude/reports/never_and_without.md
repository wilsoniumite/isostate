# never and without

## What the builder said

**commits**

- Tag ready/never-and-without-1 = 60d74d88a: the first command alone (2377288d9, 89a4f993d, e82ffd415, aa11ef59c, e9e0e5418, 60d74d88a). It was put on main at FORM 55.
- Tag ready/never-and-without-2 = 7ee761144: the whole piece, with main as of abc6419e8 (FORM 58) merged in. Take this one; the first is contained in it.
- 2377288d9 iso-run never: what could have been for twenty years and never was, and at which gate it stopped. The building part now tells of lines that were walked and of companies for ways.
- 89a4f993d Gates by law, by kind of way and by what users have reckoned; `run --keep-at` puts the record beside each world.
- e82ffd415 `iso-run wanted` (works/unmade.rs, ways_to) asks each way of digging of the lodes that it could dig. A plain fault, mended on its own.
- aa11ef59c, e9e0e5418, 60d74d88a, d964b529b, 683e7411e Corrections to the list, a smoke test for it, and the section on what was made once and hardly is any more.
- 785f1b5d0, dcf9d32df, 69b768462 iso-run without, its --list, and the measured times in its help.
- 1b2a890da tools/night.py asks one country with coal and one without what they never had; HANDOVER.md and the zoom-out workflow name the commands.
- 1bbf76b9c, 54e76ff58, 550e742e6, 281a60d6b, 7ee761144 Merges of main. In 281a60d6b my own accessor for the cheapest wheel gave way to `turners` and `paid_from`, which the engines piece had brought.

**done**

- iso-run never (crates/app/src/alone/never.rs). Cause: reading code cannot show that nobody ever went through a system. The command takes the folder of a played game, a world put away with --keep-at, or lives a country itself. For goods, ways of making by kind of plant, builds, kinds of way, companies for ways, ideas, trades and laws it gives the first year in which each could be, the first and last year in which it was, how much, and the nearest gate. Engines, machines, mines, ways and learned trades come first; at the end the gates are listed by how much hangs on each. --static needs no country, --only WORD also says why a thing could not come sooner, --out writes a sheet.
- Tried on Stella's long game (76 towns, 16 June 1854) with a build of 0.17.0 on branch try/never-and-without; it took 2.5 to 4 minutes. Steam engine: could be since 1758, never was; 6,156 pounds in the cheapest town and 21,818 in the middle one, 85 in 100 of it a fitter's pay, and wind turned a wheel more cheaply in all 76 towns. Power loom: 84 in 100 a fitter's pay; 1,879 of 2,073 hands have none because it would not pay. Shaft mines: too dear by the miner's pay (1.55 pounds an hour). Canals: 14 lines walked, 7 without a place for a basin, 6 without a line, 1 too dear. Railways: 5 walked, 2 without a station, 2 too dear, 1 lacking something. Companies: 16 of 20 folded and laid nothing, half of them within 63 days. Students: last in 1762. Schools wait for the law of 1880. This agrees with what read-features found by hand, except that it counted 8, 5 and 1 for the canals; the laid-out tables say 7, 6 and 1.
- Mended in iso-run wanted: it looked only at the first three lodes a town knows, by number, and said "no ore in reach" of every way of digging that suited none of them. In the long game 44 things ended at that gate before. Afterwards 21 end at the miner's pay, and 20 at "the large towns know of no lode that it could dig". Nothing in the game reads this function.
- Mended while building the list: a plant counted as possible only when every alternative way to each of its parts was, so half the list began in 1814; it now goes by the first way of each part. A works counts as running for as long as it is spoken of, and not only on the day it opened.
- A section on what was made once and hardly is any more. In the long game: 416,430 doctors' visits in 1784 and 31 in 1853, and 36,417 horses reared in 1750 and 64 in 1853. That horses and doctors die out stands in open/ already.
- --static found one good that nothing could use, the pumping engine. After the engines piece was merged it finds none.
- iso-run without (crates/app/src/alone/without.rs). It takes a bundle of given numbers to nought, or to a value given for each; lives planets 5 and 7 with two lucks each beside the same as the game is; prints the goals table with a word on luck, how large a difference would have been seen, and in which lives nothing changed at all. A bundle that hurts is cut in half and tried again. It can be broken off and goes on. Tried with one harmful number among three harmless ones on a tiny country: it found the right one.
- The night's page gets one line for each of two countries with the five gates on which most hangs; tried on two tiny countries for 12 minutes. One of them never reached 1773, the first year in which it was to be put away, and so had no line.

**not done**

- The seven guesses were tried only as one bundle, not one by one. Nothing was taken out.
- The other guesses were not tried. `iso-run without --guesses works:: --by 12 --list` and its like count 35 bundles for works, fields, trade, building and state.
- The bundle was lived on main as of FORM 54 (whole size) and FORM 55 (small size). New ground, engines and the regional judgement of a living came in afterwards, and their figures do not carry over.
- Main has no list of a whole century yet: no game of that age exists in today's form. The first real night will bring one for 1825.
- The changed night script has not been through a real night.
- The country over the sea was left alone, as told.
- The long game's version stays as the copy never-and-without-old with its built program, for further questions to that game. It can go when nobody needs it.

**measured**

- tools/alike.sh, eight countries each time (first years, 1900 and 1990, and lives of 8 and 14 years): the same to the last bit against main's proven programs of FORM 55 (night-over), 56 (night-own), 57 (night-ground) and 58 (night-region). After the last of these came one change of wording in never.rs and the merge of abc6419e8.
- iso-run check --all: all 55 passed for the first tag (587 s, four copies with one thread each), and all 58 before the last small merge (1,256 s under heavy load). After that merge only the test of this piece was run again; it passed.
- The seven guesses off (KNACKS, PUSHED_ON, BARNS_LOW, BEASTS_DROWN, SILT_KG and HOPEFUL at 0, TRIES_FIRST at 1), planets 5 and 7, 120 by 160 km, lucks 1 and 2, 1750 to 1769, held against the same program (main d8aed40b2) as it is: 0 of 22 figures differ by more than luck, where 1.1 would by chance. In half of the figures less than 11 in 100 would not have been seen.
- The same pairs after five years: hectares under the plough +5.1 in 100 and investment +5.2 in 100 without them, both more than luck. After ten years neither was any more.
- Not proven, but the largest movement: hands in works in 1769 were 60 and 74 in 100 more on planet 5 without the seven, and 5 more and 1 fewer on planet 7 (t 1.9, where 3.2 is asked).
- The same bundle on 60 by 80 km, lucks 1 to 4 on both planets, 20 years, held against its own program (main 61b5b4c1b with this piece): 0 of 22 figures by more than luck. Nearest to being missed: ideas that some town knows, 10.1 as it is and 9.0 without (11 in 100 fewer, t 2.3 where 2.36 is asked).
- Time: ten years of one bundle, four lives side by side with one thread each, take some 20 minutes; twenty years about an hour. The four lives as the game is come once on top. The 16 small lives took 102 minutes.
- The new smoke test costs 71 seconds of the processors with its planet; 22 seconds by the clock when the computer was free and up to 350 when it was full.

**goals**

Nothing in any history changes, so none of the four goals moved. What the list says of them in the long game to 1854: technologies stop mostly at one price, the pay of fitters (11 things) and of miners (21); works and ways stop at the coin and at the place for a basin or station; no doctor is left to speak of, and students ended in 1762. Of the seven guesses none was needed for any goal in twenty years, as far as eight pairs of small lives and four of whole size can show.

**same history**

True

**changes what is kept**

False

**weak**

- First place to look: the gate of a good or a way of making is that of the last evening, told by founders in the five largest towns that know how (--asks). What stopped it decades earlier is recorded only for lines that were walked and for companies. The price that makes most of a cost is named as the gate, and that is no proof that a lower price would bring the thing about.
- Second: the first year in which a thing could be goes by the year since which each town knows an idea, as it stands on the last evening. An idea forgotten and learnt again counts from the second time. In the long game many things begin in 1758 because the player taught ideas by hand in that year.
- Third: the statistics of iso-run without. The halves and all bundles are held against the same few lives as the game is, so a lucky one among those makes several look bad at once. Two planets are thrown together though they may react differently, as the hands in works on planet 5 suggest. Before a rule goes, ask again with --lucks 1,2,3,4.
- At nought is not always off. With TRIES_FIRST at 0, as the earlier trial had it, no works with many machines ever takes to a new one; I read this in works/taking.rs and used 1. Every number has to be looked at before it is put into a bundle.
- Whether a line of code uses a good is found by searching the program text for its name. Where the source is not beside the program such goods are listed as unused, also in the line of the first smoke test.
- Small additions outside the app crate: building (walked, ventures), state (asked_by_law), world (three functions that pass answers on) and works/unmade.rs. All of them only answer.
- Clearing up: a safety check refused one removal command that had a wildcard in it. I then deleted only my own folder of trial planets, by its full path. The sheets of the last proof are still in proofs/alike/night-region-iso-end2-93772.

**elsewhere**

- Coke is never founded where it would pay: planet 5, 60 by 80 km, December 1775, FORM 55. It costs 0.94 pounds, fetches 12.46, would bring back 65 in 100 a year, and has been possible since 1750. See main-5-small.txt in scratch/never-and-without; seen once, and nobody has followed why (works/found.rs).
- Whatever nobody orders has no reason told: borehole and library in the long game (state/build.rs). Added to OPEN.md, together with the point that past gates are not written down.
- .claude/reports/night-27-dec/read-features.md counts the ends of the 14 walked canals as 8, 5 and 1; the laid-out table building/looked says 7, 6 and 1.

**pictures**


**ready**

True
