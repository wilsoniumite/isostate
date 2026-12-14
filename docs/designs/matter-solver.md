# Matter's linear programme tells the truth: the check, the second simplex, and the books read on the year's menu

Written on 14 December 2026, one of the mends of matter's route (`matter-route.md`). It serves two faults
found that day: the two source readings held back because the linear programme then reported optimal with
prices below nought (`matter-sources.md`, "Held, and then applied"), and the books that missed by up to 1.0
with plant on (`matter-plant.md`).

**Not asleep.** The check has no switch: it changes what the solver says, not what it finds when it was
right. The two readings move matter's numbers with every switch off, as a correction should. Nothing in the
game moves; the game reads nothing of matter's yet.

## In short

- **What was wrong.** `lp.rs` said Optimal when its simplex stopped, without looking at the answer. Its
  tableau, carried through hundreds of pivots whose steps run to a hundred thousand million in the scaled
  units, can lose its way to rounding: an entry of the entering column that is only rounding (about 2e-15)
  times a step of 4e11 pushes a basic value below nought, the ratio test reads that value as nought, the next
  pivot on its row makes an activity negative, and the error grows without bound. At the end the basis was
  solved afresh, its negative activities clipped to nought, and the answer called optimal. On the menu of the
  day the readings were held, lignite's hydrogen gave a metre of viaduct at 1750 for **nought hours** (every
  activity clipped) and the ironstone's siderite gave **73.9 hours with 36 prices below nought**. Phase one
  had the same blind spot: its artificials' sum ran to -2.8e10, which passed for a success.
- **The check.** Every answer is now read against the problem as given (`lp::check`): feasible (no good short
  of its demand, no site over its capacity, no activity below nought), the duals' signs (no price or rent below
  nought), the books (no activity in profit at the prices and rents), and the duality gap (the hours equal the
  demand's value less the rents). Each is relative, with a stated tolerance below. An answer that passes all
  four is optimal whatever algorithm found it: that is the theorem of linear programming the check rests on.
  One that fails is `NotOptimal`, with its check beside it. The sparse simplex of stage 2s (`sites_lp.rs`) is
  read the same way.
- **The second simplex.** When the dense simplex's answer fails, `lp::solve` gives the problem to the sparse
  revised simplex, which keeps the basis's inverse rather than the tableau and so keeps its precision, and takes
  its answer if that passes the check. On the menu of the day the readings were held, all three cases (lignite,
  siderite, both) now come out at **81.01 hours, no price below nought**, the books to 3e-16.
- **The readings apply.** Lignite is CH0.86, the ironstone's siderite 0.69, both marked `corrected`. On
  today's menu the metre of viaduct at 1750 is **75.43 hours**, no price below nought, the books to 5e-15
  (`tests/lp.rs`).
- **Plant's books were never out.** `examples/history.rs` read the recursion's books on the menu the run was
  given, while with plant on each decade is solved on its year's menu, whose rows carry plant's hours and
  product. Read on the menu solved, the books balance to **1.0e-13** in every decade, as with plant off; read
  on the other, they missed by 1.0, and the worst rows were single-output mines, not the joint smelting rows
  they were blamed on. `history::Solve` now carries its books and balance, read when the year is solved.

## The check's tolerances

| figure | what it measures | tolerance |
|---|---|---|
| primal | a good's shortfall against its throughput (at least a millionth of the largest good's); a site's use over its capacity; an activity below nought against the largest | 1e-7 |
| sign | the most negative price or rent against the largest | 1e-9 |
| dual | the largest profit of any activity, against what it costs or earns (at least 1e-12 hours) | 1e-9 |
| gap | the hours against the demand's value less the rents | 1e-7 |

The floors were set by measuring: without them, crumbs failed (a good of throughput 1e-28 short by 1e-28; a
free column earning 6e-32 at a price of rounding; a good of throughput 1.3e-13 short by 6e-16). With them, a
good wholly short still fails whenever its flow is above about 1e-13 of the programme's largest.

## What was measured

All with matter's work profile, Earth's menu, every switch off unless named.

- **The battery** (a scratch example, not kept: 35 programmes, history's capability in 1750, 1800, 1850 and
  1900, eleven goods each and the year's whole basket before 1900): FILL
- **The decades' programmes** (`examples/history.rs lp`, the year's basket, the year's capacities, the sparse
  simplex): FILL
- **Wrought iron at history's 1950**, which reported Unbounded (a programme whose every cost is at least nought
  cannot be unbounded): now the dense simplex's answer fails the check and the sparse simplex's passes, 0.03049
  hours a kilogram against the recursion's 0.03055.
- **Plant on** (`examples/history.rs run --set p.era.plant=1`): the books 1.0 / 1.0 on main, 1.0e-13 / 1.0e-13
  now; the balance's largest shortfall 4.7e-4 on main (read on the wrong menu) and 2.2e-3 now.
- **Time**: FILL

## What was tried and taken back

A cure of the dense tableau itself: Harris's two-pass ratio test, the entering column's rounding put to nought,
a leaving value below nought put back at nought, the tableau formed afresh every 400 pivots and whenever a value
fell below nought, a weak basis repaired. It cured both held cases on the menu of their day, but on the battery
the dense simplex alone then passed the check in 4 programmes of 35, against 25 for the code as it was: putting
values back at nought hid true shortfalls, and the answers fell short by a good's whole throughput. Scaling the
right-hand sides with the rows (the wind swept stood at 4.9e13 in the scaled units, against demands of 1e3 to
1e9) narrowed the sides to about 91 but made the dense simplex fail where it had passed. Both were taken back:
the dense code is as it was but for its two honest ends (phase one's and the last), and the second simplex is
the cure for what it cannot do.

## What is left

- **The decades' programmes from 1800 on** stop without an answer, as they did before (the sparse simplex
  reports them not optimal, honestly). The cause is found: its product-form reinversion takes pivots as small
  as 4e-12 of their column's largest, and the next drops a column, leaving a basis infeasible by 1.4e7. The
  bases the simplex walks into are near-singular; a reinversion in three passes of falling thresholds, and a
  pivot tolerance relative to the column, did not help. A stable sparse LU (Markowitz's order with a threshold)
  is the next step, a piece of its own.
- **The horse fed through the crop rows** and **plant's stalls** went round the solver. The crop-row loop
  stalled the dense simplex at 40,000 pivots (1900, plant on, the ironworks' plant); with the second simplex
  it may now solve, but it was not tried here: the horse on its own land stays as draught's builder left it.
