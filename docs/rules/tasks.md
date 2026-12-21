# Hands and machines for tasks

Work is split into classes of task, and a machine takes a task where it costs less than a hand; the carters' lorry is one, with its roads and its till.

Code: `tasks.rs`, `lorry.rs`, `carting.rs`, `ladder.rs`. Data: the game reads `data/matter/tasks.toml` and `market_tasks.toml` (written by the Matter compile; `tree::content`); the tests' small content reads `data/tasks.toml`. Tests: `tests/tasks.rs`, `whole_tasks.rs`, `rungs.rs`.

## How it works

1. **Classes** (`tasks::CLASSES`): haul, tend, clerk, judge, presence. Each method (`[[kind]]`), land sector and the carting (`[[sector]]`) has a share of each, summing to one. Presence is closed to machines. Within a class the tasks run from easiest to hardest: at task `z` a hand is worth `worth(z)` machine units, even in the logarithm between the `spread` knots.
2. **A use** (`[[use]]`, `table_from`) is one machine: its class and the part `from..reach` it may hold, where it is used (`on`: works, land sectors, carting), plant goods a machine, run goods a month, minders, life, `scale`, its idea. A use whose goods or idea the content lacks is not laid; `replaces` takes another's places.
3. **Found** at a year's turn (`close_year`) once the tree has found its idea. Under `tree.causes` every use waits on an idea (its own name if none is given), and `found_after` and `discover` are not read. A pin may hold or force it.
4. **Cost and target** (`end_month`), each town, each month: a unit costs `((hurdle + 1/life)/12 × plant + run + minders × wage) / (quality × dial / scale)` at the town's prices. The use's share is where `wage / cost` falls on the schedule (`share_at`), kept within `from..reach`. A class's uses stack cheapest first (`work_out_parts`); the town's target is the top.
5. **Meant.** Each works (`f_auto`), town sector (`land_auto`) and town carting (`cart_auto`) moves toward the target by `1/(12 × adopt_years)` of the gap a month, times the fill of its last order, and falls no faster than its machines wear (`toward`). It orders a quarter of the plant it lacks each month (`PORT_SHARE`; `orders`, `land_orders`, `cart_orders`); a works short of cash is backed (`firms::back_firm`).

### A machine works once it stands
What the plant in place can do is held (`held_by_plant` into `f_held`, `land_held`, `cart_held`), never above what is meant. A new works means its town's target and holds nothing until its plant comes (`opened`). Hands a unit become the port's times `Σ share × (1 − held)` plus minders, and the run goods join the inputs (`adjust`, `works_month`). Sites and entry price a works at its town's target (`at_target`).

### A machine short of its run good
It idles in the measure its run good is short, and nothing else does: hands do its part at the labour it took before, hired on last month's fill (`Running::output`; on the land `Mix::done`; the carting `cart_run_fill`).

### On the land
A land unit pays its share for work to hands and machine units at `cL = hands × w + cost` (`Mix`, `land_month`); bids, `mines::review` and the far cost read `land_cost` and `land_work_parts`. The sector buys run goods and plant out of revenue; the return stays in the rent, which the gauges split (`land_return_of`).

### Rungs
Under `tasks.rungs` (the game) a use's quality in a town is `1 + Σ (ceiling_r − ceiling_(r−1)) × know(t, r)` over its ladder (`ladder::ceiling`), at each year's end (`town_quality`, `quality_in`). Off (the tests' content), one quality for the island grows `pace` a year to `cap`.

### Whole tasks
A `[[whole]]` line gives each class a `theta`: where hauling machines hold `H` of the hauling, class k's share becomes `share × (1 − theta × H)` (`whole_share`). The hauling machines are charged for the hands freed at hauling's worth (`whole_freed`), so the target does not move. Only the collieries have one.

### Office machines
Office machines hold up to a quarter of clerking; office computing all of it; models judging. Models are rented (no plant, `Use::rented`): held from the first month, never ordered, dropped at once. Above the town's top the dearest use holds a works' extra only if it reaches that far; else the cheapest that does (`above_top`).

### The lorry
A use on the carting. `cart_hiring`: an hour of carting takes `h` hands and costs `h × wage + m`; `take_carters` hires `labor × bill × h / (h × wage + m)`. At the year's end `cart_kappa` is the island's `h + m / wage`, weighted by bill; next year each land square costs `ROAD_MULT[l] × (1 − SURFACE[l] × (1 − kappa))` (`road_mult`). From `keep_from` a made road or turnpike never falls back for quiet (`keeping`, `kept`, `sim::update_roads`); a track still fades after six quiet years.

### The lorry's bill
Each town's carting keeps a till. `cart_till_close` moves the lorries' part (`cart_split`, `m / (h × wage + m)`) of the month's carting pay into it, and pays out what it holds beyond the plant still lacking and the month's oil. `cart_orders` cuts the order to the till plus the households' put (`invest_frac_hh` of cash they will not spend), oil first; `cart_pay` pays from the till, the rest from the purse.

### What holds the wage
Kept for the wage card (`crates/isostate-viewer/src/wage_card.rs`) and read by nothing in the economy. At each year's end `close_year` keeps, by town: the part of each class's work in its works that the works meant machines to do (`town_aim`, the year's mean weighted by the work); and for each class but presence the machine that would take the next task in the works (`next_task`, into `town_next`), its unit's cost and the wage at which it would. The next task is the town's target, or a use's `from` where that lies higher; a use takes it once a hand there is worth `worth(z)` of its units, and its unit costs `(a + minders × w) / q`, so the wage that does it solves `w = (a + minders × w) / q × worth(z)`. Of the uses found that reach past the target, the one that takes it at the lowest wage; none where no use reaches further, or where minding a unit costs more than the task is worth at any wage. December's prices and wage (the wage the month's costs were worked out at, `wage_at_cost`) are held as they are. Where the target lies inside a use's part, the next task goes at the wage itself: machines hold the wage from above. `next_over` is each class's mark over the town's December wage, the towns weighted by their work in the class. `town_unsplit` is the hands of the works whose method the file names no class for: work the five classes leave out.

None of these is kept in a save (`state_file`, a struct's fields after `else`): a game saved before opens as it was. A game opened from a save works the last year's marks out again from the state it was saved in, which is that year's end (`tasks::marks`, the same sums `close_year` makes; `wage_at_cost` is not kept either, so they are taken at the wage as the year closed it); the years before have none, and the card says they were not kept.

A mark is not a machine at work. Where a class's target is nought the mark is the wage at which a machine would take its first task, and it may stand far above the wage while machines do none of the class: it holds nothing until the wage climbs to it. Only a mark at the wage holds the wage, and a class whose machines reach no further than their target has no mark at all, though machines do part of it.

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `spread` | haul 0.3–100, tend 1–1000, clerk 1–3000, judge 10–30000 | units a hand is worth, easiest to hardest | by hand |
| `adopt_years` | 8 | years to close the gap | by hand |
| `dial` | 1 | multiplies every quality | by hand |
| `hurdle` | 0.12 | return a machine's plant must earn | params |
| `PORT_SHARE` | 0.25 | share of lacking plant ordered a month | the port |
| rungs | lorry 1.5 to 19, office computing 6 to 70, models 7.2 to 30 | quality by generation | each rung's `source`; docs/designs/ladders.md |
| collieries' `theta` | tend 0.81, judge 0.51 | tasks freed with hauling | HC Deb 5 Mar 1951 c14W; 30 Jul 1952; 25 Oct 1973 |
| carting shares | .70 .20 0 .10 0 | its classes | by hand |
| `SURFACE` | 0, 0.25, 1, 1 | lorry's saving by road level | by hand |
| `keep_from` | 1901 | roads kept from | a date |
| `invest_frac_hh` | 0.08 | households' put a month: the hands as owner-drivers of their lorries; since 18 December 2026 its only use (the works' pool is the owners', owners.md) | params |

## What must stay true

- Until a use is found nothing acts (`active`), and the month is as without the rule.
- `table_from` refuses shares not summing to one, knots not rising from task 0 to 1, a `theta` not 0 for haul or a closed class; `ladder::resolve` a falling ceiling; `check` refuses `tasks.rungs` without `tree.causes`. `file` and `rungs` are fixed at the start.
- Maths through `m::` only; knot logs kept by value (`KNOT_LOG`).
- The tills are households' money, in `econ::money_total` and the books. Before the till, lorries' plant (34 months' wages) was paid from the purse with no bound: small towns' cash went below nothing and hunger followed the month after. A lumpy purchase never comes out of the purse unbounded.
- When run goods were an input of a works' whole output, a town short of power stopped its stations too (they hold drives), and power fell a hundredfold a year. Only the machine idles.
- A use with a part of no width is never the one above the top: given the colliery's haul above a falling top, idle pit haulage was ordered at twenty times the cutter's cost. A use not found sets no plant life (`land_life`).
- Freed hands are charged at hauling's worth: at their own class's worth the face machines came a hundred times dearer.
- A land unit spends a fixed share of revenue on work: cheaper hauling buys more work, never fewer hands.

## What is wrong with it

- Each `scale` was fitted once to one island's prices, and the spreads are by hand. Replaced by **Who knows how** and **W3 and W4**.
- A works keeps one book: all its machines wear at its longest-lived use's life (`life_of`), and are sized to capacity, not output.
- The carting bill is one sum for a load's whole way, rail squares too, and one kappa serves the island. The fleet is sized to last month's work.
- The books count the lorries' return as pay (**Incomes from work and property**). Models' rent goes to stations and electrical works (**No price without a maker**).
- Roads kept from 1901 is a date (**No dates left in the rules**).
