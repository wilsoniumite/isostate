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
  activity clipped; 4.9e16 hours on the menu as it was when the reading was first tried) and the ironstone's
  siderite gave **73.9 hours with 36 prices below nought**. Phase one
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

- **A battery of programmes** (a scratch example, not kept: Earth's menu at history's know-how in 1750, 1800,
  1850 and 1900, a kilogram of wrought iron, cast iron, steel, brass, brickwork and hardwood, a metre of 30 m
  viaduct and a MJ of electricity, 32 programmes). Main's solver said Optimal of 29, and **4 of them were false**:
  the 1800 viaduct at nought hours, and in 1900 steel 61 per cent short of a good, the viaduct 0.12 per cent short
  with six prices below nought, electricity wholly short. Now 26 are Optimal, each passing the check (the 1800
  viaduct at 75.28 hours, by the second simplex), 3 are NotOptimal (the three of 1900: neither simplex finds
  them), and 3 Infeasible (electricity before any way to make it is known). The dense simplex alone passes the
  same 25 it passed before. Main's solver also said Optimal at nought hours of the year's whole basket in 1800
  and 1850. The seconds: 19.6 with main's solver, 19.3 now.
- **The decades' programmes** (`examples/history.rs lp`, the year's basket, the year's capacities, the sparse
  simplex): 1750 is Optimal on main and now, 2.7017e7 hours against the run's 2.7302e7 (0.9896), the books to
  9e-14, no price below nought. From 1800 to 2050 the sparse simplex loses its way on main and now alike: main
  called them IterationLimit, they are now NotOptimal (one, 1950, still stops at its limit). Not one was called
  optimal falsely before; none is solved now. See "What is left".
- **Wrought iron at history's 1950**, which reported Unbounded (a programme whose every cost is at least nought
  cannot be unbounded): now the dense simplex's answer fails the check and the sparse simplex's passes, 0.03049
  hours a kilogram against the recursion's 0.03055.
- **Plant on** (`examples/history.rs run --set p.era.plant=1`): the books 1.0 / 1.0 on main, 1.0e-13 / 1.0e-13
  now; the balance's largest shortfall 1.0 on main (read on the wrong menu) and 2.2e-3 now. A kilogram of
  wrought iron at 1850 with plant on (the test bills), which stopped at 40,000 pivots, is Optimal at 0.06391
  hours (the recursion's 0.06400); the ironworks' plant at 1900, 2.03e-3, the books to 2e-15.
- **Time**: the history run (`examples/history.rs run`, every switch off), three runs each, processor time:
  15.2, 15.6 and 15.1 seconds on main, 16.7, 16.6 and 15.5 now (1.06 times; the books are read in each decade
  now, and the menu has eight goods more from the two readings). The run never calls the programme.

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

- **The decades' programmes from 1800 on** stopped without an answer. Solved on 15 December: see "The LU" below.
- **The horse fed through the crop rows** and **plant's stalls** went round the solver. The crop-row loop
  stalled the dense simplex at 40,000 pivots (1900, plant on, the ironworks' plant); with the second simplex
  it may now solve, but it was not tried here: the horse on its own land stays as draught's builder left it.

## The LU, and the decades solved (15 December 2026)

Every decade's programme from 1750 to 2050 is now Optimal by the check on the generic endowment, and from 1750
to 1950 on played area 22, whose baskets of 2000 and 2050 have no answer (below). The sparse simplex's basis is
factorised afresh as L U by Gaussian elimination, each pivot chosen by Markowitz's rule (the entry whose row and
column have the fewest others, so the least fill) among the entries at least a tenth of the largest left in their
column, so that no multiplier exceeds ten; the solve of B x = b is refined while its residual shrinks. The
product-form updates stay on top of the factors, formed afresh every 120 pivots.

The LU alone did not solve the decades: its residuals were 1e-14 to 1e-12 of the largest side and nothing was
dropped, yet 1800 and 1850 still ended a good short. Five further faults, each found by tracing a decade:

- **The true sides were cleared with the wrong ruler.** The simplex runs with the goods that have no demand
  allowed a small deficit (to break ties), and clears it at the end with the dual simplex. Its trigger was
  1e-13 of the largest basic variable, which in 1800 is 3e16 in the scaled units (an activity whose column scale
  is 2e-8), so a deficit of 2,300 passed as rounding. Now each basic variable is held to a hundredth of what the
  check allows it in the problem's own units: a good's surplus to its shortfall against its throughput, a site's
  slack to its capacity, an activity to the largest and to what putting it at nought moves in each good's books.
  (The deficit allowed is a part in a thousand million of the whole demand, and the whole demand is a sum in
  mixed units: 1.2e15 in 2000, so a million units of each good. Smaller deficits stalled the simplex: 855,150
  pivots in 2050. So the deficit stays, and the clearing is what changed.)
- **Pivots that were rounding.** Phase one in 2000 pivoted on 1.1e-11 of a column whose largest was 4.6e6; the
  next factorisation found the basis singular. A pivot below 1e-11 of the entering column's largest is now
  refused and the column set aside until the next factorisation; the dual simplex takes Harris's two passes,
  as the primal does, with the same floor.
- **A basis called lost by a shortfall of two units.** A basis was lost when a good was short by a part in ten
  thousand of its demand or of one unit, whichever was larger; in 2000 a good that flows by the thousand million
  was 1.8 units short, the check passing, and the answer was thrown away. A basis is now lost when its answer
  fails the check.
- **Columns set aside and never looked at again.** The 1850 viaduct ended "optimal" with an activity in profit
  that had been set aside; set-aside columns are now priced once more on a fresh factorisation first.
- **Two surpluses taking turns.** On area 22 in 1950 two goods' surpluses entered and left in turn for 790,000
  pivots, each pricing the other's good a hair below nought. A surplus or slack now enters only when its price
  or rent is below nought by more than 1e-12 of the largest (the check's sign tolerance is 1e-9).

| decade | generic, main | generic, now | LP / run | area 22, main | area 22, now | LP / run |
|---|---|---|---|---|---|---|
| 1750 | Optimal | Optimal | 0.9896 | not optimal | Optimal | 0.9896 |
| 1800 | not optimal | Optimal | 0.9892 | not optimal | Optimal | 0.9893 |
| 1850 | not optimal | Optimal | 0.9852 | not optimal | Optimal | 0.9681 |
| 1900 | not optimal | Optimal | 0.9836 | stopped | Optimal | 0.9559 |
| 1950 | stopped | Optimal | 0.9848 | stopped | Optimal | 0.9800 |
| 2000 | not optimal | Optimal | 0.9864 | not optimal | Infeasible | |
| 2050 | not optimal | Optimal | 0.9692 | not optimal | Infeasible | |

LP / run is the programme's least hours against the run's (the recursion with rents): below one everywhere, as
it should be. The check's four figures are within 7.6e-10, 7.9e-22, 1.5e-12 and 1.7e-9. Commands:
`cargo run --profile work -p isostate-matter --example lp_battery -- decades --run [--land land-22.bin]`.

**Area 22's 2000 and 2050 have no answer.** Their baskets ask 1.2e15 and 1.5e17 units of reckoning, whose
machines want gold, silver, copper, antimony and tungsten; the run mines the area's epithermal gold and silver at
273 times its capacity in 2000 and oxidised copper at 1.1e9 times in 2050, and takes 3.7e10 and 2.3e16 hours
(the generic endowment's: 4.7e8 and 6.4e8). On the true sides the dual simplex finds a good below nought that no
activity can raise, which is the mark of a programme with no answer, and the solver now says Infeasible. A closed
region of 25,000 km2 cannot hold the basket's reckoning; that is the basket's or the region's question, not the
solver's (`--why` prints the year's largest demands, the sites the run left full and the dearest rows).

**The battery** (`lp_battery battery`): lp::solve Optimal 29 of 32, against 26 before; the other three are
electricity before any way of making it is known, Infeasible. The three 1900 programmes neither simplex solved
now solve by the sparse one: steel of 0.25 per cent carbon 0.02764 hours a kilogram, a metre of 30 m viaduct
31.43 hours, a megajoule of electricity 0.003335 hours. The dense simplex alone still fails those three. No
answer called optimal fails the check. `tests/lp.rs` holds the decades, the three, and dense bases.

**Time.** History's `lp` (all seven decades and the run beside them) took 5 minutes 14 seconds on main and
16 seconds now, the sparse simplex's 1900 and 1950 no longer running to their limits. The history run itself
never calls the programme: 9.2 to 9.8 seconds of processor time on main, 8.7 to 10.5 now (three runs each).
