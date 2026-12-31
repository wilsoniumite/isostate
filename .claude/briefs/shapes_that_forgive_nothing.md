# Three changes of shape that would have made about four in ten of the fleet's finds impossible

Written on 31 December 2026 from the 218 finds of `.claude/reports/day-31-dec/what-the-fleet-found.md` (some 183 when the same thing seen twice is counted once). Counted roughly, by the words of their titles: 38 are of the first kind, 27 of the second, 21 of the third, 14 count or pay something twice, and 118 are single slips with nothing in common. Stella, the same day: "unifying stuff and just good healthy refactors might be valuable around this time."

**Not before the mends are in** (`piece/mend-*`): they have the same files open. One at a time, each proven before the next, and then the fleet goes out again, over the new code.

| | What | Why | How it is proven |
|---|---|---|---|
| 1 | **Times are types.** A figure by the day, week, month or year says so in its type, and only one function turns one into another | 578 fields stand on the board's pages and 17 have a time in their name; the economy, the record and the screens turn weeks into months and years by hand in 493 lines. Every slip becomes something that does not compile, for ever. What it finds on the way is mended in commits of its own | the same history to the bit: `tools/alike.sh` |
| 2 | **One answer to "who is that now?"** Families that joined, banks and houses that went over, towns that ended, streets and links that were cut: one register that every part can ask, and one place where a part says what it holds of whoever goes | `people` has such a function and keeps it to itself (`passing.rs`, `now`), `banks` has another (`found.rs`, `heir`), `ways` a third (`net.rs`, `now`), and the other parts have none | same history but where a find is mended |
| 3 | **One door for each thing that can happen to a works:** lit, closed, sold, refitted, turned into flats, given up, cleared. Nobody else touches its state | its state is held in five marks (`state`, `cold`, `for_sale`, `shut`, `homes`) that are set in 29 places in nine files. `light` is the first such door since today | smoke tests, and the count of works whose marks contradict each other, which has to be nought |

The third is for works only until it has shown its worth: projects, houses and banks have marks of their own. What is counted or paid twice has no shape in common yet; look at it again when the bill of public houses is mended (`state/build.rs`, `chores.rs`).

**No common base for families, firms and banks,** as decided on 28 December (`five-questions-skeptic.md`): these three are about how things are written down and not about who decides.
