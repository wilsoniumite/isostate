# group shares

## What the builder said

**commits**

- TAG ready/group-shares-2 = 713d2da5b (branch try/group-shares-same): the first part, THE SAME HISTORY, standing on main 3a37b6005. Merge this one and not ready/group-shares-1 (fcb0bec7e), which is the same work before main changed `people` and no longer merges by itself. My branch contains it.
- 642c715b4 The 98 fields of a group of households lie in six inner structs by what becomes of them (people/memory.rs). Only names change, at 1,518 places: g.rooms is g.sums.rooms.
- 1e48eff25 Each struct has its rule, and every place where a group is cut, joined or begun names every field.
- fcb0bec7e The same for the farms of a town that is founded (TownFarm::begins_with_its_own), all 117 fields.
- BRANCH piece/group-shares, end 7af842842, main bb50583a6 is in. From here on histories change, one cause to a commit:
- 5058896b5 Benches of a small group that moves in with others go along, and so does what was begun at them that morning.
- 867e16a4b Months of school that are wanted and paid for go along.
- 073a10960 with 5d9639a5f Months of hunger go along with whoever folds into another group or goes with his land, and begin anew for whoever moves.
- f6ce679f9 with 52cc34c4e What people are used to live on goes along with whoever joins, and children who have just left home do not bring their parents' wish for children.
- 82dbbf505 All sums add up on the same evening and not a week later. f974afa2b The same for what lies at the bank and is owed for stuff.
- 36799cbd6 What a group is cut into adds up to what it was (rent, taxes, takings of a bench, medicines, the drawer).
- 602922d0d, 16d170fa5, b2f9b1a1d, 7815e12ab Small remainders of the same kind.
- 5cc5c6c63 Whoever comes along with his land does not offer hours for hire that he has promised already.
- 5ff00f18b Mends a fault of my own in 5058896b5: lists of benches that doubled until a day took no end. Never take 5058896b5 without it.
- d1c4615ae Nobody misses his week because others have come along. This is the one with a visible effect, see `measured`. It no longer reverts by itself (one conflict in memory.rs).
- 29036b35b The smoke test. 0443dccc3 `people` compiles without a warning. bdb209eb1 and f8bd439d0 A treaty without a number and six open points.
- NOT for merging: try/group-shares-switches, a trial program in which seven of the mends can be switched off by a letter in the environment (OFF=W).

**done**

- STEPS 1 AND 2, SAID ONCE. Cause: four functions decided by hand which of 98 fields go along, and each left out about half without saying why. Now the fields lie in Sums (added up, divided by heads), Means (blended), Habits (of whoever founds the group), Holds (what stands in the books), Days and Coming (what is on its way to a new group). A field that nobody has decided about does not compile, and one that is named and not used gives a warning. Wants, slots, hours, benches, roofs, own ground and shops name their fields in the same way. I chose six structs and not five, because what is on its way to a new group follows none of the other rules.
- STEP 4, FARMS. Of 117 fields 36 were copied and 81 left out without a word. All stand there now with a reason. It worked the same afternoon: main renamed a field of the farms, and the compiler asked at once what becomes of it.
- HOLE 1, BENCHES. A small group folds on the very day on which it has set to work, so not only its benches were lost but also the answer to a whole week's work. Both go along now.
- HOLE 2, SCHOOL. A small group folds just after it has been counted, so there it was the wish for lessons that was lost for some two months. Lessons that were paid for were lost where land changed its market and where a town ended.
- HOLE 3, HUNGER. It goes along with those who fold and with those who go with their land. I first let it go along with everybody who moves and took that back: it decides whether people give a place up, and whoever has moved has just done so. A few hungry people do not make a large group hungry: where all have enough, taken together, the hunger is over.
- FOUND BESIDE THEM, USED TO. How well a group lives was mixed with whoever joined it, and how well it was used to live was not. A group that took in poorer people therefore believed it was having a bad year and put children off.
- FOUND BESIDE THEM, HIRED TWICE. In a town that had just been founded all hands stood in the market for hire although their old places followed them in the books some days later.
- FOUND BESIDE THEM, MISSED WEEKS, the largest of all. If the weekday of a group fell on a day on which people had just come along with their land, its week was left out: nobody ate from the larder, worked at the bench or counted his coin. A group that was there before waits one day at the most now, and a week that was put off is held on the next possible day.
- SMOKE TEST `iso-run check --only "cut in two"`: in a country that has lived for three weeks every group is cut in two and joined again, a third of each begins a new group, and the smallest group of every town moves in with others, by the functions of the game. It also counts benches and places at work. With two old holes put back it failed with 9,460 counts, and later it found a real slip of mine.

**not done**

- The three things that the farms forget when a town is founded are named in the code and in OPEN.md and not mended: how often fodder ran short, steers half broken to the yoke, and the farms' yards. The brief asked only for step 1 there.
- I ran nothing in Stella's late country (branch try/group-shares on look/hot-lands). The first part shows the same history without it. For the missed weeks it would be worth a look, because I do not know how many fields change their market there.
- I did not weigh each mend by itself. Four were switched off one at a time (missed weeks, hunger, parted hours, what people are used to); the others were only lived all together.

**measured**

- SAME HISTORY, the first part on main: tools/alike.sh night-tools SAME.exe (main 3a37b6005 against 713d2da5b). Planet 3 luck 2 for 3 years, the cool country luck 1 for 3 years, planet 7 luck 1 and planet 5 luck 2 for 1 year, small regions begun in 1900 and in 1990 for 1 year, planet 5 at 60 by 80 km for 5 years. Every figure of every month is the same; only the order in the save differs.
- SAME HISTORY before that, on the older bases night-ground and night-engines: the eight usual countries, the longest 8 and 14 years. No town is founded in any of them, so I added three in which two or three towns are founded within 3 to 4 years (planet 3 lucks 2 and 4, cool country luck 1). The same.
- SMOKE TESTS: all 59 passed with the end state (9cb5279d8; only pages of text have changed since), in 937 seconds.
- MISSED WEEKS, cool country (planet 5 at 48,-20, 120 by 160 km), lucks 1 and 3, by heads, the same program with the mend off and on. Off: 15.7 and 18.6 in 100 household weeks fell out in 1752, 13.7 and 12.0 in 1753, with up to 49 days between two weeks. On: every week is held, 6, 7 or 8 days after the last. It begins at the end of 1751, when a field sells in another town on most days. Printed in D:/WS/isostate-work/scratch/group-shares/weeks-missed.txt.
- ALL MENDS, cool country, lucks 1 to 6, 1750 to 1754, against night-silver (tools/weigh.py; the program before the last two small mends): land under the plough +3,291 hectares of 327,664 (t +1.3); births -1,501 of 67,723 (t -6.6, fewer in all six); deaths +2,075 of 48,395 (t +1.5); people at the end -3,679 of 404,410 (t -2.5); hungry +1,258 on 2,051 (t +1.6); prices 114 against 129 (t -4.0).
- WHICH MEND DOES IT, the same country, four years, births and deaths against night-silver. All mends: -941 and +1,914 (6 lucks). Without the missed weeks: -231 and -170 (3 lucks). Without the hunger: -1,063 and +3,156 (3 lucks). Without the parted hours: -1,014 and +965 (5 lucks). So it is the missed weeks: the older program saved the food of every week that was left out, and that hid hunger.
- END STATE, 1750 to 1754, lucks 1 and 2, against night-silver. Planet 3: land +10,430 hectares of 261,800, deaths -839 of 45,768, people -792 of 386,536. Cool country: land +9,104 of 329,508, deaths +3,580 of 48,683, people -5,267 of 403,952.
- SPEED: thread seconds a day 0.4549 against 0.4696 on planet 3 and 0.4454 against 0.4558 in the cool country, two lucks each. No slower.

**goals**

Over the first five years, 1750 to 1754, held against night-silver. LAND TAKEN IN: somewhat more, 3 to 4 in 100 more hectares under the plough with the end state on planet 3 and in the cool country (two lucks each), and 1 in 100 more over six lucks of the cool country, which can still be luck. TECHNOLOGIES USED: unchanged, 8 ideas known and 3 in use. WORKS AND INVESTMENT: no clear change. Works at work are 132 more of 3,197 in the cool country and 90 fewer of 2,880 on planet 3; investment is 0.3 to 0.4 of a percentage point lower in both, which is within luck. PEOPLE DRAWN OUT OF THE FIELDS: 45.2 against 44.8 in 100 live off the land in the cool country and 42.5 on planet 3 as before. Beside the goals the cool country has more hunger and 1 in 100 fewer people, because its households now eat in every week. The first part (the tag) changes nothing at all.

**same history**

False

**changes what is kept**

True

**weak**

- 1. THE MISSED WEEKS (people/memory.rs, Coming::holds_week). I am sure that the weeks fell out and that they are held now. That this alone explains the additional deaths in the cool country rests on three lucks with the mend switched off. The cool country gets harder by it. Whoever takes the branch in should expect that and not look for it in his own piece.
- 2. A WEEK THAT IS HELD ON THE DAY AFTER OTHERS HAVE COME (people/along.rs, goes_on_as). Those who have come this very evening count with their mouths, and their corn, coin and places follow in a day or two. It is a small part each time. But in that week the group reads its places in the books, and hours of theirs whose place has not followed yet could be offered twice.
- 3. BENCHES ON THE DAY OF FOLDING (at_bench_now in passing.rs, as_one in making.rs). The answer finds its bench by its place in the list until the next week. If something was dug and the other group has its week on the very next day, the answer can reach the wrong bench or none.
- The hang: my first version of the benches doubled a list with every field that changed its market, and three of four lives stood still in 1751. All 59 smoke tests had passed before that; only the lives of several years showed it. It is mended, the smoke test counts the lists now, and 6 lives of the cool country and 2 of planet 3 have since gone through to the end of 1754. Nothing longer has been lived.
- Hunger that begins anew for whoever moves is a judgement of mine and not a measurement: the lives show no difference that can be told from luck.

**elsewhere**

- FOR EVERYBODY WITH OPEN WORK IN `people`: conflicts are nearly all names. In your copy run `git merge -X ours main` once this is in (`-X theirs` when a branch is merged into main), then `python D:/WS/isostate-work/scratch/group-shares/regroup.py` in the folder of the copy. It asks the compiler where a field is no longer found and writes the new name there. It took in engines (8 places) and one-roll with shape-1 (25 places) without a slip. Because -X decides whole passages, look at the diff afterwards; one door in world/src/lib.rs was lost that way.
- TOOL for a run that stands still: `python D:/WS/isostate-work/scratch/group-shares/stacks.py PROCESS-NUMBER` prints where each thread stands, by function names. The path to the debug information is written in its text and has to be set to your own target/release.
- fields/src/ground.rs, hand_over, and fields/src/lib.rs, town_gone: the farms' yards are never handed on, so a town that ends loses them. fields/src/town.rs, begins_with_its_own: `lived` (shortage of fodder) and `yokes` are forgotten in a new town. In OPEN.md.
- fields/src/choose.rs: from the end of 1751 a field sells in another town on most days (172 in two months in the cool country, luck 1, none more than twice in two years), and each time all who live from the land in both towns are cut and joined. In OPEN.md. It is worth asking why so many change so late.
- people/src/working.rs, week, beside fields/src/places.rs, hand_over: whoever stays behind can give up places on the day after others have gone with their land, because the books still show him the hours of both. Read in the code, not measured. In OPEN.md.
- people/src/moving.rs and learning.rs, goes_to: the rent of those who move is reckoned by them and by those who stay until rooms are given up. people/src/passing.rs: whoever moves reckons without taxes for some months, and of two trades that become one the skill is the mean by heads. In OPEN.md.

**ready**

True

**pictures**

