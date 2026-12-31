# Times are types

First of the four changes of shape (`shapes_that_forgive_nothing.md`). 31 December 2026. Lane A: the same history to the bit, but for commits that mend something and say so.

**What is wrong.** 21 of the 183 faults that the first fleet found were a figure by the week read as one by the month, a month taken for a year, and the like. What a figure is measured in stands in its comment (`HoldLine::brings`: "Pounds a year that have come from it"), and whoever reads it from another crate has to have read that. Some nine hundred lines turn one time into another by hand, twenty constants in twelve crates say how many weeks a year has,
and they do not agree: a month is 30 days in the markets (`cost/whole.rs`, `board/pages.rs` 614, where a year has 360 days thereby), a twelfth of 365 days in `cost/ahead.rs` and `state/hall.rs`.

**What is wanted.**

1. In `base`, one small page (`rate.rs`): a figure by the day, by the week, by the month or by the year is a type of its own round what it holds (`f32`, `f64`, `Amount`, `Coin`), kept in a save as the bare figure, so that `world::FORM` stays. Two of one kind add up; two of different kinds do not compile together; a share of one is one; a price times an amount by the week is coin by the week. One function each turns it into another, and one takes it over so many days. How long a month and a year are stands there and nowhere else.
2. **The pages of the board first,** for there one part reads what another wrote: every field whose comment or name says a day, week, month or year, and the functions that answer such a figure (`cost`'s too, as far as other crates call them). Then what the record keeps and the screens and map views tell, where the unit that is shown follows from the type and is not written beside it.
3. Inside a crate only where two units meet. A sum within one function that never leaves it needs no type. Nobody wants every number wrapped.
4. The twenty constants go.

**How it stays the same history.** Sums differ in the last bit when they are done in another order, and one bit is another history. So first the types, with the sums as they stand; `tools/alike.sh` after every few files. Where a figure turns out to be read wrongly, STOP, put it on a list with a way to see it, and mend it in a commit of its own at the end. The different months are brought together last of all, in one commit, which is judged like a change of a rule (six countries, `tools/prove.sh`).

**Not wanted:** a library for units of every kind (tonnes, hectares, hours); a macro that nobody can read; a type that has to be taken off and put on again at every line. If a page becomes harder to read than it was, the type is at the wrong place: say so.

**Done when:** no crate reads a figure by time off the board without its type; a figure by the week added to one by the year does not compile (a test shows it); the history is the same; and the list of what was read wrongly is handed in, each mended or with a reason why not.
