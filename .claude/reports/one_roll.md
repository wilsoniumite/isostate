# one roll

## What the builder said

**commits**

- Tag ready/one-roll-1 = abc6419e8: stands on main 2e7720402 alone and is NOT in the branch, so please take it in by itself. A country no longer stops because a plant was fed for a hair less than nothing (crates/works/src/machine.rs, allows). This stops games on main today.
- c1aa0d742: the common record and list (crates/cost/src/roll.rs: Place, Roll, Goes); works keep their hands on it.
- 2d5f4696f: builders and menders.
- c6e8b1ffa: carriers.
- ce6ded128: halls and the government.
- 8a98facff: banks, which had kept only one sum of their clerks' hours.
- 531ebdd23: houses with servants and scholars.
- 75cc43273: farms. Those whom they pay partly in corn stand on the common list; the others are read from the books with the same type.
- 9ea690adf: step 2, one function for the evening on which an old country opens (cost::hiring::as_ever) in place of six copies.
- 5f9bd970f: treaty 'Who is in somebody's pay' at the end of TREATIES.md, and a word in treaties/first-day.md.
- d3b46ba88: merge of main 2e7720402, without conflicts.
- acaed4af4: four small open points at the end of OPEN.md.

**done**

- STEP 1. Cause: each part that hires had its own record of whom it has hired (Job three times, Post, Held, a list of corn wages, one sum in banks), and its own code to find out who is still there, to add up hours and coin, and to send the last one home. Change: one record, cost::roll::Place (promise, trade, hours, wage, what of the wage is paid in bed and board or in corn, first and last day), and one list, cost::roll::Roll, with took_on (from a trade), still_here (read again from the books), of (all of it read anew), hours and coin by trade, fewer (last come, first gone, whole or cut), last_goes and all_go. Works, builders, menders, carriers, halls, banks, houses and farms now use it, one part a commit. Seen before and after: the same histories.
- STEP 2. Cause: works, menders, carriers, halls, farms and houses each wrote out the same bid for the first evening of an old country. For hours, world/standing.rs reads only the number of hours, the days of hire, the party and its purse; the price and the coin that each of the six named were read by nobody. Change: cost::hiring::as_ever; each part now says only how many hours its work takes and for how many days it hires.
- A FAULT ON MAIN THAT STOPS A GAME, mended apart from the piece (tag ready/one-roll-1). Cause: where two engines share the hours of a plant and it has neither, their parts add up to one but for the last figure, so what the plant can do came to about -1e-17 of what it wishes. A small shop writes that down as it is, and the monthly check stops the world. The code came with 2a13d0a89 this morning. Before: planet 5, 60 by 80 km, settled, begun in 1850 with luck 4, stopped on 31 October 1857 with 'works 697 has a plant of size 0.15'. The check with a fuller message showed 'fed for -9.9e-17 of them'. After: taken up on 1 January 1857, the same country lives through 1857.

**not done**

- Step 3, as ordered: farms on the common bid, one answer to how much coin lies ready, for how long one hires and who goes first, and what somebody holds out for. Notes for the next builder stand under elsewhere.
- The full smoke test (iso-run check --all) was not run; by the table of the lanes it belongs to the merge.
- I did not take up the late country of the hot lands. This change moves no history, and that country's program (form 48) would have needed the whole piece ported.
- No smoke test was added. A good one would be that every list agrees with the books, but builders and carriers do not agree until step 3.

**measured**

- Middle, step 1 alone against proofs/night-engines (main fb7fe0441): tools/alike.sh with its usual eight countries. All eight are 'the same as far as anything is told, kept otherwise', the longest over 14 years with 44,856 figures and months. 'Not one history has changed.' Printout: D:/WS/isostate-work/scratch/one-roll/alike1.txt.
- End, the whole piece merged with main against proofs/night-region (main 2e7720402): the same eight countries and three longer ones. Planet 7, 60 by 80 km, luck 3, 25 years from 1750: 80,100 figures. New land on planet 7, luck 3, 15 years: 48,060 figures. Planet 5, settled, from 1850, luck 4: 7 full years, 22,428 figures, until both programs stopped on the same day of 1857 with the fault above. All eleven tell the same. Printout: alike2.txt in the same folder.
- In the yearly counts (vitals.csv) of the five countries I compared column by column, only the clock (day_seconds, thread_seconds) and the size of a kept year (year_mb) differ. In the 25-year country a kept year is 22.52 MB against 22.45 MB, 0.3 in 100 more; a day takes 0.0832 seconds of a thread against 0.0833.
- The mend ready/one-roll-1, the piece with it against the piece without it: planet 7, 40 by 60 km, luck 2, 14 years; planet 5, 60 by 80 km, luck 1, 8 years; 1900 and 1990, one year each. All four 'THE SAME TO THE BIT' (alike-mend.txt).
- Smoke tests with the program before the last merge, all passed: masters, menders' yard, robbed bank, new market, school law, debts between trades, a world put away in mid-year, one thread and eight, and the four beginnings (half settled, settled, new land, 1900). With the merged program: masters again. New land was started again too, but its line was cut off by a time limit and I did not read it.
- How far the lists of builders and carriers differ from the books, by a throwaway program on planet 7, 60 by 80 km, luck 3: carriers count 0.8 in 100 more hours than the books have in 1750 to 1752 and 2.3 in 100 more in 1900. Builders and menders together count 0.2 in 100 more in 1750 to 1752 and 0.1 in 1900.

**goals**

Nothing changed for land taken in, technologies used, works built or people drawn out of the fields: every history is the same. What is gained is that an experiment on hiring can now be made in one place for whom one has hired and for the first evening. The bids themselves still differ by part until step 3. The mend under ready/one-roll-1 matters more for a player: without it a game with small shops that share wind and horses can stop.

**same history**

True

**changes what is kept**

True

**weak**

- 1. cost/src/roll.rs, fewer: three rules of letting go are now one loop. I am least sure of the hall's: whoever went without pay three times goes in any case, and his hours count against those who are too many, in the order from the last to the first. The threshold for 'nobody too many' is now a millionth of an hour for all; carriers and halls had exactly nothing. The compared lives cannot show how often a hall let somebody go for want of coin.
- 2. The places that keep the last bit alike look odd and are meant so: hours of carriers and hours and wages of houses are rounded to seven figures (trade/src/lib.rs in the hearing of trades, people/src/servants.rs rounds), works and houses go by coin divided by hours until they read the books, and banks sum in whole millionths (clerks_give). Whoever tidies one of them changes the history.
- 3. Roll::still_here strikes out a place whose trade in the books is another one, where works used to take over the new trade. I hold that this cannot happen, since a number in the books rests for 100 days and works read their list weekly or monthly, but I showed it by reading and not by a count.
- Also: for the first evening works had bid their own usual price and farms one rounded to seven figures, and now all name the wage of the place. That is without effect only as long as world/standing.rs does not read the price of a bid for hours.

**elsewhere**

- STEP 3, first commit, nearly neutral by the measurement above: let builders, menders and carriers use still_here in place of as_agreed (cost/src/roll.rs), and drop the roundings named under weak. The history changes from the first week, so it needs lives.
- STEP 3, how much coin must lie ready, as it stands today. Works: a month's wages out of what is over two weeks of wages. Builders: a week's, out of what is over two weeks of wages and a month of debts. Carriers: the whole purse over some weeks of six days, without taking off those already hired. Halls: six weeks, less those who serve. Banks: a twelfth of a year's till, or twice the usual. Houses: a ninetieth of the purse, or a part of income. Farms (fields/src/sell.rs, hires): purse and corn over 40 days, named in full for each trade and again for the year and for the season, without taking off those already hired. So one farm's coin can be promised up to four times. I would begin there.
- STEP 3, for how long: works, houses and part of the farms' hands 365 days, halls 365, banks 180, carriers 120, farm season 35, builders 28. All are spread by 0.7 to 1.3, but banks by 0.5 to 1.5 and halls by a bell curve. Who goes: works after four weeks and 40 in 100 of those too many, small shops at once, carriers over 125 in 100, halls over 110, houses over 120, farms only for want of coin, and banks and builders never before the end. I would put this into one small struct handed to one function in cost::hiring that makes the bid.
- STEP 3, farms: their four steps are a true list of what each further hour bears, so only the top has to be cut by cost::hiring::names, as banks and houses do with theirs (price.min(most)). Then a farm too comes down where more hands stand there than it lacks.
- STEP 3, what somebody holds out for (people/src/working.rs, Holds::of, about line 223): 'stood' is all that was offered at the market, and people's offer puts bench hours and field hours there beside the idle ones (lots 1 to 6 of offer). Only lot 0 is without a place. I would count the idle hours of each trade once a week in town_trades and use those in place of the board's figure, and weigh that alone, before the rest, over six kinds of luck.
- people/src/servants.rs, hire: a list read from the books is in the order of their numbers, and numbers are used again after 100 days, so 'the last' is not who came last. Place::since is there now for that; Roll::oldest_first sorts by it. In OPEN.md.
- works/src/masters.rs, who_lives_in, after works/src/month.rs, talk_over_wages: if both fall on one day the second act writes the old last day back, and whoever was asked to stay another year is not. In OPEN.md.
- fields/src/hands.rs, corn_for_wages: corn stays promised until the week is over to hands who have already left. In OPEN.md.
- Compiler warnings that stand on main and that I left, since others have the files open: cost/src/packed.rs lines 100 and 105 (plant and days are never read), people/src/passing.rs line 228 (lives is never read), unused variables in building/src/begin.rs 469 and project.rs 365 and 377.

**pictures**


**ready**

True
