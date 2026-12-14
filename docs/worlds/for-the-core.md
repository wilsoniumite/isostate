# What the worlds ask of the core

8 December 2026. What the first two worlds and the thousand-year runs found
that belongs in the core, in the order I would take it. Stella's rule for this
work is that what generalises the core goes into it soon, before the branches
drift apart. [inventory.md](inventory.md) is the whole survey of what ties the
core to our history; this page is what the runs have actually run into.

## 1. Land the world files now

Done: landed on main on 10 December 2026, as one commit with the mends the
landing asked for (a world's changes to the tree, or machines, where they would
do nothing, are refused by name). Four parameters, each empty by default:
`tree.leave_out`, `tree.world`, `tasks.file` and `abroad.file` (README.md here
says what each does). All four are refused as edits in the middle of a run
(`params::Rule::AT_START`) and left out of a run's `params.json` while empty, so a
run without them is the run it was: seeds 7 and 22 to 1900, the worlds' build
against `main`'s (f6df60c), 0 of 1,278 facts differ. `tests/worlds.rs` has
fourteen tests, and reads every world kept in `data/worlds/` whole. At the
landing, on Windows (10 December): the gate's eight regions (`--seeds gate`),
0 of 1,274 facts differ from `main`'s build; islands 1 to 8 from both starts,
0 differ from the gate's sweeps; every golden hash kept.

The core's tests, in a cloud container (8 December): the whole set at once ran
out of the container's memory and time, so what did not finish was run again
a program at a time. 74 of the 84 programs pass, `worlds`, `tree`, `tasks`, `abroad`
and `edits` among them; 11 tests in 10 programs fail (`test_island`,
`golden_game`'s two, `power`, `sweep`, `carriage`, `people`, `carting`,
`courses`, `prices`, `works`). Every test that fails there fails on `main` too, built from its own
checkout in the same container, with the same words. The tests' frozen island
moves on that machine, and the globe's land, which shares its water and cells,
very likely with it, so every hash taken elsewhere moves too; not traced (the
fault is in backlog/for-the-bugfix-round.md). The golden game's hashes, both starts and both
centuries, and stage one's are the same to the bit as `main`'s there, which is
what "a run without the files is the run it was" needs. The gate, on its own
machine, is the judge of the hashes themselves.

What it touches: `tree.rs` (`lay_raw` takes the names to skip and the names
gone; `lay_world` and `files` are new), `content.rs` (the content carries the
table of years abroad, which `abroad::idea_year` and `use_year` now read in
place of the one built in), `abroad.rs`, `tasks.rs`, `edits.rs`. No save and
no record changes: `Content` is not written anywhere.

It is the change most likely to collide with others later, since every piece
that adds to the content's laying passes through `lay_raw`.

## 2. A people that ages without a restoring force

The game's people, played on past 2050, fall by 0.6 per cent a year for seven
hundred years, to a sixtieth of their peak ([long-runs.md](long-runs.md)).
Children a woman settle at 1.7, and nothing the region becomes moves them:
neither a real wage that goes on rising, nor the emptying land, nor the cheap
food.

This does not touch the game, which ends by 2050, nor the tests. It touches
every world that runs long, and the fantasy world in particular, which wants
centuries of history. Three answers, for Stella to choose between:

- **Leave it**: the game ends in 2050, and a world that runs long holds its
  people below the transition, as the still world does by never passing the
  schools acts.
- **Births that answer to room**: land or housing per head, which grows as the
  people thin, raises births. Our own record has little to fit it to after
  the transition.
- **A floor under the wish for children**: the fall in births that schooling
  brings stops at replacement or a little under. That is a choice about the
  future, not something learned from the past.

## 3. Each gate of the calendar keyed to its cause

The tree as it was in 1900, played to 2050, dies out: the schools acts come by
the calendar in 1900 (`state.book_from`) and cut births, while the medicine
that would lengthen lives never comes. Held back, the people hold at some 600
thousand (README.md here, first finding). The still world sets ten gates past
its end by hand; a world with its own history cannot do that for every rule.

*Corrected 10 December 2026.* This part first asked for each gate keyed to an
idea, as `lorry.from_motor` is, in place of a year. Step 4 of the order toward
a stable core does not do that, and a world should not plan on it:

- **Ideas and machines lose their years.** Under step 4's first stage
  (`tree.causes`, [../rules/causes.md](../rules/causes.md)) no idea and no
  machine for tasks has a year before which it cannot be found; each machine
  waits on an idea; and the world's years for each idea are history's, in a
  table a world may replace (`abroad.file`). A world's ideas are found on what
  its region makes, or brought by its own sea. Both world files here are
  written in that form now, and read the same with the switch off and on.
- **The acts of the state stay dated, as data.** Step 4's fifth stage moves the
  book's acts (the schools acts, the pensions, the act that put main roads on
  the rates, the universities' foundings) out of the code into lines of data,
  each an act and the year it came in with its source: England's for the
  settled start, New Zealand's for the colony. The causes of those acts in
  history (the franchise, the parties) are not in the game, and a threshold on
  the island's income standing in for them was refused as a year in disguise.
  So the acts are not keyed to ideas. A world that wants other acts, or none,
  lays its own file of them in place of the start's, as it lays its own table
  of years abroad. *Built, asleep, on 11 December 2026:* under
  `state.book = "history"` the book is `data/book.toml` (`[settled]` and
  `[landfall]`, a line an act with its source), and a world names a file of
  its own in the same form as `state.book_file`, read as the run begins in
  place of the one built in, and left out of params.json while it is empty.
  The still world has one, with no line in it (`data/worlds/still/book.toml`,
  [still.md](still.md)); under the default book it still sets the dates past
  its end.
- **`lorry.from_motor` and the trunk road's date go**: trunk roads may come
  from 1750 wherever they pay (the same stage), so that gate is not a pattern
  to copy either.

## 4. Machines for tasks laid over by name

The steam world copies 195 lines of `data/tasks.toml` to change eight machines,
and those lines will drift from the game's as the game's file changes
(`tests/worlds.rs` reads the world whole, so it will at least fail, not silently
differ). The same laying as `tree.world` for the tasks' file, an entry named
changing only the keys it writes, would keep a world to its differences. Small
and of the same pattern as `lay_raw`.

## 5. Ways as data

A world's airship, ferry or road of the gods is a way that ignores the ground,
and ways are code (`ways.rs`, `railways.rs`, `highways.rs` and others). Not needed for the agrarian
world; the steam world has done without. Step 3 of the order of work.

## 6. Long runs: the works' table first

At a thousand years nothing breaks: no run fails, nothing turns to not-a-number,
and the books balance ([long-runs.md](long-runs.md)). The limit met first is the
works' table, and the still world meets it, not the game. A works' place is never
given back (`firms.rs`), and a still region's works die and are founded for
ever: 12,400 to 23,200 of the 60,000 places (`F_max`) in a thousand years,
where the game, whose people thin, used 7,100 to 13,900. At the fastest rate
the table is full some 2,600 years from the start, and no works is founded
after (`works_table_full`). An agrarian world with three thousand years of
history needs the places of dead works used again (the inventory's fifth
generalisation); until then `F_max` can be raised by parameter, at the cost of
memory.

Money, at 1.75 per cent a year, is the one quantity that runs away, to 1e14,
and with it the books' worst error (4e-9 in goods against 2e-10 to 2050). A
still world sets its growth to nothing, and its books are better than the
game's (2e-12 at worst). Not tried: the record's year in a byte from 1645
(`BUILT_YEAR0`, full in 2155), which a sweep does not write, and the viewer,
which plays to 2050 at most.
