# Who is that now?

Second of the four changes of shape (`shapes_that_forgive_nothing.md`). 31 December 2026. The same history to the bit, but for commits that mend something and say so. After `times_are_types`, which is in `main` (0.18.36).

**What is wrong.** 27 of the 183 faults of the first fleet were somebody who is no more and whose name went on standing in somebody's list: a family that moved in with another and is still waited for, a town that ended with a fish landing half built, a toll road cut in two whose second half nobody entered (finds 0, 1, 21, 23, 24, 44, 70, 109, 130, 138, 144 to 146, 175, 180, 188 and others in `what-the-fleet-found.md`).
Each was mended where it stood. Two causes are left, and the next piece will make the same faults again:

* **The question is asked in seven ways.** `Board::gone_since` and `Board::goes_on` answer it for everybody but the farms and the council of a town; those are answered by `next_of` in `world/over.rs`, which no part can call. Beside them stand `Board::heir_of` (families only, asked by `fields` and `screens`), `who_now` in `towns/today.rs`, `next` in `building/hearing.rs` (`follow_owners`), `heir` in `banks/found.rs`, `now` in `people/passing.rs`, `now` in `ways/net.rs`.
* **Nobody can say what a part holds.** Whether a list still names somebody who is gone is seen only by whoever reads all nine parts, or in a country after decades.

**What is wanted.**

1. **One answer, on the board:** who somebody is today, followed to the end, for every `Party`, the farms and councils of towns that ended with them (`next_of` moves there; what it asks of the books is handed to it). Likewise for a town, a link and a site or tract that was cut, as far as somebody else holds its number. All that stand outside the part to which the thing belongs ask this. A part may keep a quicker way for its own, who went this very morning and are not on the board yet: it says so there, and both have to agree by the next evening (a check in the smoke tests).
2. **Each part names what it holds:** one function of the trait of the nine parts, say `names(&self, each)`, that goes through every list it keeps and gives out each party, town, link and site in it, with a word for the list. No list is left out silently: what may name the dead (a chronicle, the history of a works, news) is given out as such, with the reason in half a line.
3. **The program looks for the dead by itself.** From 2 a smoke test: after some years in a small country in which towns end, families join, banks shut and links are cut (make it happen by hand where it does not happen), nobody who has been gone for longer than a month (say how long it may take, and why) stands in a list that is for the living. And `iso-run` prints the same for any kept world, by list, so that the long lives can be asked.
4. **What the test finds is mended,** each list by the one answer from 1, in commits of their own at the end. Where nine parts do the same thing for the same call (`TownGone` is heard in seven of them), one place that walks the lists and puts in the new name is better than seven that each forget one. Do it that way if it makes the parts shorter; say so if it does not.

**How it stays the same history.** 1, 2 and 3 change nothing: `tools/alike.sh` after each. Name the commit up to which that holds.

**Not wanted:** a common base for families, firms and banks (decided on 28 December); a register kept beside the board that has to be kept in step with it; a walk through all lists every day of the game, for the test and `iso-run` may be slow and the game may not.

**Done when:** `heir_of`, `who_now` and `next` are gone or are one line that asks the one answer; a list with a dead name in it fails a test; and the list of what was found is handed in, each mended or with a reason why not.
