# The game's tasks rule, copied into matter

Written on 11 December 2026, for the first step of matter's route (`matter-route.md`, "The task
margin"). Built, tested, and read by nothing yet: the piece that measures matter's labour by era will
be the first to call it.

Matter joins the core at the task margin: each of matter's processes will carry its labour by hand,
split into the game's five classes of task, and machines take those tasks as they come by the game's
own tasks rule (`docs/rules/tasks.md`). For what matter then says about labour to be a forecast of what
the core will do with matter's numbers, the rule matter runs must be the game's, number for number and
step for step. So this piece copies it into the crate, and does nothing else. It is copied, not
imported: matter does not depend on the core crate.

Which tasks go through this rule, and which are bought as work from muscle or engines, was decided on
11 December in planning the route, not by the designer, and she may overrule it.

## What was copied

The code is `crates/isostate-matter/src/tasks_rule.rs`: pure functions, numbers in and numbers out, with
no type of the core's. Each keeps the core's order of arithmetic, so that the two agree to the last
digit or nearly. The lines are the core's on main as this page was written.

| part | the core (`crates/isostate-core/src/tasks.rs`) | in matter |
|---|---|---|
| the five classes, in order; presence closed | `CLASSES`, :82 | `CLASSES` |
| machine units a hand is worth at task z | `worth`, :646 | `worth` |
| units that hold tasks a to b, a worker-month of the class | `units`, :660 | `units` |
| the share at which a hand is worth a given number of units | `share_at`, :680 | `share_at` |
| quality, `(1 + pace)^years`, held to its cap | the year's turn, :2465-2470 | `quality` |
| quality times the dial over the scale | `qeff`, :966 | `qeff` |
| a unit's cost a month | `end_month`, :1744 | `unit_cost` |
| a use's share alone, held between `from` and `reach` | `end_month`, :1745 | `share` |
| the uses cheapest first, each holding from the top so far | `work_out_parts`, :981-994 | `parts` |
| the class's target, the highest top | `end_month`, :1754 | `target` |
| the machines of each use for a worker-month by hand | `hold`, :1054-1088 | `hold` |
| the hands left: tasks not held, plus the minders | `adjust`, :1013-1031 | `hands_left` |
| what the file may not say | `table_from`, :444-620 | `parse` |

A unit's cost is `((r + 1/life) / 12 x plant + run + minders x w) / qeff`, with the plant and its running
valued at the caller's prices and `w` a worker-month's wage in the same money (matter's worker-month is
208 hours). Where the core has its `hurdle`, 0.12 (`params.rs` :833), matter passes `r` in and never
writes it down: the route's rate is 0.06, the core's `rail_hurdle` (`params.rs` :869), and it will come
from the era's settings.

The numbers are in `crates/isostate-matter/data/task_rule.toml`: the classes, the closed class, the
knots of each open class (hauling 0.3 to 100 units, tending 1 to 1,000, clerking 1 to 3,000, judging 10
to 30,000), and for each of the game's 13 uses its name, class, `from`, `reach`, and quality's `pace`
and `cap`. They are the game's calibration, copied from the game's `data/tasks.toml`, and not a source:
nothing in them is aimed at history. A test fails if any number differs from the game's file, or if a
use is in one file and not the other. What a machine's plant and running are made of, its minders, its
life and its scale are not copied: the game fitted those to a first share, and matter's machines bring
their own.

## What was left out, and why the rule is static

The core's rule has a month and a history: a works moves toward its town's target over some eight
years, orders its machines' plant a quarter at a time and holds only what has come, falls back no
faster than its plant wears, and finds each machine in a year set by what the island has made. None of
that is here. Here a process holds exactly its target, at once: no adoption, no orders and no fill, no
discovery and no years found, no ceiling on yield, no control that holds quality still. Which uses are
present, and how long each has been known, are for the caller to say, as is where each is used (the
core's `on`, `replaces` and switches). Matter's run is a decade at a time with prices settled in each,
so a target held at once is what its question asks; the moving parts stay the core's.

One part of `hold` is left out for a reason of its own: `above_top` names whose machines hold what a
works holds above its town's target, a works that has not yet fallen back. A process here holds its
target, the top of its last part, so nothing ever lies above it.

The loader refuses what `table_from` refuses of these numbers, and two things more: two uses of one
name, since matter's machines are found by the use's name, and an open class with no knots, which the
core would fail on when first priced.

## What it gives at the game's own sizing

Each use's comment in the game's file says the prices and wage it was sized at, from one island's run,
and the share of its class it takes when found. The example works every use at those prices, with the
plant, running, minders and life read from the game's file:

```
cargo run --profile work -p isostate-matter --example tasks_rule
```

| use | class | sized | unit over wage at 0.12 | at 0.06 | share stated | scale 1, 0.12 | scale 1, 0.06 | file's scale | its scale, 0.12 | its scale, 0.06 |
|---|---|---|---|---|---|---|---|---|---|---|
| hoist | haul | 1900 | 1.043 | 0.822 | 0.20 | 0.200 | 0.241 | 1.14 | 0.177 | 0.218 |
| electric drive | haul | 1894 | 1.040 | 0.819 | 0.20 | 0.201 | 0.242 | 0.77 | 0.246 | 0.287 |
| tractor | haul | | | | | no sizing prices stated | | 0.87 | | |
| cutter | haul | | | | | no sizing prices stated | | 1.00 | | |
| combine | tend | 1940 | 0.250 | 0.206 | 0.20 | 0.201 | 0.229 | 0.96 | 0.207 | 0.235 |
| office machines | clerk | 1901 | 0.450 | 0.334 | 0.10 | 0.100 | 0.137 | 0.58 | 0.168 | 0.205 |
| office computing | clerk | 1960 | 0.135 | 0.115 | 0.25 | 0.250 | 0.270 | 1.10 | 0.238 | 0.258 |
| models | judge | 2022 | 0.0200 | 0.0200 | 0.20 | 0.201 | 0.201 | 0.96 | 0.206 | 0.206 |
| moving line | tend | 1915 | 0.250 | 0.202 | 0.20 | 0.201 | 0.232 | 0.79 | 0.235 | 0.266 |
| automatic machine | tend | 1958 | 0.0631 | 0.0501 | 0.40 | 0.400 | 0.433 | 1.30 | 0.362 | 0.395 |
| robot | tend | 1982 | 0.0224 | 0.0178 | 0.55 | 0.550 | 0.584 | 1.52 | 0.489 | 0.523 |
| lights-out line | tend | 2033 | 0.00174 | 0.00144 | 0.92 | 0.920 | 0.947 | 1.39 | 0.872 | 0.899 |
| lorry | haul | about 1925 | 1.040 | 0.870 | 0.20 | 0.201 | 0.231 | 1.00 | 0.201 | 0.231 |

Every use that states its prices is reproduced: its unit's cost over the wage and its first share come
out as its comment says, to the comment's rounding. The hoist, the test's case, costs 1.043 of a
month's wage (the comment rounds it to 1.04) and takes 0.200 of hauling. The tractor and the cutter
state no prices ("PROVISIONAL: sized below from a first run", with nothing below), and none are made
up for them. The lorry's oil is "about 5" in its comment, and was taken as 5.

At the file's scale the shares at the sizing prices are not the stated ones, and need not be: each
refit moved the scale so that the mean of eight islands, not the one island it was sized on, came to
the stated share. Matter's machines will have no such refit; their scale is their own.

## What moving r from 0.12 to 0.06 does

The return a works must see is most of a machine's cost when found: six to eight tenths, by the
comments. Halving it makes a unit 15 to 26 per cent cheaper (the office machines, eight tenths plant,
the most; office computing, with a short life, the least), and a cheaper unit takes more of the class.
Since tasks lie evenly in the logarithm of what a hand is worth, the share rises by the logarithm of
the cost's fall over the logarithm of the class's span: by 0.04 of hauling for the hoist and the
electric drive (0.20 to 0.24), 0.03 for the lorry, 0.03 of tending for the combine and each tending
machine, 0.04 and 0.02 of clerking for the office machines and office computing. Models are rented,
with no plant, and do not move at all. The hauling uses move most because hauling's span is the
narrowest: a hand is worth 0.3 to 100 units, against 1 to 3,000 in clerking.

*The picture `tasks-rule-first-shares.png` (written by the example into its `--out` folder, not kept in
the repository) draws each use's first share at both rates as bars, as sized and at the file's scale,
with a tick at the share its comment states.*

## What it means for the compile

The rule is the game's and goes over unchanged. When matter writes a world's content, the classes,
knots, reaches and paces it writes are these, which are the game's, and what matter has measured with
them is what the core will do with them. Only the rate differs: matter reckons at 0.06, the core today
at 0.12, so a machine priced by matter and laid in today's core takes some 0.03 to 0.04 less of its
class than matter reckoned. That gap is the core's one rate to settle (step 5), not this copy's.

One thing the rule does that a reader of matter's results should know: the uses of a class are taken
cheapest first, each from the top of the one before or its own `from`, whichever is higher. A cheap use
whose `from` is above nothing leaves the tasks below it to hands, even where a dearer use could take
them. None of the game's uses starts above task 0, so the game never meets it; matter's might.
