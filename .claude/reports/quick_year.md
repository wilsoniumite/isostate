# quick year

## What the builder said

**branch**

piece/quick-year

**worktree**

D:/WS/isostate-work/copies/quick-year

**commits**

14

**blocks everybody**


**done**

- TAGS. ready/quick-year-1, -2 and -4 are in main already. ready/quick-year-6 (23e5bad6) is the head of the branch, with main 4cf26a50 merged in, and holds everything. From -2 on they also carry quick_shops' commits up to db09dbb8. No history changes; how that was shown stands under measured.
- PLANS, what a plan needs (4e9077b1; building/src/stages.rs, new). Cause: every plan made new lists of goods and hours at each look, though its stages had not moved for weeks. Change: the lists stay beside the stages, which can be changed only through three doors (change, anew, elsewhere) that forget them; the bill is one look at prices, yard and debts. The small region of planet 7 asked for memory 29.7 million times a year in building before and 7.2 million after; the whole region 134 and 32 million.
- PLANS, those with nothing to do today (6a098938, fcda18af; project::Nap, Building::wake). Cause: all 6,000 plans were opened every day, four times over. Change: what is needed to see that nothing is to be done lies side by side for all plans. A plan is opened on its weekday, on loan day, on its two drawn days, or when something it needs is on the market and there is coin for it. I counted 27 in 100 plan days slept through in 1751 (planet 7). Whoever gives a plan a new daily task must tell Project::nap; that stands in the comment on Project::act.
- PLANS AFTER coin_at_work (21b18a8d). Main let builders take their coin home while I worked. Its keeps_by asks for a different number of weeks each time, which would have filled my kept bills with whiles nobody asks for again, so it is now worked out for that once. A plan also does not sleep before the day it began is written down.
- WHAT THEY BUY (d9a2e246, 302988d0, b68ad29f). Each larder was searched for every good of the day; it is gone through once each morning now (people/src/lying.rs, new). A bench keeps a bit for each good it has to do with (Bench::goods). The prices of a far market are worked out once a day for the town. Whoever has nothing free in his purse and no trust no longer works out four prices: that was one in five of those who stood at a stall.
- The brief's question, how many of those bids can be filled. I counted planet 7, small region, 1751: 2.8 million times a family stands before a stall, 2.2 million times it is its week, 1.25 million times it bids. 98 in 100 of the bids are for something on sale, so almost none can be left out without another history.
- A WEEK OF A HOUSEHOLD (302988d0). What is used up goes through the forty things that lie there and not through all two hundred.
- WHAT PEOPLE HEAR (959f6f01). Families were looked for among the groups themselves; now by number in a short list, and only benches that have to do with the good are asked.
- A VILLAGE THAT CHANGES ITS MARKET (81192a1b). Every family of the town was asked three times for all its houses. In 1990 that was 2 in 100 of a year; it is asked once now. What homes would give for a thing they cannot have goes through the homes once and not for each of eight prices.
- ROUNDING (a9823f07; base::maths::nearest). Turning a fraction into coin or goods took 1 in 100 of the whole year in libm. The new sum gave the same whole number as libm for all of 1,800 million numbers tried, halves and their neighbours among them.
- SPEED.md. It now says that plans were an eighth of the year, has the new figures and shares, says what was tried and left out, and lists what would change a history. Its old item 2, sharing out a town's households among threads, is struck: in small regions of 1751 the largest town keeps one thread for 1.8 of the 22 seconds that acting takes (planet 7), and eight threads cannot get below 2.8 anyway.

**not done**

- Written down in SPEED.md and not done, because it would change a history. What each would give is reckoned from the profile and not tried. (1) A home settles its week in one run instead of some forty: about 1 in 100 in people, and part of the 3 in 100 that the books need for runs. (2) Plans that stand still go to market once a week: some 2 in 100 and what their bids cost the markets; counted before coin_at_work, so it may be less now. (3) Nobody goes to market with less than a penny for a thing, which is one family bid in seven: less than 1 in 100.
- Eight threads by the clock were not measured, because the computer was too busy. All figures are thread time on one thread.
- Beside the smoke tests, marks were held only on planets 7 and 5. Planets 3, 12 and 21, new land and a run with a player's edits, which quick_again had tried, were not tried with these cuts.

**measured**

- Seconds of thread time in 1751, one thread, the programs side by side while others were at work. In this order: main 558d1209, then with quick_shops' first cuts, then with mine (75dc3cd7).
- Planet 7, small region: all 55.0, 50.2, 44.1; people 13.5, 11.6, 9.2; building 8.3, 8.2, 5.7; what everybody hears 4.5, 4.0, 3.4.
- Planet 5, small region: all 72.3, 68.6, 61.6; people 15.4, 13.8, 11.2; building 10.9, 11.2, 8.0; what everybody hears 5.3, 4.9, 4.3.
- So my part alone takes 10 to 12 in 100 off a year of a small region: people a fifth less, building 29 to 31 in 100 less. The brief's guess for building was a third.
- Planet 7, whole region, main 558d1209 against 75dc3cd7 (quick_shops' cuts included): all 293 to 246; people 63.9 to 47.5; building 39.4 to 29.0; what everybody hears 23.1 to 18.2.
- First year of a beginning in 1900 (planet 7, small region), both sets of cuts together: 98 to 82. In 1990: 115 to 106.
- Marks: 5ebd61df against main 558d1209, the same in all six countries. 21b18a8d against main 7584754e, the same in all six. The whole region of planet 7 for 1750 and 1751 with 75dc3cd7: the same as 558d1209. The last merge (23e5bad6): the first year of planets 7 and 5 with luck 1, the same.
- iso-run check --all on 23e5bad6: all 39 passed.
- How far two runs lie apart: two builds that differ only in the order of a plan's fields came out within 3 in 100 of each other, so single differences below that mean nothing.

**still wrong**

- not there yet: a year is still far from the three seconds of ROADMAP.md. After these cuts the time is spread thin: of the lines of our own crates none takes 2 in 100 of a year (planet 5, small region, 1751, by a sampling profile).
- not there yet: from 1990 on works take 14 in 100 of a year, and more than half of that is the search for something to found (works::found::look_about). I took out one thing done in vain there (75dc3cd7) and left the rest. Tried by a profile of 1990 on planet 7.
- not known: why about half of the plans that do anything on a day stand still. Counted on planet 7 in 1751, before builders took their coin home.

**other crates**

- base: maths::nearest, used by Coin and Amount::from_f64.
- cost: cost::wages, which looks up the wages of several trades on one page of the day.
- works: demand.rs, two places. What a rival needs of a good himself is looked up only where he makes it.
- Cuts of mine that make no difference to what is kept: every new field is skipped when a game is written, so FORM need not be raised for this piece. No treaty was added.

**pictures**


**for the manager**

- Take ready/quick-year-6. Beside main 4cf26a50 it changes ten files; the largest is SPEED.md.
- piece/at-the-bench (f6403d0f) conflicts with this in people/src/making.rs and lib.rs. I worked the conflict out in a throwaway copy, where people type-checks, and git has recorded it (rerere), so it may be filled in by itself at your merge. I did not run it. Look at three things: their side stands, with place(*who) in hear_in; b.counts() stays where a bench is planned and once a week in making::week; sell skips by lying.worked(n) and b.goods.
- piece/corn-over merged in the same copy and people type-checks. piece/first-bread and piece/bold-founders merged without a conflict and were not compiled. piece/quick-shops conflicts in SPEED.md only. All as they stood about 04:45.
- Rule for whoever touches benches: a good added to a bench's needs, steps or outs is counted at once with Bench::counts, or nobody asks that bench about it until its next week. It stands beside the field.
- For whoever looks for slow places: prof.py (quick_shops' sampling profiler; I added -w TEXT, which begins when the program says that word) and tree.py (what is called below a function, in shares of the year) are in D:/WS/isostate-work/scratch/quick-year. They would be worth a place in the project.
- My trial planets, programs and profiles are deleted; the printouts and scripts are kept in the scratch folder. The copy's target folder has 6.3 GB.

## What the second pair of eyes said

**verdict**

merge

**head**

5822c7c5a7583cc7de8d64e97621fd9653a5670d (piece/quick-year: ready/quick-year-6, main 7611c18b with bold founders merged in without a conflict, and one commit of mine to SPEED.md)

**smoke**

passed   14.7 s  every piece is put together, whatever its size and age: 34038 shapes of 11346 pieces, 1785 MB
All of the 40 passed, in 151 s
end 0

**refuted**

- '98 in 100 of the bids are for something on sale, so almost none can be left out'; SPEED.md went further and said 'nearly all of them can be filled'. The 98 is right (I count 98 to 99), but the second half does not follow. In 1751 on planet 7, small region, 1.07 million of 1.51 million bids for goods got anything (benches' stuff counted in, bold founders merged in), so about three in ten go home with nothing. The conclusion still stands, for another reason: prices are named on the same day, so nobody knows beforehand which bids will fail. What was not got is read on the board as unmet and short.
- 'Building asked for memory 29.7 million times a year before and 7.2 million after' is exact for 75dc3cd7 and 5ebd61df, but not for the commit handed in. At 23e5bad6 it is 9.4 million, on a history that has changed since. The likely cause is that builders who take their coin home (Project::keeps_by) have the bill worked out anew each time, up to twice on a plan's weekday. I did not measure that by itself.
- 'piece/at-the-bench conflicts with this in making.rs and lib.rs' and 'piece/quick-shops conflicts in SPEED.md' are out of date. A trial merge of ready/quick-year-6 with both, as they stood about 05:34, shows no conflict. The same holds for corn-over, first-bread, bold-founders, houses-finished, pop-in and fear-and-hope. None of these was compiled.
- The figures for later beginnings (1900: 98 to 82, 1990: 115 to 106) are single runs on a busy computer. Mine, old and new side by side: 1900 94.7 to 85.0, 1990 130.2 to 110.6. The direction is right, but the sizes differ by several in a hundred. I left the figures in SPEED.md as they are.

**held**

- No history changes, old against new. I built 558d1209 and ready/quick-year-5 again. The marks are the same on planet 7 (1750 and 1751), in 1900 and in 1990. They are also the same on ground the report says it had not tried: planet 3 with luck 2 for two years, and planet 12 for two years with sixteen edits (ore laid and taken, towns founded and closed, people sent away and brought, bricks forbidden and allowed again, coin and goods given).
- The short cuts are right in themselves. I built a program that takes none of them and prints a line wherever one would have been wrong. Every sleeping plan was lived on a copy, which had to do nothing and stay the same to the last byte. Every kept list of goods, hours, needs and weeks was made again and compared. The prices of the far market were made again for each family. Every rounding was held against libm. Every bench was asked for every good, and nobody was let off for an empty purse. At 23e5bad6 it lived planet 7 and planet 5 (1750 and 1751), planet 12 on new land (two years), 1900 and 1990. At the merge with bold founders it lived planet 7 with the sixteen edits (two years) and 1990. The marks were the same everywhere and it printed not one line.
- Nothing is lost when a game is put away, though the new fields are not kept. After loading, a bench counts as having to do with every good until it is counted again, and all plans are awake. 'iso-run same' with the world put away and taken up every day for 40 days (planet 7, 1750), and every third day for 15 days from 1990, is the same to the last number. So FORM need not be raised for this piece.
- The speed. Planet 7, small region, 1751, both programs side by side: all 50.0 to 41.3, people 12.0 to 8.7, building 7.6 to 5.3, what everybody hears 4.1 to 3.1. Planet 3: 79.8 to 67.6. Planet 12 with edits: 66.4 to 56.0. The builder's own printouts give 10 to 15 in 100 for his part alone, and 293 to 246 for the whole region.
- Building's memory in 1751: 29.7 to 7.2 million (planet 7) by my run; 41.3 to 10.5 (planet 5) and 134 to 32 (whole region) by the builder's printouts.
- Plan days slept through: 30 in 100 in 1751 at 23e5bad6. The report said 27, counted before builders took their coin home.
- The counts at the stall in 1751: 2.8 million stand, 2.2 million times it is their week, 1.3 million bids. 17 in 100 are let off for an empty purse (the report says one in five). One bid in seven is for less than a hundredth of a pound (13.5 in 100).
- Rounding: nearest() gives what libm::round gives. I went through both by reasoning over every size of number, and compared them on every coin and good of seven runs.
- The new check in Lying::has, which stops the program when it is asked for a good that does not meet that day, cannot be reached: all callers ask only for milk or for goods that meet today.
- Striking the item on sharing out a town's households: with five towns of about the same size, 9.2 seconds of people make some 1.8 for each, as the report says. Reckoned from its figures, not measured by town.

**mended**

- SPEED.md (5822c7c5): the sentence that nearly all bids can be filled is replaced by the count and by the real reason why none can be left out. It also says now on what else the marks were held.
- Merged main 7611c18b (bold founders) into the branch, built it, and ran all smoke tests on the result.

**left**

- Not from this piece, but in main since bold founders: works take 20.5 of 97 seconds in the first year from 1990 (planet 7, small region), where they took 13.0 of 102 at 23e5bad6. That is 21 in 100 of the year and not 13. The two runs were made at different times, so go by the shares. Whoever takes up speed next should begin there. The builder had already named the search for something to found as the largest thing left in 1990.
- Project::keeps_by works out its bill anew each time, up to twice on a plan's weekday. If the stages have not moved in between, the first answer could serve for both. By the shares of building before and after (12.8 and 13.4 in 100) it is worth half a hundredth of a year at most, which is within the noise.
- Eight threads by the clock are still not measured, neither by the builder nor by me, because the computer was too busy.
- prof.py and tree.py, the sampling profiler and its reader, lie only in D:/WS/isostate-work/scratch/quick-year. They would be worth a place in the project.

**missing**

- Nothing of the task is unbuilt. What would change a history is written down in SPEED.md and not done, as asked. What each would give is reckoned from a profile and not tried, and SPEED.md says so.
- Planet 21, which quick_again had tried, was tried neither by the builder nor by me.

**pictures**

