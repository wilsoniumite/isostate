# One door for each thing that can happen to a works

31 December 2026. The third of the changes in `shapes_that_forgive_nothing.md`, after times as types and "who is that now?".

**What is wrong.** How a works stands is written down in five marks: `state` of the works, `for_sale`, `shut`, `homes`, and `cold` of each of its lines (`crates/works/src/memory.rs`). They are set by hand in some twenty places in ten files (`begin`, `ending`, `hear`, `mine`, `month`, `refit`, `year`, `memory`), and read in some hundred and seventy. Every place that sets one has to remember the others, and what hangs on them: the count of weeks it stood still, the age by which it is judged, the machines it had taken to, its shelf and posts, the loss its firm wrote down, the list of walls for sale on the board, the rooms a small bench hires, the news. About twenty-five of the 218 finds of the first fleet were one of them forgotten (`.claude/reports/day-31-dec/what-the-fleet-found.md`: 32, 116, 120, 142, 143, 153, 179 to 183, 186, 187, 195 to 201, 204 to 210). They are mended one by one; the shape that let them happen still stands. `light` in `year.rs` is the first door as it should be.

**What is wanted.**

1. **One value says how a works stands,** and it cannot contradict itself: what belongs to a state lies in it (since when it is cold, what is asked for it, whose hand shut it, that people live in its walls). "For sale and running" or "flats and shut" should be something that cannot be written. The same for a line, if that is simpler than what is there. Take the names and the cut that come out best, and leave the page on the board as it is where nobody gains by changing it.
2. **One function for each thing that can happen:** it begins, is lit, goes cold, is put up for sale, is bought, is refitted, becomes flats, is shut and opened by the player's hand, falls into ruin, is given up, is gone. Each does all that hangs on it, and says in its comment what that is. The fields are private to one module, so that nobody else can set them.
3. **A table** in that module's head or in `TREATIES.md`, whichever is shorter: which state may follow which. A step that is not in it is refused loudly in the smoke tests.
4. **A smoke test, or a question that `iso-run` answers of any country:** of every works, do its state, its lines, its firm's books, the landlords' list and the ground agree? It has to come out nought, and it is to be asked of the long lives.

**What must not happen.** No new rule of the economy. No second copy of the state beside the old one. No longer day: `iso-run speed` or whatever is used now, before and after.

**How it is held.** The same history to the bit (`tools/alike.sh`) up to a commit that you name, with the marks moved behind the doors just as they are; then each contradiction that shows itself mended in a commit of its own, with what it changed. What is kept changes its form, so tell the manager to raise `world::FORM`.

**Not in it.** Projects, houses and banks have such marks as well. Say at the end whether the same shape would serve them, and how many of the finds lie there; do not begin it.
