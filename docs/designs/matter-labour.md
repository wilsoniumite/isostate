# Hours by class of work in matter, and machines that take them

Every hour of work, in matter and in the game, is of one of five classes. Matter reads each process's hours by class from what the process does. The game takes those shares into its content, and its tasks rule lets machines take tasks of a class where a machine costs less than the hands it replaces. Matter carries a copy of that rule, so that what matter says about labour by era is what the core will do with matter's numbers.

What this page covers, and where to look:

| Question | Section |
|---|---|
| What the five classes are | [The five classes](#the-five-classes) |
| How matter counts a process's hours by class; clerks and overseers | [Each row's hours by class](#each-rows-hours-by-class) |
| What the game does with them: hours by class (`tasks.rs`), pay by class (`pay.rs`) | [In the game](#in-the-game-hours-by-class-and-pay-by-class) |
| The rule, copied into matter | [The tasks rule, copied](#the-tasks-rule-copied) |
| Machines taking tasks by era in matter | [What the pass does](#what-the-pass-does) |

## The five classes

| Class | What it is (the game's `data/tasks.toml`) |
|---|---|
| haul | lifting, carrying, turning a shaft, hewing, ploughing |
| tend | feeding and minding a process, fitting, driving, milking, reaping |
| clerk | records, reckoning, routine dealing |
| judge | design, selling, managing, knowing when to sow |
| presence | work only a person may do, by its nature or by law. No machine may take it |

Within a class the tasks run from the easiest for a machine to the hardest. At task `z` a hand is worth `worth(z)` machine units, spread evenly in the logarithm between two knots: hauling 0.3 to 100, tending 1 to 1,000, clerking 1 to 3,000, judging 10 to 30,000. The knots are the game's calibration, chosen by hand, and not a source.

**The boundary.** Tasks that physics sets by energy (lifting, pumping, crushing, grinding, rolling) are bought as work, from muscle or engines, by price. Only a person's time goes through the tasks rule, so nothing is counted twice. This was decided on 11 December 2026 in planning matter's route, by Claude and not by Stella, and she may overrule it. `labour::through_rule` is the one place that says which rows the rule reads.

## Each row's hours by class

`tasks::split_with` (`crates/isostate-matter/src/tasks.rs`) gives each row of matter its hours by class for one unit of its activity, as the work was done by hand about 1750, or in a process's first years where it came later. Haul comes from `hauling::haul_hours`, from sourced hand rates (`data/handwork.toml`). Tend, clerk and judge come from `tending::per_activity` (`src/tending.rs`). Presence and any class a kind does not read come from the kind's fallback shares in `data/kinds.toml`. Every rate is in `data/kinds.toml`'s `[hand]` table or on the kind's own lines, each with its source or the reason it is estimated.

A `schedule` row's labour becomes the sum of its classes (the hand pass, `tasks::hand_pass`, under `p.era.hand`). A `keyed` row (crops, cloth, sawing, carriage and the rest) keeps its written total, split by class.

### Clerks and overseers

works.md asks what a shared roof costs, and sends the reader here first: clerking and judging are counted from the goods a place handles, so a works that takes in more kinds of goods, or more lots, carries more of them.

- **Clerk** is the hours to weigh, enter and pay for each lot in and out: `clerk_h_lot` times the lots. A lot depends on the good (`tending::lot_kg`): a waggon for ore, crushed ore and minerals, a cartload for anything else. Energy, free air and water, products with no atoms, and fluids drawn by pipe come in no lots and carry no clerking. All of clerk rests on one estimated rate, the hours a lot.
- **Judge** is the assay of every lot of a good whose grade varies (ore and crushed ore, `tending::varies`), plus a fee for drawing and superintending a work that is built to measure (`fee_share` of its value at the decade before's prices).
- **Tend** is the stoker's hours a tonne of fuel fired, or a crew minding a charge for its time in the vessel, or a row's own written hours where it has sites. Each hour is counted once: a fire is tended in the row that burns the fuel, never in the row that takes its heat.

So the overheads of a place follow what it handles, from a cause. Matter counts the lots of each row, so steps put under one roof would each count the lots they pass on. Whether goods handed across a yard are weighed and paid for like goods bought at the gate is for W5 in works.md to decide.

### Into the game

The compile reads matter at 1750 with the hand pass on (`compile.rs`, `tasks::split_with`) and writes each compiled method's shares of the five classes into `data/matter/tasks.toml`. The other methods of the 300-goods game (245 kinds) have their shares in `data/matter/market_tasks.toml`, written by `tools/market_tasks.py` from `markets.csv` and matter's direct hours. The core lays both files over the game's content (`tree.rs`). The comment above each kind says how much of its hours rest on estimates or fallbacks. For many it is over two thirds.

## In the game: hours by class and pay by class

**Hours by class** (`crates/isostate-core/src/tasks.rs`, [rules/tasks.md](../rules/tasks.md)). Each method's labour is split by the shares above. A machine for a task (`[[use]]` in `data/tasks.toml`) is found across the region in a year's turn. Each month each town works out a unit's cost and its target share of each class. Each works moves toward that target over some years (`adopt_years`), orders the machines' plant, and holds only what it has received. The land and the carters have the same rule of their own (`tasks.land`, `cart_hiring`). What the works' hands do by class is recorded each year (`TasksYear`).

**Pay by class** (`crates/isostate-core/src/pay.rs`, [rules/pay.md](../rules/pay.md)). Each town still has one wage. `pay.rs` works out what each class would be paid if its hands followed the work at a stated speed. It reads the year's record of the tasks and writes a series, and nothing in the run reads that series back: a run with it on is the same run as one with it off. incomes.md makes the groups and their pay real, and this is the piece it starts from.

Matter counts every hour alike: its numeraire is the hour, and it has no pay by class.

## The tasks rule, copied

`crates/isostate-matter/src/tasks_rule.rs` is the core's rule as pure functions, numbers in and numbers out, with no type of the core's. It is copied, not imported, because matter does not depend on the core. Each function keeps the core's order of arithmetic.

| Part | The core (`tasks.rs`) | Matter (`tasks_rule.rs`) |
|---|---|---|
| the five classes; presence closed | `CLASSES` | `CLASSES` |
| units a hand is worth at task z | `worth` | `worth` |
| units that hold tasks a to b | `units` | `units` |
| the share at which a hand is worth a given number of units | `share_at` | `share_at` |
| quality times the dial over the scale | `qeff` | `qeff` |
| a unit's cost a month, a use's share, the class's target | inside `end_month` | `unit_cost`, `share`, `target` |
| the uses cheapest first, each holding from the top so far | `work_out_parts` | `parts`, `all_parts` |
| machines of each use for a worker-month by hand | `hold` | `hold` |
| the hands left: tasks not held, plus the minders | `adjust` | `hands_left` |
| what the file may not say | `table_from` | `parse` |

A unit's cost is `((r + 1/life) / 12 x plant + run + minders x w) / qeff`, with `w` a worker-month of 208 hours. Matter takes `r` from `p.era.r`, 0.06 (the core's `rail_hurdle`). The core's works use `hurdle`, 0.12. Matter's numbers are in `data/task_rule.toml`: the classes, the knots, and for each of the game's 15 uses its class, `from`, `reach`, `pace`, `cap` and its ladder of rungs. `tests/tasks_rule.rs` fails if any differs from the game's `data/tasks.toml` and `data/abroad_history.toml`. A machine's plant, run, minders, life and scale are not copied: matter's machines bring their own ([matter-machines.md](matter-machines.md)).

**Static.** The core's rule has a history: a works moves toward its town's target over years, orders plant a quarter at a time, and falls back no faster than its plant wears. None of that is copied. In matter a process holds its target at once, because matter's run is a decade at a time with prices settled in each. So matter leads the core by about the adoption lag. `above_top` is left out, since nothing in matter lies above its target.

**One trap.** Uses are taken cheapest first, each from the top of the one before or its own `from`, whichever is higher. A cheap use whose `from` is above 0 leaves the tasks below it to hands even where a dearer use could take them. No use of the game's starts above 0 today.

## How a machine's productivity becomes the rule's scale

A machine when found takes the easiest tasks of its class, where a hand is worth the lower knot, `lo`. What history says one machine did, the work of `hands` hands, makes it `hands x lo` units, and the rule's scale is the reciprocal: `scale = 1 / (hands x lo)` (`labour::scale_of`). The dial is 1, as in the game. Nothing is fitted to a share. The full reasoning is in [matter-machines.md](matter-machines.md).

## The hoist

The hoist's 222 hands in `data/machines.toml` are a hand crane's gang of four lifting against a steam crane. Lifting is work, priced by energy, so read whole they would count the lift twice. `labour::hands_of` reads the hoist as the handling around a lift instead (`hoist_handling_hands`):

    hands = lifts an hour x mean load x (filling a tonne + wheeling it one stage of the works' lead)
          = 10 x 2.5 t x (0.43 h + 0.0244 km x 12.8 h a tonne-km) = 18.56 hands

The hand rates are matter's own (`data/handwork.toml`: `fill_h_t`, Rankine 1862; `lead_m` and `wheel_h_tkm`, Gillespie 1853 and Rankine 1862). Ten lifts an hour (a cycle of six minutes) and a mean load of 2.5 tonnes (a quarter of ten tons, the load factor its run takes) are estimated, because no source opened gave either. The slinger is not netted out: the hand rows' filling stands for the slinging. `Opts::hoist_hands` reruns the pass with the 222 as a bound. The electric drive's 51 hands carry the same double count and are left as written, a known fault.

## The places each machine reaches

A machine's place is its `on` in `data/machines.toml`: "works", a land sector (farm, pasture, forestry, quarry, claypit, ironmine, coalmine) or "carting". A row's place is its kind's `neighbour` in `data/kinds.toml` if that is a land sector or carting, and "works" otherwise (`labour::place_of`). `labour::reaches` is the one place that says whether a machine reaches a row.

Each use's `replaces`, `needs` and `switch` are copied in `labour::GAME_USES`. `tests/labour.rs` fails if they differ from the game's `data/tasks.toml`. How matter reads them:

- **Switches.** `computing`, `models`, `office_machines` and `lorry` are on, as under the game's rules. The four tending uses follow `p.era.tending`, off as the game's `tasks.tending` is.
- **`replaces` and `needs` by year.** Matter lays every use, so a replacement takes effect from the year the replacing use is offered, and a use is offered only once every use it needs is offered that year.
- **Two machines for one use:** the one with the lowest unit cost that year.
- **Keyed machines** (tractor, combine, lorry) are priced and never applied.
- **Under `p.era.rungs`** each use's quality comes from its ladder (`tasks_rule::ladder_quality`) in place of `pace` and `cap`, and the pit's haulage and minding are offered. `labour::quality` is the one place that reads either.

## What the pass does

`labour::tasks_pass` is the second pass of the year's menu (`era::menu_at`), after the hand pass and before plant's, under `p.era.tasks` (which turns `p.era.hand` on). For a year:

1. **The machines offered** (`labour::offers`): found by the year, their row allowed, and their machine and run goods priced the decade before. A price that is not a number is no price, never a free machine.
2. **A unit's monthly cost** in hours at the decade before's prices, the plant's part through `plant::charge`, the one convention for plant.
3. **The rule at each place** (`labour::at_place`, `tasks_rule::all_parts`).
4. **Each row the rule reads** (`labour::takes`): its hand hours by class are held in part by machines (`tasks_rule::hold`). Its labour becomes the hours not held, plus the minders and the interest. The machines' run goods and wear (`prod:machine:<key>` at 1/(12 x life) a machine-month) join its inputs. No good or row is added.
5. **Left alone:** keyed rows, and every input of work, draught or steam.
6. **The carry** (`labour::Carry`): next decade's demand gets only the growth in machines, built over ten years. Replacement is already in the wear the rows take.

### The machines' own chain

Matter prices by a recursion that starts every price at infinity and lowers it, so a good is priced only once some row of it has every input priced. If every works row takes the steam crane, a cycle closes with no row to start it: the crane's steam needs cast iron, cast iron a furnace lining, the lining firestone, and the quarry dressing firestone takes the crane.

So the rows of the machines' own chain take their machines' run and wear as hours at the decade before's prices, the same cost, and every other row takes them as goods (`labour::own_chain`). The chain is each good's first row on the menu without machines (the row that first prices it), for the goods the offered machines are made of or run on, and so on down. With `p.era.plant` on, the maker of a chain row's plant product is in the chain too. Taking the cheapest rows instead failed, because a cycle inside the chain (coal pumped by steam raised with coal) can start from a row that is not the cheapest.

## What must stay true

- **No factor for each era.** Every hour that falls, falls because a priced machine took a task. Matter's numeraire is the hour, so a machine whose cost in hours falls is the real wage rising against it. That is the whole mechanism.
- **Machines are costed at the decade before's prices.** The year has no loop through its own prices.
- **A machine's monthly cost is mostly its minders** at a full worker-month each, so the rate of interest barely moves the shares.
- **The pit has a floor.** No use of the game's table tends in a pit, and judging falls only to models, so coal's hours stop falling once the cutter has the hewing. The cause is a missing machine, and no number is to be moved to hide it.
- **The rule is the game's.** Change it in the core's `data/tasks.toml`, and the copy's test will say what to change here.

## What is left

- Pay by class steering who works where, and groups paid by what they do: [incomes.md](incomes.md), piece 1.
- What a works with several steps clerks and judges, and whether that is the real cost of size: [works.md](works.md), W5 and W6.
- Matter reckons at 0.06 and the core at 0.12: one rate of interest, W4 in works.md.
- New tasks with new processes (a machine reaching a process's tasks only once it is learnt) are not agreed. `labour::reaches` is where it would go.
