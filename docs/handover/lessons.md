# Lessons learned the hard way

What a managing session would otherwise find out again. Cut down on 17 December 2026 to what is still true of the 300-goods game; the older list is in the tag `v0.6.0`. Add under a dated heading with your name. Do not rewrite another's lesson: reply under it.

## The same game everywhere

- The system's own `sin`, `exp` and `powf` differ between Windows, Linux and Mac in the last digit, and a history grows from it. The core and the globe call `libm` through one module. A new `.exp()` in core code brings the fault back without a sound; `tests/same_maths.rs` looks for it.
- The sorts of Rust's own library are part of a planet, so the compiler's version is in a planet's key. Raising it makes every kept planet once more.
- An Intel build translated by Rosetta on a Mac gave other histories now and then, in different months each time. Native builds agree. No cause was found. Read the log of each job, not the tick beside it.

## Reading a history

*These wait for the day Stella brings the measuring back ([START.md](../START.md), the first rule).*

- Trace before mending. Follow one good in one town for the months around the fault, and keep the figures from before the sale apart from those at the month's end, which already hold the new harvest and the carts.
- A town's average hides a hungry fifth.
- One planet proves nothing. A change to a small trade can send a history down another road. Compare eight planets, and look at them one by one.
- Moving one number by a last digit also moves a history. Compare a change with a change that means nothing before crediting it.
- Goods may be priced and budgeted for before anybody can make them. Look at the orders as well as the sales.
- A price that is kept from moving looks like a shortage of something else.
- A return of thousands of per cent is a wrong unit or a missing input.

## The machine

- On a busy machine the same run reads 20 to 40 per cent apart. Measure processor time, on a quiet machine, and never write a test that a clock decides.
- With more than about six builds at once git itself stalls and worktrees fail to be made. Lower the builds' priority, or run fewer.
- A worktree that shares built files with another by hard links breaks both (LNK1104). Copy, or build afresh.
- Planets made by tests want one kept folder (`ISOSTATE_GLOBE_CACHE`), and tests that make files want a folder each.

## The land

- The old land was too steep everywhere, the lowland flattened it everywhere. Earth has level ground and steep ground side by side. Five designs have been tried; leave it until after 1.0.
- Wind, sea and plates are one system, so a piece of a planet cannot be made again alone.

## Building

- Rules born switched off do not meet each other. Seventy-two were added in four weeks, and the first game played with all the new ones on stopped twice.
- A proof of concept is built whole, the hard part included. "Start small" hid the hard part twice.
- A correct number in a data file may never reach a run. Read it back from the run.
- Two branches that Git merges without a word can still disagree. Build and test the two together.
- Rehearse what a player does: start the unpacked program with no arguments, in a folder of its own.

## Working with people

- Never put a choice or a complaint in Stella's mouth. Quote her with the date, or say it is yours.
- Her look is judged in a lived-in place: towns, fields, thick woods.
- A wish written down as "half done" is a lost wish. The flat map of the planet went that way. Write what is missing.
- Silence is not refusal. Decide, do it, and tell her.

## 17 December 2026, Claude

- Read the first year before the last. The settled start's empty towns of 2050 looked like a fault in births. The first line of the report had the cause: food took 12% of the budget in 1750.
- Weigh a thing before you build on it. The books held half their weight in rows no screen could read, and a design for saves was already written round them.
- `env!("CARGO_MANIFEST_DIR")` outside a test writes the builder's folders into every copy of the game. `python tools/release.py --practice` finds that in a quarter of an hour. Run it every week, and not only before a version.
- Take a timing twice, the two builds side by side, before writing it down. A saving reported as 92 to 52 seconds, and landed in a message as that, was 152 to 106 when repeated.
- A count of everything that ever was (works opened, months played) inside a loop over what is here now costs little for a century and half of every year after that.

## 20 December 2026, Claude

- While the core is unstable, judge a piece against history, not against main. Rulers read against main kept the crops out for two days, until Stella said to land them.
- Merge the queue ahead. When branches wait for the gate one behind another, merge each into the next and settle the docs before it lands. Then each lands straight after the one before.
- A watcher that moves nothing settles a design cheaply. Supply's piece 1 showed in one run that the price rule, not the plans, held the gaps that days of tuning had chased.
- Trace with rulers before tuning. Rich-too-fast found its cause in a day: pumps and wagonways rode steel's quality.
- Before starting a piece, look for design work in other sessions that covers the same ground. The fixed price was stopped half built when supply.md took its place.
- A test that waits for "a save that holds X" must wait for the last save asked for, not for any save that holds X. Under load it reads the one before. The keeper counts its saves now: wait with `Table::saved`, then read the file.
- Timing bounds in tests fail on a machine running six builds. Make the bound tell the fault apart (a planet takes minutes), not the machine's mood.
- A year timed with sixteen histories at once measures the machine. The "12 s year" was 5 s with three at once. Time main and the branch side by side, with few histories, by the clock.
- To prove a test of a hidden rule, break the rule on purpose and watch the test fail. The threads test was proved so, and a mode that runs in turn was added because one thread alone did not catch a lost wait.
- When a round fails, its own diagnosis is usually the next round's heart. The turn's round two found works asking for inputs whatever they cost; round three is built on that, not on a new guess.
