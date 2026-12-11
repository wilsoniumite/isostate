# Matter's machines: machinery as a template, and the machines that take tasks

Written on 11 December 2026, on the route agreed that day (`docs/designs/matter-route.md`, "The task
margin"). Matter's crate only: nothing in the game reads what is described here, and no price matter
wrote before moves.

The boundary between the two ways machines come (lifting, pumping, crushing and grinding bought as work,
by energy; handling, hewing, tending, clerking and judging taken by these machines through the copied
tasks rule) was decided on 11 December in the course of this work, not by the game's designer, who may
overrule it.

## The kinds of machinery, kept

Machinery is written as a template, `machinery`, one kilogram of finished machinery of a kind,
`prod:machinery:<kind>`. The five kinds' names are fixed here and kept: later pieces add kinds and never
rename one.

| kind | what it is |
|---|---|
| `mill_gearing` | mill gearing: wheels, shafts and their bearings |
| `textile_frame` | a textile frame: a spinning frame, a mule or a loom |
| `machine_tool` | a machine tool: a lathe, a planer or a drill |
| `winding_set` | a winding or pumping set, without its engine: drums, pump work, rods and headgear |
| `general` | machinery in general, the game's machinery good: the mean of the four |

The machines that take tasks are a second template, `machine`, one machine built and erected,
`prod:machine:<key>`.

## How one machine's productivity becomes the copied rule's scale

Written before any run, and not fitted to any share.

The copied tasks rule prices a *unit*: a machine of quality one does the work of one unit, and at task
`z` of a class a hand is worth `worth(z)` units, so that at the class's easiest task (`z = 0`) a hand is
worth the lower knot, `lo`: 0.3 units in hauling, 1 in tending, 1 in clerking, 10 in judging (the knots are
the copied rule's own calibration, which matter-labour copies whole). A machine, when found, takes the
easiest tasks of its class first, so what history says one machine did when found, the work of `hands`
hands of its class, is read at `z = 0`. One machine is then `hands x lo` units, and the copied rule's
`scale`, which multiplies everything one machine takes to give a unit's cost, is its reciprocal:

    units a machine = hands x lo(class)          scale = 1 / (hands x lo(class))

So a unit's monthly cost is the machine's monthly cost, `(r + 1/life)/12 x plant + run + minders x 208`
hours, over `hands x lo`. `hands` counts the hands whose work the machine did, before its own minders,
whom the rule charges on top. Where a source gives tonnes or acres an hour against a hand's, `hands` is
the ratio of the two at the same share of the time worked. Each machine's figure, and its source, is in
`crates/isostate-matter/data/machines.toml` (`hands`) and in the table below. matter-labour applies it;
nothing here does.
