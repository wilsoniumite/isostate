# Pay by class of task, reckoned and not played

What each class of task would be paid if each cleared a market of its own,
reckoned from the hands the island plays. The island pays one wage a town;
this rule (`pay.rs`) only watches, and nobody's choices answer to its figures.

## How it works

1. **The hands by class.** `hands_of` reads a year's record of the tasks
   (`TasksYear`, [tasks.md](tasks.md)): the works' hands, the land's
   (`land_hands`) and the carters' at the carters' own shares of the classes
   (`C.tasks.carting`). Presence and every minder (`minders`,
   `land_minders`) count as tending. `hands_from` adds the university's staff
   (`university::hands_by_class`) and stops at the first year the record
   lacks. The canals' navvies are left out.
2. **Four classes and two kinds.** Hauling, tending, clerking, judging; and
   beside them the plain (hauling and tending) and the schooled (clerking and
   judging), reckoned as two markets of their own (`KIND_OF`), not added up
   from the four.
3. `play`, for each year from `first_year`, the first the record of the tasks shows machines holding any of the work, in the works or on the land:
   - **The demand at equal pay** is each group's share of all hands, the
     mean of the last `SETTLE_YEARS` years.
   - **Hands follow the work.** In the first year each group's hands are
     where its work is. Each year after, they move one part in
     `follow_years` of the way to the demand.
   - **Pay clears.** Demand at pay `p` is the share times `p` to the minus
     `bend`, so a group's pay is `(demand / hands) ^ (1 / bend)`
     (`m::powf`), scaled so the hands' mean pay is 1: every figure is a
     class's pay over the one wage.
   - A year with no hands gives NaN and moves nobody.
4. **Real pay** is a class's pay over the mean times the linked real wage
   (`real_wage_linked`, [gauges.md](gauges.md#the-linked-measure)), or the
   chained one in a run that does not keep it.
5. `close_year` (from `sim::end_year`, after the tasks close the year) plays
   the whole reckoning again from that year at the rules' dials and writes every
   year since into its twelve months. It keeps no state, so a dial turned in
   a running game reads the whole century at the new dial.

**Series** (one figure a year in all twelve months; nothing before the first year):
`pay_hands_CLASS`, `pay_CLASS` (over the mean), `pay_real_CLASS` and
`pay_schooled_over_plain`. `year_series` hands a year to `LiveYear`.

**On screen.** The Markets panel's Work half draws three charts from the first year with figures
(`work_charts.rs`): each class's pay over the mean, each class's real pay,
and the schooled over the plain. The viewer runs `pay::reckon` itself on
the hands it holds with its own `Dials`, so moving a chip redraws the charts
with nothing replayed.

## Where it comes from

A by-hand analysis of a sweep ("who loses when the machines come?") asked
what a rule of pay by class would show before it was built. The bend of 0.3
is what the island's own machines showed: turning every machine's quality
up and down (`tasks.dial` at 0.8 and 1.25) moved each class's share of the
hands by about 0.3 times the change in the log of its price against the
machines, where a machine stood at the margin. The years for hands to follow
bound what the island cannot measure, since it never moves a hand from one
class to another.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `pay.watch` | on | the switch; fixed when the island is made | |
| `pay.bend` | 0.3 | how far demand for a class bends to its pay | measured on the island's machines (above) |
| `pay.follow_years` | 10 | years hands take to follow the work | picked by hand, within 10 to 30 |
| `SETTLE_YEARS` | 5 | years the demand is the mean of | one turn of the works' building cycle and of timber's |
| `LEAST_BEND` | 0.05 | a smaller bend is held here | so no pay runs out of what a float holds |
| `FEWEST_YEARS` | 1 | fewer years to follow are held here | as above |
| carters' shares | 0.70, 0.20, 0, 0.10 | hauling, tending, clerking, judging of a carter's work | `data/matter/tasks.toml`, a guess never measured |

`pay.watch` is fixed at the start (`AtStart::These(&["watch"])`); the dials
may be turned. The default is off; `game()` turns it on.

## What must stay true

- **It changes nothing.** Its series are counted among the books' own
  (`accounts::own_series`, prefix `pay_`): a save's fingerprint leaves them
  out and the golden test hashes them with the books.
- **The hands' mean pay is always 1.** Budgets, births and house rent read
  the one wage; a played rule must keep that scaling.
- **Settle the demand over five years.** The works' hiring of a class
  lurches every other year with their building; on one year's work a
  clerk's pay at a bend of 0.3 swung from nearly twice the mean to half of
  it and back. `the_work_is_settled_over_five_years` holds the swing under
  0.3 a year.
- The tests in `pay.rs`: hands where the work is are paid alike; a class
  whose work shrinks is paid less and the gap closes as its hands follow; a
  looser bend moves pay less; a year with no hands gives no figure and dials
  past their ends are held.
- `work_charts.rs` tests that the viewer's reckoning is the core's.

## What is wrong with it

- **It is pay, not living.** A town has one purse, so nobody lives worse for
  being a clerk.
- **Hands do not choose.** They follow at a fixed pace, with no schooling,
  age or pay to choose by, so `follow_years` is a bare number.
- **The bend is the machines' margin alone.** Inside a works the classes go
  in fixed shares, so the mix of goods and methods adds nothing.
- **Tending gains on a machine that is not there.** No machine tends in a
  works, so tending's share of hands grows and its pay with it.
- **Before machines hold any work nothing is reckoned**, and that year is
  equal pay by construction.
- One year's figure moves a few per cent; read several.

Incomes from work and property ([incomes](../designs/incomes.md), in
docs/ROADMAP.md's Economy line) replace it with pay that is played: each
class paid what clears it, and a purse for each kind.
