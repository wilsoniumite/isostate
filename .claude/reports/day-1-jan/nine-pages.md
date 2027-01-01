# Nine pages side by side: what the builder handed in, 1 January 2027

In `main`, the same history to the bit, so there was no second reader.

## built

**commits**

- 072d215ca: each part is lent its own pages of the board at night and nothing else (new file crates/board/src/whose.rs); the order of writing is still the old one
- a028ed2a5: whoever does not wait for another writes beside him; what comes off the land is written first, and the length of a day of work is worked out once for all who write by it; new treaty 'Whose page is whose'
- 65b3fc681: SPEED.md, with the figures before and after. The tag ready/nine-pages-1 stands here; the branch is piece/nine-pages, begun from main c467d0a93, which was still the newest main when I handed in

**done**

- Whose page is whose. Before, every part was handed the whole board and only habit kept it to its own pages. Now Board::taken_apart lends each of the nine its own pages, and what a part reads of the others stands in the signature of its post. Writing on another's page, or reading a page while it is being written, no longer compiles. Every page is named in taken_apart, so whoever adds one has to say whose it is. post has left the trait Part, because each part now has other arguments.
- Pages that several write. For who is trusted (trust), who has ended (over), who uses what (uses) and what somebody would have (would_have), each part hands in its own lines and they are put together at the end in one fixed order. For trust and over the lines carry the part's own kind of number (GroupId, WorksId, MerchantId and so on), so nobody can write in another's name; for uses and would_have the putting together strikes and sorts by the part that handed them in, but the name on a single usage line is not checked. What ideas and laws change goes through a door (EffectLines) that replaces only the lines of laws or only those of ideas. Merchants can write no more on the price lines than what a load is worth and what it fetches.
- Side by side. The laws come first. Then towns with people behind it, beside knowing, what comes off the land, and banks. Then fields, works, trade and building all at once. Before, all nine went one after another. The table over Parts::post in crates/world/src/parts.rs says what each part reads of tonight and what of last night, in place of the old comment. With --apart they still go one after another (tried once: the same mark).
- Two needless waits removed. Merchants waited for everything that fields writes because of one page (off_land) which depends on nothing else of tonight, so it is written first. Works, building and fields needed the laws and the lines of the towns and people only to ask how long a day of work is, and worked it out anew for every works and plan; cost::DayHours does it once. That took works from 1.23 to 1.05 ms and building from 1.06 to 0.91 ms a day (planet 5 in 1901, 120 by 160 km, eight threads, mean of two runs).

**not_done**

- No part's own lists were split among more threads. In the last wave fields, works, trade and building take about equally long (1.1 to 1.2 ms each in the film of one day of 1901), so none of them is most of what is left.
- The late country of Stella's long game was not run with this: the piece changes no rule, and the large country of 1901 shows the speed.
- piece/purses had not landed. It changes two lines inside State::post (spent, and the new gives_back) that I moved out of 'impl Part' into an 'impl State' just before it. Expect one small conflict in crates/state/src/lib.rs, to be settled by making the same two changes there. I read this from its diff and did not try the merge.

**measured**

- All times are means of short runs of old (main c467d0a93) and new in turn from the same kept morning, with run --stopwatch and the builders' profile, while others were at work on the computer.
- Large country of 1901 (planet 5, 240 by 300 km, 29 towns, 1.77 million people at the start), six threads, two runs each of 15 days: the pages took 16.3 ms a day before and 7.9 after, the whole night 28.8 and 20.3, the day 566 and 550.
- Planet 5 in 1901, 120 by 160 km, 10 towns, eight threads. Two runs each of 30 days: pages 5.9 and 2.9 ms, night 11.9 and 8.9, day 216 and 215. Four runs each of 20 days on a busier computer: pages 8.8 and 4.7 ms, night 17.5 and 13.3, day 270 and 266.
- The same region in 1751, 6 towns, eight threads, two runs each of 40 days: pages 2.9 and 1.9 ms, night 5.6 and 4.5, day 40.9 and 40.5. In so small a country the gain stays under five milliseconds.
- One thread. Planet 5 in 1751, four runs each, --work: pages 6.4 and 6.2 ms, day 134.9 and 134.0. Large country of 1901, two runs each of 9 days, --work: pages 30.8 and 28.9 ms, day 1,655 and 1,675; the pages and the night are shorter, and the one per cent on the day lies in steps that I did not touch and I take it for the noise of two short runs.
- tools/alike.sh old against new: the same to the bit for 7:1, 7:2, 5:1, 5s:2 (one year each), 7/60x80@1900, 7/60x80@1990, 5/60x80 (8 years), 7/40x60 (14 years) and new land 7n (2 years). The first commit alone was held against the usual eight countries: also the same.
- With eight threads the new program gives the marks of the old one on one thread for 1990 (aa95ef4e137ed281) and for new land (15b59330a3bc3d4c). For 1751 (40 days) and 1901 (20 and 30 days) old and new both ran with eight threads and agree; the large country agrees with six.
- Towns founded by hand on the way, since none came about by itself in those countries: planet 5 for three years (6 towns to 9) and planet 7 (to 8 towns), and planet 7 for 420 days with its smallest town emptied twice and one founded. Old and new agree in every mark.
- iso-run check --all with two threads for each copy: all 63 smoke tests passed in 334 s, among them 'one thread and eight live the same history'.
- Length: 922 lines in and 582 out over 34 files; much of that is bodies that moved or were indented. whose.rs alone is 262 lines.

**goals**

Nothing changes for land taken in, technologies used, works built or people drawn out of the fields: the history is the same to the bit.

**same_history**

True

**changes_what_is_kept**

False

**weak**

- 1. The compiler sees that nobody reads a page while it is written, but not of which night it is. If somebody swaps two steps in Parts::post (crates/world/src/parts.rs), it can still compile and a part then reads another night's page. Only the table over the function and the marks guard that.
- 2. The edge where a town begins or ends. How old news is gets laid out by last night's number of towns (KnowingPages::look_who_hears) and is asked with tonight's (Hears), as before; DayHours has an answer of its own for a town that has no row. Founding was tried by hand and agrees. No town ended in any country that I know of: the one I emptied twice filled again. A night of long lives should show that.
- 3. Apart::put_together writes trust and over wholly anew, so it is right only when all nine have written. The first day calls it with knowing alone (crates/first_day/src/begin.rs, what_is_known), where both lists are still empty. Whoever lets a single part post later would wipe the others' lines.
- The code is longer: about 340 lines net, most of them the naming of every page in whose.rs. I think that is worth it for the guard alone; the speed counts only in large countries.

**elsewhere**

- Reads of last night's pages by parts that write earlier, left as they were. Whether any is a fault is a question of its own:
- crates/towns/src/sale.rs:70 (at_home): reads lane_of before tonight's is written, so by reading the code a street laid today in a village counts for one night as a street of the town, in the third figure of at_home. I did not look for a case of it. It also takes the town of each family from last night.
- crates/state/src/lib.rs (State::post) and crates/state/src/order.rs:122 (kept): who keeps a law and how many hands the state has go by last night's towns and ways of living, but by tonight's laws.
- crates/people/src/telling.rs (People::post), on New Year's Day only: who still holds fields is read from last night's holdings.
- crates/knowing/src/lib.rs (Knowing::post): it lays out its rows by last night's number of towns, so a town founded today is heard of tomorrow. The comment in crates/world/src/day.rs says that this is meant.
- crates/world/src/day.rs (night): the least trade that says what an hour is paid (cost::a_whole_hand) goes by last night's towns, for it is asked before anybody posts.

**ready**

True
