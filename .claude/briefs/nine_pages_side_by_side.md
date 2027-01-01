# The nine parts write their nightly pages side by side, each on its own

1 January 2027. The last of the four changes in `shapes_that_forgive_nothing.md`, after times as types, "who is that now?" and one door for a works.

**What is wrong.** Every night the nine parts write their pages one after another (`crates/world/src/parts.rs`, `post`), because each is handed the whole board to write on. Two things follow:

1. The night is 19 to 25 ms of a day of 130 to 145 (`.claude/reports/day-30-dec/for-the-architecture-review.md`, an old figure: measure it again before you begin), and some 12 ms of it is this, on one thread.
2. Nothing but habit says whose page is whose. A part can write on another's page, or read one that is written later the same night and so find there what stood yesterday, and it compiles. The order of the nine is explained in one comment.

**What is wanted.**

1. **Each part is lent its own pages to write and nothing else.** The way I would try first: the board's fields stay where they are and keep their names, so that no reader changes; one function of `board` takes the board apart into nine bundles of `&mut`, one for each part, and `post` takes the part's own bundle. So nothing is drawn up twice and pinned up afterwards, and the compiler knows who writes what. `Parts` holds the nine by their types, so `post` need not go through `dyn Part`. If another cut comes out shorter or plainer, take it and say why.
2. **What a part reads of tonight's pages** (works the laws, merchants the towns, perhaps more) is lent to it openly, in the signature. From that follow the waves: who can write at once, and who waits for whom. Find out which reads there are, and write them down where the waves are, in place of the comment that is there now. If a part reads yesterday's page of somebody who writes later, leave it so, and put it on a list for your report: whether it is a fault is a question of its own.
3. **The pages that several write** (`trust`, `uses`, `would_have`, and whatever else you find, `treasury` and `laws` among them): each writes a part of it that is his, or hands his lines over to be put together in a fixed order. Nobody's lines may depend on who was sooner.
4. `base::watch::apart()` has to go on doing one after another, as for `act` and `hear`, so that the stopwatch tells the truth.
5. If one part's page is most of what is left, see whether its own lists can be written by several threads in a few lines. Do not go further than that.

**What must not happen.** No change in what anybody reads on any morning. No second board, and no page copied every night that was not copied before. No longer day on one thread.

**How it is held.** The same history to the bit (`tools/alike.sh`), with one thread and with eight, for 1750, 1900, 1990 and a new land; the length of the night and of the day before and after, on a large country of 1900 as well, on one thread and on eight; all smoke tests. What is kept should not change its form; if it does, say so.

**What counts.** If the night gains less than five milliseconds and the code comes out longer and no plainer, say so and hand in only what makes it plain who writes what. That a part can no longer write on another's page is worth having without any gain in speed.
