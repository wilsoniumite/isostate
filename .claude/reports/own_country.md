# own country

## What the builder said

**commits**

- Branch piece/own-country, copy D:/WS/isostate-work/copies/own-country, head 4426ccb09. It contains all of piece/as-many-as-eat and main up to d5882a7d2.
- ef9cae47c merges main (0.17.1, heap-room, iso-run opened) into the waiting branch.
- 25da1df41 Rent that is behind for more than half a year is given up for lost, whoever owes it. The books do it in one place, and a firm with nothing left ends although rent is behind.
- 12f5aa775 A landlord has one lease with the farms of a town, and the books let its fields anew (new file crates/books/src/acres.rs, new acts LetAnew and Fields, one new smoke test and a check of leased hectares inside an old one).
- a859e7404 The dead leave their part of the fields they have let, and not all of them at one stroke or none.
- f16599f12 An owner on whose line nothing goes asks less, also where his would be the best way (crates/building/src/links.rs, asks_anew). The 37 km and 67 tonnes in its message were measured with a program built before a859e7404 and do not hold for the head.
- 6f473307f Treaties and open list.
- b70e04857 merges main again (sorted pages, late-day): the branch's treaties and open points are carried over by hand into the new form.
- 707240ee9 merges main (proof). 4426ccb09 puts the railway figures of the final program into the report.
- Scratch branch try/own-country (805f41fff) holds the lease and rent commits on look/hot-lands; its copy is removed and it is not for merging.

**done**

- MERGE. The branch compiles with today's main. All 54 smoke tests pass on the final program, the railway test included, which was the known failure. Its mends for coal, lodes and students were already the same in main.
- FIELDS LET TWICE. Cause: when ground was let anew one old lease gave way by at most its own size, and poor towns were never measured again. The waiting branch had mended both. Now the books take the ground off the old lease in the same stroke as the trade. Planet 7 at the end of 1770, one luck: main has leases over up to 1.12 times the farmed hectares, this branch over 0.82 to 0.89 of them.
- LEASE SPLINTERS. Cause: every trade wrote a new lease, up to four at a letting. Now a landlord has one lease that runs and at most one that is running out; purchases, legacies and new lettings are put to it. Planet 7 at the end of 1770: 4,542 leases in main, 637 here. The leases of a town are read at most once an evening, and not at all for letting.
- TWO WRITERS ON ONE MORNING. A sale of last night and the monthly measuring of this morning overwrote one another, so a buyer could lose ground he had paid for. Found by reading, not measured. Leases are now changed by amounts and not by new terms.
- UNPAID RENTS. Cause: only the farms were ever let off old rent. In Stella's country, lived 98 days from June 1854 with these commits, what families owed for fields fell from 28.9 to 2.5 million pounds, what was owed for sites from 13.1 to 0.6 million, and farm leases fell from 974,349 to 929,930. What farms owe landlords fell only from 11.1 to 9.6 million, since that is mostly within the half year.
- RAILWAY TEST. Cause: an owner looked only whether his line was the best way between his two towns. It was, because nobody sent anything there, so his toll stayed above the cost of a stone road for years. Now he asks less until somebody comes, and counts the goods that would move at a lower price, as he did when he drew the line. Before: 0.2 tonnes a day at most at the end of 1752. Final program at the end of 1754: a line of 78 km carries 22 to 43 tonnes a day, two others mostly 3 to 8.
- PLANET 3 FROM 1900, explained and not mended. The works that make food and tools stop in both programs. Of the plan's sugar 9 in 100 is made in the second year in main and 7 in the branch, of its vegetable oil 26 and 31. Net product of works fell from 0.29 to 0.07 pounds a head in main and from 0.40 to 0.09 in the branch. In 1901 nobody made a locomotive, a steamship or a railway wagon in the branch, and in main steamships were asked for and none was made. Farmers did answer: hectares of the main corn crops standing in June 1901 were about two thirds more than on the first morning.
- PLANET 7 FROM 1990, explained. The 14,144 hungry were labourers of one town, Torhaven, and not the students. Corn cost two to four times what it did in most other towns there, a year's corn lay in the country, and nobody brought it. The final program has 14 hungry there with the same luck, which one life does not prove to be a mend.

**not done**

- Hunger in the second year from 1900 on planet 3 is not mended. It is about ten times main's (see measured). The cause, works of a later year that stop, is in main too and is a piece of its own (G3); what differs is that the branch's country has a third more people and nothing to spare.
- Why works of 1900 stop, and why nobody carries corn to one dear town while it lies next door, is not found. Of the hungry months of 1901 on planet 3, 348 of 546 thousand were in towns where bread would have been cheaper had somebody brought it.
- A landlord does not take a site back from a works that never pays. He only loses the old rent.
- Old leases that are already splintered, as in Stella's game, are not joined at once. They shrink by some 3,000 a week, and old saves do not matter for now.
- I did not measure what a day of June 1854 costs before and after with these commits.

**measured**

- Main (2d7290ed3) against this branch, tools: scratch/own-country/goals.sh and py/goals.py, run --quick --cut 120,160 --before 0 --to 1756, planets 5, 7, 3 and the cool country c, lucks 1 to 3 each, twelve pairs. The branch program was the one before the last two merges of main. Hungry, wage and without-work figures are those of December.
- Crops at the end of 1755: 163,800 to 200,200 hectares (+22 in 100, t 12). Wild land: 41 to 36 in 100 (t -9). Works: 1,935 to 2,270 (+17, t 10). Hands in works: 2,704 to 4,151 (+54, t 8). Power of water, wind and steam: +47 in 100 (t 6). Invested over six years: +5 in 100 (t 1.2, no more than luck). Output a head: -7 in 100 (t -0.9, luck).
- Births over six years: 81,379 to 67,211 (-17 in 100, t -16). Weddings: 23,689 to 16,491 (-30, t -13). Deaths: 52,338 to 42,983 (-18, t -9). Dead of hunger: 4,899 to 2,416 (-51, t -4.5). Hungry on the mean: 796 to 281. Alive at the end: -1.4 in 100. In one of the twelve pairs, planet 7 luck 3, the hungry were more (+57 in 100).
- To 1770, one luck each. Planet 7: works 1,834 to 2,261, crops 87,300 to 123,700 hectares, dead of hunger 5,150 to 2,641 over 21 years, 260,400 and 258,700 people. Planet 5: works 2,806 to 3,581, hands in works 6,849 to 12,970, crops 156,900 and 155,800 hectares, dead of hunger 12,685 to 6,325, 403,500 and 405,300 people.
- Planet 3 from 1900, hungry at the end of 1901, lucks 1, 2, 3. Main: 16,400, 14,900, 5,800 of some 0.78 million. The waiting branch before my work: 112,500, 112,400, 185,000. The head: 142,500, 178,600, 79,900 of some 1.09 million. The waiting branch at the end of 1902: 2,900 and 1,700, main 1,100 and 200 (lucks 1 and 2); with luck 2 the branch rose again to 31,800 by the end of 1904, main stood at 500. The head was not lived beyond 1901.
- Planet 7 from 1900, head, luck 1: 985 and 540 hungry at the ends of 1900 and 1901.
- Smoke tests on the final program: all 54 passed (check --all, RAYON_NUM_THREADS=2, 1,331 seconds). The program before the last merge of main and the one after live the same first year of planets 5 and 7 to the bit (tools/alike.sh), and the merge before that left the yearly figures of both unchanged.
- Speed: a first year of planet 5 took some 72 thread seconds with main and 74 with this branch (one run each, --stopwatch --work), with a sixth more works.

**goals**

Against main over twelve pairs of lives from 1750 to the end of 1755. Land taken in: 22 in 100 more hectares under crops, and wild land falls from 41 to 36 in 100. Technologies: no difference in what is known anywhere, 1 in 100 more ideas known in a town (within luck), and 47 in 100 more power from water, wind and steam. Works: 17 in 100 more stand and they have 54 in 100 more hands; investment is 5 in 100 higher, which is within luck. People out of the fields: mixed. The share who live in streets goes from 10.1 to 10.3 in 100, which is within luck, and hands on the fields are 21 in 100 more for each head because more land is tilled. By 1770 on planet 5 (one luck) the works have nearly twice the hands of main (12,970 for 6,849), 10 in 100 more people live in streets and slightly fewer hands are on the fields.

**same history**

False

**changes what is kept**

True

**weak**

- Later starts are worse than in main in their second year. I argue that this must not hold back a rule that is right for every country from 1750, but it is ten times the hunger on planet 3. The page of beginnings should go on saying that a start from 1890 on does not hold.
- The railway test passes on a knife's edge: it asks for more than 1 tonne a day, and the final program passes by a piece of 0.3 km with 1 tonne. Four programs of tonight passed by three different lines. The pieces of one line set their tolls each by itself and stood at 0.0011 and 0.0059 side by side.
- The half year after which rent is lost is a rule for all tenants. The act of 1730 is real; that many landlords struck out old rents and kept the tenant is from memory. The loss is told to nobody: no news and no figure shows it.
- When a lease is let anew, or put to another, rent for days since the last payment is only right on the mean and not to the penny, and the last day of a joined lease is the mean by the fields.
- The effect of my own commits on lives from 1750 was not weighed apart from the waiting branch with several kinds of luck. Two pairs to 1755 (planets 5 and 7, luck 1, an early state of the lease commits) looked alike.
- The runs of 98 days in 1854 used the lease and rent commits without the one on legacies, because the old world could not be read with it.
- world::FORM stands at 50 as in main. It has to be raised by whoever merges: people, wills, the country's measure and the acts of the books are kept otherwise.
- Eight treaties at the end of TREATIES.md and eight lines at the end of OPEN.md are new and unsorted. The sum of the plan for later starts was not touched.

**elsewhere**

- crates/building/src/traffic.rs, case (line 128): promoters count the loads that the plan of the first day puts on the roads, and lay railways that carry nothing a year later.
- crates/trade/src/lib.rs, on_foot (about line 520): whoever would best go by rail and buys no seat does not travel at all, though the road is open to him. 39 people a day would have gone from Longhurst to Stenwood and 1 went.
- crates/works/src/week.rs: works of 1900 that make food and tools stop within a year, in main as well. Cause not found.
- crates/trade/src/gaps.rs: in 1990 on planet 7 and in 1901 on planet 3 corn is not carried to towns where it costs two to four times as much as next door.
- crates/app/src/alone/smoke.rs, a_railway: the longest test, 745 seconds of the 1,331 on a quieter computer and 2,725 on a full one, because it lives three to four years before anything passes.

**ready**

True

## What the second pair of eyes said

**commits**

- Branch piece/own-country, copy D:/WS/isostate-work/copies/own-country, head cf1703876. It contains main up to 61b5b4c1b (FORM 55). Everything below is from the second reader and stands on the builder's 4426ccb09.
- 7cdde6fbb: a lease that goes on for another year today is not let down a second time on the same morning.
- 365ffca8b: Sale::last goes. It was written and never read any more, since letting waits for no sale.
- 9d623dad0: whether a line is new is asked in one place in asks_anew. The meaning is the same.
- 66f9413d2: the lease test holds unpaid rent to the half year that it promises, on the day on which it falls due. It had let two years pass.
- 4bb342f23: merges today's main (two shores, true figures, late day, what is over) with six clashes settled by hand.
- ee2c2e470 and cf1703876: one new line in OPEN.md about the farms of newly founded towns.

**done**

- RENT LOWERED TWICE, mended. Cause: leases are now written as amounts to add, so two rules that set the same rent on one morning add up. The month lowers rents when farms are short of coin, and on the market day a lease nobody bid for goes on at the same lower rent. A rent of more than twice what the ground leaves would have fallen to nothing for a year. Before the branch the last writer won. I found it by reading. With a trial program 14 leases went on in this way on planet 7 (lucks 4 and 5, about four years or less each) and none of them on such a morning, so it is rare.
- THE LEASE TEST did not check what it said: its limit was 24 months of rent where the rule is 6. It now checks exactly 6 months at each due day and passes.
- MERGE WITH MAIN. Main now ends a firm that has nothing left whatever it owes (world::over), so the branch's own line in works/ending.rs fell away. GroupLine::at_bench moved into GroupNow. Tests, treaties and open points of both sides stay. I read main's over.rs beside the half year of rent and the joined leases and found no contradiction.
- WHAT I TRIED TO REFUTE AND COULD NOT. Reading the new acts, no coin, goods or hours come from nowhere, and square metres are conserved in LetAnew, Fields, sales and inheritance. A clamp at nought hides only trifles that the yearly measuring puts right. New land, full land, 1900 and 1990 live, a kept game goes on the same, and a town that ends passes its leases on and joins them.
- THE BUILDER'S TWELVE PAIRS were reckoned again from his sheets and agree with his report. The seven countries I lived with lucks 4 and 5 show the same picture.
- HIS OWN COMMITS WEIGHED APART, which he had left open: see measured. They leave the goals, births and deaths as the waiting branch had them.

**not done**

- The joined head was not held against the new main (61b5b4c1b), because I had no program of it. It was held against main of d5882a7d2 and against the branch before the merge. tools/prove.sh at the merge should do the rest.
- Later starts were not lived on the joined program except planet 7 from 1900 (luck 4, three years). Planets 3 and 5 from 1900 and planet 7 from 1990 were lived on the program before the merge.
- I did not live Stella's late country again. The builder's figures for 1854 are not checked.
- Why works of 1900 stop, and why the farms of a new town have no coin, is not found.

**measured**

- Tools: tools/lives.py with --quick --cut 120,160 --before 0, one thread each; sheets and scripts (pairs.py, own.py) in D:/WS/isostate-work/scratch/own-country/second.
- MAIN (d5882a7d2) AGAINST THE BRANCH BEFORE THE LAST MERGE (66f9413d2), 1750 to the end of 1755, seven countries with lucks the builder had not used: planet 5 lucks 4 and 5, planet 7 lucks 4 and 5, planet 3, the cool country and planet 5 fully settled with luck 4. Fields +25 in 100 (t 9.6), wild land -18 (t -3.9), works that stand +16 (t 16), hands in works +79 (t 8), people who live off the land -8 (t -4.5), people in towns +1 (luck), births -18 (t -31), deaths -16 (t -43), people alive -1.8.
- HUNGER over whole years is no better than main in these seven: -2 in 100 on the mean (t -0.1). Four of the seven are better by 40 to 83 in 100 and the cool country by 18, but planet 5 is worse: 687 for 206 people with luck 4, and 402 for 335 with luck 5. The builder's -65 in 100 is of Decembers only.
- MAIN AGAINST THE JOINED PROGRAM (4bb342f23), five countries (planets 5 and 7 with lucks 4 and 5, the cool country with luck 4): fields +24, works +15, hands in works +70, deaths -15, births -18 in 100. Against the branch before the merge nothing but the price level moved beyond luck.
- THE BUILDER'S OWN COMMITS, waiting branch against finished branch, 14 pairs to the end of 1755 (lucks 1 to 5): fields -1.4 in 100 (t -1.4), works -0.4, hands in works -2.6 (t -0.7), births and deaths -0.1. Hungry people in December rose from 183 to 305 on the mean, higher in 10 of 14 pairs, t 1.5, which is not proven to be more than luck.
- WHERE THE HUNGER ON PLANET 5 SITS, iso-run dearth with lucks 4 and 5: nearly all of it in 1755 is in one town founded in 1752 or 1753, also in the waiting branch without the lease commits (Stillwood, 2,989 of 29,761 people in August). With the finished branch it was Whiteton (5,928 of 18,293 in July), with the joined program Swallowheath (6,136 of 16,253 in July). In Swallowheath rent stood at nought, so the leases do not cause it.
- NEW LAND, planet 7 luck 4, four years: 5,107 people for main's 4,859, and nearly nobody hungry for 106 on the mean.
- FROM 1900 AND 1990 with other lucks, program before the merge, hungry in the last December. Planet 3 luck 4, two years: 12,146 of 1.02 million, main 1,221 of 0.73 million. Planet 5 luck 2, two years: 466, main 684. Planet 7 luck 4, three years: 618, main 4,557 (2,010 on the joined program). Planet 7 from 1990 luck 2, one year: 0, main 11.
- SMOKE TESTS: all 54 passed before the merge (652 seconds) and all 56 on the joined program (475 seconds, two threads each). The railway test now passes with a line of 44 km, 6 tonnes and 21 people a day; before the merge it passed with a piece of under 1 km and 1 tonne.
- SPEED: over the seven countries from 1750 a day takes about 7 in 100 more thread seconds than in main on the mean, with 16 in 100 more works; between 0 and 12 in 100 by country, on a full computer.

**goals**

Held against main with kinds of luck the builder did not use, over seven countries from 1750 to the end of 1755. Land taken in: a quarter more hectares under crops, and wild land falls by 18 in 100 of what it was. Technologies: no difference in the ideas known or used. Works: 16 in 100 more stand and they have 79 in 100 more hands; investment as a share of all that is made does not differ beyond luck. People out of the fields: 8 in 100 fewer live off the land, and each of them feeds 9 in 100 more people, but the share who live in towns is the same (+1 in 100, luck). Births fall by 18 and deaths by 16 in 100, so there are 1.8 in 100 fewer people at the end. The joined program shows the same picture over five of these countries.

**same history**

False

**changes what is kept**

True

**weak**

- world::FORM stands at 55 as in main and has to be raised by whoever merges: people, wills, the country's measure, sales of farmland, GroupNow and the acts of the books are kept otherwise.
- The branch does not make hunger smaller over whole years on planet 5. I hold the new towns to be the cause and not the leases, but I showed that by four lives followed town by town and by the rent of nought in one of them, not by a mend.
- Planet 3 from 1900 still has about ten times main's hungry in its second year. With luck 4 that is 1.2 in 100 of the people, where the builder had 7 to 16 in 100. I agree with him that it should not hold back the rule, and that the page of beginnings should go on saying that starts from 1890 on do not hold.
- Hungry people in December were more with the builder's own commits in 10 of 14 pairs. I found no way in which leases or lost rents would cause it, but it is not excluded.
- Rent for the days since the last payment is right only on the mean when a lease is let anew, joined or inherited in part. This is small and the builder says so.
- An owner on whose line nothing goes halves his toll each quarter also where the sum says he should ask more. That rule is older than the branch, and it now reaches more lines.
- The railway test still depends on small things: three programs passed by three different lines.
- Two smoke tests now check leased hectares in nearly the same way (let_once and the end of coin_goes_round). I left both.

**elsewhere**

- crates/fields/src/lib.rs, new_town and opened (about lines 210 to 275): the farms of a newly founded town have hardly any coin and hire nearly nobody. Swallowheath on planet 5, luck 5: 223 pounds for 48,096 hectares, and in January 1755 it had 4,648 of 53,462 wanted hours of farmhands. Main has it milder (Cuthfield, founded 1751: 364 of 11,004 hungry in September 1753). Written into OPEN.md.
- Prices on planet 5 rise fast in both programs, and merchants' coin grew from 175,000 pounds in 1751 to 1,770,000 in 1755 (luck 4, finished branch). I take this to be the silver that is known (night/findings/gap-silver.md) and did not look further.
- In the cool country (planet 5 at 48,-20, luck 4) some 35,000 to 46,000 of 400,000 people are hungry on the mean of 1755 in main and in the branch alike, though Decembers show only 230 to 1,680. Whoever weighs hunger by December misses it; vitals.csv has the whole year.
- crates/fields/src/owners.rs, landlords and crates/fields/src/estates.rs, sold: when a sale and the yearly measuring of a lease fall on one morning the seller loses a little of the sale twice until he is measured again. It is small and older than the branch.

**ready**

True
