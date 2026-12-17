# Matter's machines: machinery as a template, and the machines that take tasks

Matter writes two templates of its own. `machinery` is a kilogram of finished machinery of a kind, which plant bills and machines are built from. `machine` is one machine built and erected, the thing that takes tasks of a class of work ([matter-labour.md](matter-labour.md)). Both live in matter's crate. The game reads machinery through the compile, as its machinery good. It does not read the task machines: its own uses in `data/tasks.toml` were sized by hand.

The boundary between two ways machines come was decided on 11 December 2026 by Claude, in planning matter's route, and Stella may overrule it. Lifting, pumping, crushing and grinding are bought as work, priced by energy. Handling, hewing, tending, clerking and judging are taken by these machines through the copied tasks rule.

## Where things are

- `crates/isostate-matter/data/machines.toml`: the five kinds of machinery, the parts matter does not write yet, and 17 machines. Every number has its source (the list of sources, with addresses, is at the file's head) or is marked estimated with the reason (`est`). It was written before any run printed a price.
- `src/machines.rs`: `write_machinery` and `write_task_machines`, called last in `machines::write`, and `table()`, the one reader that gives the labour pass the table.
- `tests/machines.rs`: every use of the game's `data/tasks.toml` has a machine with a finite price from its year found; every kind of machinery is priced at each of the six steps; with the two templates' rows disallowed, every other price is the same to the bit.

## The kinds of machinery

The five names are fixed. Later pieces add kinds and never rename one, because plant bills and the compile name them (`prod:machinery:<kind>`).

| Kind | What it is |
|---|---|
| `mill_gearing` | wheels, shafts and their bearings |
| `textile_frame` | a spinning frame, a mule or a loom |
| `machine_tool` | a lathe, a planer or a drill |
| `winding_set` | a winding or pumping set without its engine: drums, pump work, rods and headgear |
| `general` | machinery in general, the game's machinery good: the mean of the four |

A kilogram of a kind is a bill of castings (cupola iron, at 1.10 kg a kilogram for melting loss), forgings (wrought iron or mild steel, at 1.15 kg for scale and crop ends), the kilograms cut away by machining, bearings of bronze or brass, leather belts, and the hours of moulding, dressing, smithing, fitting and erecting. A timber frame of equal stiffness can stand for part of the castings in rows of its own, and the price chooses between them, never a date. A kind carries no engine: an engine's body is in matter's work rows already.

## The machines

`prod:machine:<key>` is one machine: its materials with their build hours, its machinery by kind, its electric motors where it runs on electricity (by matter's rule for motors in `write_engines`), and its erecting hours. A machine that runs on work carries no engine. Its run, minders, life, class, places, use, year found and what it did are in the table, not in the row.

The machines stand for the game's uses: the hoist (a steam crane, 1850), the electric drive (an electric travelling crane, 1900), the cutter (Firth's pick machine, 1861, and the electric chain cutter, 1911), the pit's haulage and minding, the tractor, the lorry, the combine, the moving line, the automatic machine, the robot, the line that runs itself, the office machines (the typewriter, 1874, and the Comptometer, 1887), office computing (an IBM 1401) and models (an accelerator, rented by the month). The tractor, the combine and the lorry are priced for the table only, since matter already writes their work as keyed rows (`living.rs`, `carriage.rs`).

Parts matter does not write by this stage (valves, relays, transistors, diodes, chips) are written as their nearest materials and hours, estimated, in `[[part]]`. Once the compile orders matter's layers, each can be the invention itself.

## How one machine's productivity becomes the copied rule's scale

Written before any run, and not fitted to any share.

The copied tasks rule prices a unit. A machine of quality one does the work of one unit, and at task `z` of a class a hand is worth `worth(z)` units. At the class's easiest task a hand is worth the lower knot, `lo`: 0.3 units in hauling, 1 in tending, 1 in clerking, 10 in judging. A machine when found takes the easiest tasks of its class first, so what history says one machine did when found, the work of `hands` hands of its class, is read at `z = 0`:

    units a machine = hands x lo(class)          scale = 1 / (hands x lo(class))

A unit's monthly cost is then the machine's monthly cost, `(r + 1/life)/12 x plant + run + minders x 208` hours, over `hands x lo`. `hands` counts the hands whose work the machine did, before its own minders, whom the rule charges on top. Where a source gives tonnes or acres an hour against a hand's, `hands` is the ratio of the two at the same share of the time worked. `labour::scale_of` applies it. The hoist's `hands` read lifting, which the boundary prices as work. The labour pass reads it as the handling around a lift instead ([matter-labour.md](matter-labour.md), "The hoist").

## What must stay true

- **Most `hands` are estimates.** The open sources give a machine's year, its power and at best its whole mass, rarely what it did against hands, and never its parts by weight. How far matter's unit cost lies from the game's sizing rests mostly on `hands`.
- **A machine's monthly cost hardly falls over two centuries.** Its minders dominate it at 208 hours each, and matter's hours are the same at every date. Only machines on steam fall, as engines improve.
- **Electricity is nearly free in matter after 1900**, so an electric machine's run is a rounding error beside its minders. That is matter's pricing of electricity, and it is worth checking before trusting any electric machine's share.
- **Bills that `data/inventions.toml` writes for the same machines were remembered, not read.** Nothing here is taken from them.
- **Adding a machine** adds no row that any existing row takes, so no other price may move. The test above holds that.

## What is left

- The game's own uses still carry plant, run and minders sized by hand in `data/tasks.toml`. Writing them from these machines is part of [goods.md](goods.md), piece 7 ("Machines go to those who use them").
- Two machines the sources did not let in: haulage below ground by engine and rope before 1900 (no year found at work), and the mechanical stoker (only on locomotives after 1900).
