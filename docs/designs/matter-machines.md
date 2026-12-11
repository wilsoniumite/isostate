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

## What was built

In `crates/isostate-matter`:

- `data/machines.toml`, the crate's own file: the five kinds of machinery, the parts matter does not write
  yet, and fifteen machines, every number with its source or marked as estimated with the reason. It was
  committed before the first run that printed a price.
- `src/machines.rs`: `write_machinery` and `write_task_machines`, called last in `machines::write`, and
  `table()`, the one reader that gives matter-labour the table. Both templates make only new products, which
  no row before them takes.
- `tests/machines.rs`: every use of the game's `data/tasks.toml` (read at run time) has a machine with a
  finite price at history's capability in every decade from its year found; every kind of machinery has an
  allowed row and a price at each of the six steps, 1750 included; and with the two templates' rows
  disallowed every other price is the same to the bit at each step.
- `examples/machines.rs`: the tables below and the pictures, and a `--dump` of every price to the bit.

**Machinery.** A kilogram of machinery of a kind is a bill of castings (cast iron, which is already the
cupola's iron through `mat:cast_iron`'s route "remelt in a cupola", taken at 1.10 kg a kilogram for melting
loss and scrapped castings), forgings (wrought iron, or steel of 0.25 per cent carbon, at 1.15 kg a kilogram
for scale and crop ends), the kilograms cut away (`prod:machining:*` by the hardness of what is cut),
bearings of bronze or brass, belts of leather, the moulding, dressing and smithing at matter's build hours of
each metal, and the fitting and erecting. A timber frame stands for part of the castings in rows of its own,
a frame of equal stiffness at the same depth (hardwood's density over its Young's modulus against cast
iron's: 0.75 kg of timber for a kilogram of iron). The capability allows those rows from 1750 and the price
chooses between them, never a date. A machinery bill carries no engine: an engine's body is in matter's work
rows already.

**Machines.** `prod:machine:<key>` is one machine built and erected: its materials (with their build hours),
its machinery by kind, its electric motors where it runs on electricity (written by matter's own rule for
motors in `write_engines`: 13.2 kg a kW with cotton insulation, three tenths of it copper wire, six tenths
iron), the parts matter does not write by this stage, and its erecting hours. A machine that runs on work
(`prod:work:steam`, `prod:work:ic`, or `work` from any source) carries no engine. Its run, minders, life,
class, places, use, year found and what it did are in the table, not in the row. The tractor, the combine
and the lorry are priced for the table only: matter already writes their work as keyed rows (the crops in
`living.rs`, the lorry in `carriage.rs`), so matter-labour does not apply them. Models are rented: their
product is a month of one accelerator's service, its electricity and a forty-eighth of the accelerator and
its share of a server.

## The machines

| machine | use | class, where | found (the game's `target`) | what it did when found | hands | life | run a month | minders | sources |
|---|---|---|---|---|---|---|---|---|---|
| hoist: a steam crane of 10 tons | hoist | haul, works | 1850 (1850) | lifts 500 ton-ft a minute; four men at a hand crane raise 9 | 222 | 30 | 8,424 MJ of steam work | 1 | wp-fairbairn-crane, eb1911-cranes |
| electric drive: an electric travelling crane of 10 tons | electric_drive | haul, works | 1900 (1901) | lifts 115 ton-ft a minute | 51 | 25 | 3,182 MJ of electricity | 1 | wp-line-shaft, eb1911-cranes |
| cutter: an electric chain coal cutter | cutter | haul, coalmine | 1911 (1920) | undercuts 120 to 150 sq ft an hour; a man about 7.5 | 18 | 10 | 9,734 MJ of electricity | 2 | eb1911-coal |
| Firth's pick machine, by compressed air | cutter | haul, coalmine | 1861 (a machine before 1901) | holes 60 yds in a 6-hour shift, the work of twelve men | 12 | 10 | 12,355 MJ of steam work | 2 | graces-west-ardsley, eb1911-coal |
| tractor: a Fordson | tractor | haul, farm | 1917 (1915) | with one driver, the ploughing of eight horses and two drivers | 2 | 10 | 5,616 MJ of engine work | 1 | wp-fordson |
| lorry: a Ford Model TT | lorry | haul, carting | 1917 (1910) | 0.91 t at up to 15 miles an hour | 3 | 8 | 4,493 MJ of engine work | 1 | wp-model-tt, eb1911-motor |
| combine: horse-drawn, 7 ft | combine | tend, farm | 1918 (1935) | two men cut and thresh 12.4 acres a day; two with a binder cut 10.9, threshing still to do | 4.2 | 10 | 2,995 MJ of work (horses) | 2 | usda-627 |
| moving line: Ford's | moving_line | tend, works | 1913 (1913) | a Model T in 1.55 man-hours, not 12.5; a car every three minutes | 219 | 15 | 17,971 MJ of electricity | 2 | wp-assembly-line |
| automatic machine: a machine tool controlled by tape | automatic_machine | tend, works | 1955 (1958) | found competitive with operators | 2 | 15 | 7,488 MJ of electricity | 0.5 | wp-nc-history |
| robot: a Unimate | robot | tend, works | 1961 (1982) | took die castings off a line and welded them | 1 | 10 | 3,370 MJ of electricity | 0.1 | wp-unimate |
| lights-out line: a cell of robots | lights_out_line | tend, works | 2001 (2035) | runs unsupervised up to 30 days, about 50 robots built a day | 30 | 8 | 78,840 MJ of electricity | 0.2 | wp-lights-out |
| typewriter: Sholes and Glidden | office_machines | clerk, works | 1874 (a machine before 1901) | 43 to 80 words a minute against the pen's 13 | 3.3 | 15 | none | 1 | wp-sholes, wp-wpm |
| office machines: a Comptometer | office_machines | clerk, works | 1887 (none given) | keyed adding; no speed given | 3 | 15 | none | 1 | wp-comptometer |
| office computing: an IBM 1401 | office_computing | clerk, works | 1959 (1960) | commercial data processing; no count of clerks given | 20 | 8 | 2,157 MJ of electricity | 2 | wp-ibm-1401, brl-1961 |
| models: an accelerator of 700 W, rented | models | judge, works and the land | 2022 (2022) | the source gives the machine, not what it did | 1 | 4 | its own product, a month | 0 | wp-hopper |

The sources, with the page and address of each, are at the head of `data/machines.toml`; each `est` field
there says which of a machine's numbers are estimated and why. Most `hands` figures and nearly every split of
a bill by material are estimates: the open sources found in this sitting give a machine's year, its power and
at best its whole mass, rarely what it did against hands, and never its parts by weight. The machines before
1901 that the sources let in are Firth's coal cutter (1861) and the typewriter (1874), beside the hoist
itself, a steam crane (1850). Two the brief named are left out: haulage below ground by engine and rope,
because no opened source gave the year it was at work, and the mechanical stoker, because the opened source
puts it on locomotives after 1900, where no use of the game works.

**The hoist and the boundary.** The hoist's figure, 222 hands, is the lifting of a hand crane's gang against
a steam crane's, at the same share of the time. Lifting is a task the boundary above prices as work by
energy, so the figure read whole counts the winding twice: matter-labour should take from it only the
handling, slinging and guiding around a lift, for which no opened source gives a figure. It is the one place
where this page's reading of productivity and the boundary pull apart, and it is said here rather than
mended with a number.

## Parts written as estimates

Matter writes chips and valves only in the top layer (`data/inventions.toml`), after these rows, so a machine
cannot take an `inv:` good. Each such part is written as its nearest materials and hours, estimated:

| part | written as, a unit | hours | the invention that would stand for it | why |
|---|---|---|---|---|
| vacuum_tube | 30 g glass, 5 g nickel, 2 g copper wire | 0.25 | inv:vacuum_tube | a glass envelope, a nickel plate and copper leads |
| relay | 80 g wrought iron, 20 g copper wire, 5 g brass | 0.2 | none: no invention writes a relay | an electromagnet with brass contacts |
| transistor | 0.5 g steel, 0.2 g copper wire, 10 mg electronic silicon | 0.02 | inv:transistor | the 1401's were of germanium, written as silicon, which matter writes |
| diode | 0.3 g glass, 0.2 g copper wire, 5 mg electronic silicon | 0.01 | inv:transistor (the nearest) | half a transistor's die in glass |
| chip | 2 g electronic silicon, 5 g copper wire, 10 g aluminium | 0.5 | inv:microprocessor, or inv:gpu for an accelerator | a die of a few square centimetres with its package |

Once the compile orders the layers, each can be the invention itself. The IBM 1401's parts weigh about 6 kg
of its 1,389; the rest of its bill is steel, copper, aluminium and machinery.

## The tables

Printed by `cargo run --profile work -p isostate-matter --example machines` on Earth's menu (the generic
endowment), at the history run's prices: each decade's rents settled, and a year found between decades solved
on its own from the decade before's rents. The monthly cost is `(r + 1/life)/12 x plant + run + minders x 208`
hours. "Per unit" divides it by the units one machine is, `hands x lo`, and by a worker-month of 208 hours.

### Each machine's monthly cost in hours at r = 0.06

| machine | use | found | plant, h | cost at found (plant + run + minders) | 1950 | 2000 | per machine, of a worker-month, at found | units a machine | per unit, at found |
|---|---|---|---|---|---|---|---|---|---|
| hoist | hoist | 1850 | 6943 | 482.2 (54.0 + 220.2 + 208.0) | 274.9 | 268.3 | 2.318 | 66.600 | 0.03481 |
| electric_drive | electric_drive | 1900 | 2293 | 237.7 (19.1 + 10.5 + 208.0) | 226.1 | 225.8 | 1.143 | 15.300 | 0.07468 |
| cutter | cutter | 1911 | 260 | 419.7 (3.5 + 0.2 + 416.0) | 420.0 | 419.7 | 2.018 | 5.400 | 0.37364 |
| coal_cutter | cutter | 1861 | 226 | 731.3 (3.0 + 312.3 + 416.0) | 448.8 | 439.9 | 3.516 | 3.600 | 0.97659 |
| tractor | tractor | 1917 | 172 | 236.8 (2.3 + 26.5 + 208.0) | 236.8 | 237.4 | 1.139 | 0.600 | 1.89761 |
| lorry | lorry | 1917 | 189 | 232.1 (2.9 + 21.2 + 208.0) | 232.1 | 232.6 | 1.116 | 0.900 | 1.23999 |
| combine | combine | 1918 | 676 | 427.2 (9.0 + 2.2 + 416.0) | 427.3 | 427.0 | 2.054 | 4.200 | 0.48898 |
| moving_line | moving_line | 1913 | 6872 | 488.9 (72.5 + 0.4 + 416.0) | 489.4 | 488.2 | 2.350 | 219.000 | 0.01073 |
| automatic_machine | automatic_machine | 1955 | 2999 | 137.3 (31.7 + 1.7 + 104.0) | - | 133.5 | 0.660 | 2.000 | 0.33016 |
| robot | robot | 1961 | 641 | 29.4 (8.5 + 0.1 + 20.8) | - | 29.5 | 0.141 | 1.000 | 0.14145 |
| lights_out_line | lights_out_line | 2001 | 4112 | 107.1 (63.4 + 2.1 + 41.6) | - | - | 0.515 | 30.000 | 0.01717 |
| typewriter | office_machines | 1874 | 91 | 209.0 (1.0 + 0.0 + 208.0) | 209.0 | 209.0 | 1.005 | 3.300 | 0.30444 |
| office_machines | office_machines | 1887 | 151 | 209.6 (1.6 + 0.0 + 208.0) | 209.6 | 209.6 | 1.008 | 3.000 | 0.33589 |
| office_computing | office_computing | 1959 | 3346 | 467.6 (51.6 + 0.0 + 416.0) | - | 467.8 | 2.248 | 20.000 | 0.11241 |
| models | models | 2022 | rented | 3.2 (0.0 + 3.2 + 0.0) | - | - | 0.016 | 10.000 | 0.00155 |

### At r = 0.12

| machine | use | found | plant, h | cost at found (plant + run + minders) | 1950 | 2000 | per machine, of a worker-month, at found | units a machine | per unit, at found |
|---|---|---|---|---|---|---|---|---|---|
| hoist | hoist | 1850 | 6943 | 516.9 (88.7 + 220.2 + 208.0) | 304.6 | 297.7 | 2.485 | 66.600 | 0.03731 |
| electric_drive | electric_drive | 1900 | 2293 | 249.1 (30.6 + 10.5 + 208.0) | 236.8 | 236.5 | 1.198 | 15.300 | 0.07828 |
| cutter | cutter | 1911 | 260 | 421.0 (4.8 + 0.2 + 416.0) | 421.3 | 421.0 | 2.024 | 5.400 | 0.37480 |
| coal_cutter | cutter | 1861 | 226 | 732.4 (4.2 + 312.3 + 416.0) | 449.7 | 440.7 | 3.521 | 3.600 | 0.97810 |
| tractor | tractor | 1917 | 172 | 237.7 (3.2 + 26.5 + 208.0) | 237.7 | 238.2 | 1.143 | 0.600 | 1.90452 |
| lorry | lorry | 1917 | 189 | 233.1 (3.8 + 21.2 + 208.0) | 233.1 | 233.5 | 1.121 | 0.900 | 1.24503 |
| combine | combine | 1918 | 676 | 430.6 (12.4 + 2.2 + 416.0) | 430.6 | 430.3 | 2.070 | 4.200 | 0.49285 |
| moving_line | moving_line | 1913 | 6872 | 523.3 (106.9 + 0.4 + 416.0) | 523.6 | 522.2 | 2.516 | 219.000 | 0.01149 |
| automatic_machine | automatic_machine | 1955 | 2999 | 152.3 (46.7 + 1.7 + 104.0) | - | 147.3 | 0.732 | 2.000 | 0.36621 |
| robot | robot | 1961 | 641 | 32.6 (11.8 + 0.1 + 20.8) | - | 32.7 | 0.157 | 1.000 | 0.15686 |
| lights_out_line | lights_out_line | 2001 | 4112 | 127.7 (84.0 + 2.1 + 41.6) | - | - | 0.614 | 30.000 | 0.02046 |
| typewriter | office_machines | 1874 | 91 | 209.4 (1.4 + 0.0 + 208.0) | 209.4 | 209.4 | 1.007 | 3.300 | 0.30510 |
| office_machines | office_machines | 1887 | 151 | 210.4 (2.4 + 0.0 + 208.0) | 210.3 | 210.3 | 1.011 | 3.000 | 0.33710 |
| office_computing | office_computing | 1959 | 3346 | 484.4 (68.3 + 0.0 + 416.0) | - | 484.6 | 2.329 | 20.000 | 0.11643 |
| models | models | 2022 | rented | 3.2 (0.0 + 3.2 + 0.0) | - | - | 0.016 | 10.000 | 0.00155 |

### Beside the game's sizing of each use

The game's numbers are read from the root's `data/tasks.toml` when the example runs; the share is what the
use's comment says a unit cost when found, with the line it is on. They are a ruler, and nothing here was
fitted to them.

| use | matter's machine | per unit, of a worker-month, r = 0.12, at found | the game's stated share | the line | the game's plant | run | minders | life |
|---|---|---|---|---|---|---|---|---|
| hoist | a steam crane of 10 tons in the works | 0.03731 | 1.04 | :204 "month, machinery 4.40, coal 0.494): when found, a unit costs 1.04 of a month's wage, of which six" | machinery 82 | coal 5.2 | 0.104 | 20 |
| electric_drive | an electric travelling crane of 10 tons in the works | 0.07828 | 1.04 | :246 "electricity 2.59, the year's means. When found a unit costs 1.04 of a month's wage (8.75), of which six" | electricals 4.92, machinery 68.5 | electricity 1.01 | 0.104 | 20 |
| tractor | a Fordson tractor | 1.90452 | - | none stated | machinery 54.2, steel 41.7 | oil 0.36 | 0.117 | 10 |
| cutter | an electric chain coal cutter | 0.37480 | - | none stated | electricals 11, machinery 87.7 | electricity 1.1 | 0.104 | 15 |
| combine | a horse-drawn combine of 7 ft | 0.49285 | 0.25 | :343 "Sized as the tractor was, to the design's first share: when found a unit costs a quarter of a month's" | machinery 20.2, steel 14.8 | oil 0.123 | 0.025 | 12 |
| office_machines | a Comptometer adding machine | 0.33710 | 0.45 | :386 "found, a unit costs 0.45 of a month's wage (3.97), of which eight tenths is the return a works must see" | electricals 16.59 |  | 0.09 | 15 |
| office_computing | an IBM 1401, its smallest system | 0.11643 | 0.135 | :435 "goods 10.74, electricity 4.86). When found, a unit costs 0.135 of a month's wage (2.253), of which six" | electricals 6.17 | electricity 0.139 | 0.0135 | 8 |
| models | a model, rented: one accelerator of 700 W for a month | 0.00155 | 0.02 | :489 "electricity 8.562, electrical goods 26.58). When found, a unit costs 0.020 of a month's wage (0.890), all" |  | electricals 0.01, electricity 0.0727 | 0 | 1 |
| moving_line | Ford's moving assembly line | 0.01149 | 0.25 | :549 "electricity 3.421): when found a unit costs 0.25 of a month's wage (2.598), of which six tenths is the" | electricals 3.97, machinery 19.97 | electricity 0.228 | 0.025 | 15 |
| automatic_machine | a machine tool controlled by tape | 0.36621 | 0.063 | :582 "7.038): when found a unit costs 0.063 of a month's wage (1.380), so that it takes 0.40 of tending" | electricals 2.1, machinery 8.86 | electricity 0.049 | 0.00316 | 12 |
| robot | a Unimate robot arm | 0.15686 | 0.0224 | :615 "14.19): when found a unit costs 0.0224 of a month's wage (0.922), so that it takes 0.55 of tending" | electricals 1.186, machinery 2.61 | electricity 0.01624 | 0.00112 | 12 |
| lights_out_line | a cell of robots that runs with its lights out | 0.02046 | 0.00174 | :651 "46.54): when found a unit costs 0.00174 of a month's wage (0.318), so that it takes 0.92 of tending" | electricals 0.0989, machinery 0.1414 | electricity 0.00191 | 0.0000348 | 8 |
| lorry | a Ford Model TT lorry | 1.24503 | - | none stated | machinery 71.4, steel 59.5 | oil 0.56 | 0.15 | 10 |

### Each kind of machinery, hours a kilogram, at the six steps

core_bridge's stand-in is a kilogram of cast iron before 1850 and of steel of 0.25 per cent carbon after,
shaped at the metal's build hours.

| kind | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 |
|---|---|---|---|---|---|---|
| mill_gearing | 0.195 | 0.188 | 0.176 | 0.140 | 0.133 | 0.133 |
| textile_frame | 0.402 | 0.393 | 0.372 | 0.282 | 0.265 | 0.265 |
| machine_tool | 0.495 | 0.489 | 0.470 | 0.290 | 0.260 | 0.260 |
| winding_set | 0.150 | 0.140 | 0.134 | 0.127 | 0.122 | 0.122 |
| general | 0.296 | 0.289 | 0.274 | 0.206 | 0.193 | 0.193 |
| core_bridge's shaped metal | 0.101 | 0.100 | 0.199 | 0.082 | 0.075 | 0.075 |

### Each machine's bill, and the share of its price resting on estimates

"On estimates" is the whole price where the source does not give the machine's whole mass, and otherwise its
stand-in parts and its erecting hours (the split of a sourced mass is estimated all the same).

| machine | bill | kg | price at found, h | on estimates | of which stand-in parts |
|---|---|---|---|---|---|
| hoist | mat:wrought_iron 13000, mat:cast_iron 11000, prod:machinery:general 5000, mat:hardwood 300 | 29300 | 6942.6 | 100% | 0% |
| electric_drive | mat:steel_025 8000, prod:machinery:general 2000, motor:cotton 17 | 10224 | 2293.0 | 100% | 0% |
| cutter | prod:machinery:general 574, mat:steel_080 100, motor:cotton 26, mat:wire_copper 30, mat:natural_rubber 20 | 1067 | 260.4 | 29% | 0% |
| coal_cutter | prod:machinery:general 540, mat:wrought_iron 200, mat:steel_080 22 | 762 | 226.4 | 27% | 0% |
| tractor | mat:cast_iron 600, mat:steel_045 300, prod:machinery:general 300 | 1200 | 172.3 | 100% | 0% |
| lorry | mat:steel_025 600, prod:machinery:general 250, mat:hardwood 200, mat:natural_rubber 50 | 1100 | 188.5 | 100% | 0% |
| combine | mat:hardwood 1200, mat:steel_025 800, mat:cast_iron 500, prod:machinery:general 1000 | 3500 | 675.8 | 100% | 0% |
| moving_line | mat:steel_025 20000, prod:machinery:general 5000, motor:cotton 30 | 25395 | 6871.5 | 100% | 0% |
| automatic_machine | prod:machinery:machine_tool 8000, mat:steel_010 500, motor:cotton 20, part:vacuum_tube 250, part:relay 175 | 8791 | 2999.2 | 100% | 5% |
| robot | mat:steel_045 1200, mat:cast_iron 200, prod:machinery:general 300, motor:cotton 7.5, mat:wire_copper 20, part:transistor 500 | 1819 | 640.9 | 73% | 2% |
| lights_out_line | mat:steel_045 8000, mat:aluminium 1000, prod:machinery:general 1000, motor:cotton 60, mat:wire_copper 200, part:chip 100 | 10992 | 4112.4 | 100% | 2% |
| typewriter | mat:cast_iron 8, mat:steel_080 4, mat:hardwood 3 | 15 | 91.4 | 100% | 0% |
| office_machines | mat:hardwood 3, mat:brass 3, mat:steel_080 2 | 8 | 151.1 | 100% | 0% |
| office_computing | mat:steel_010 900, mat:wire_copper 150, mat:aluminium 50, prod:machinery:general 200, part:transistor 4315, part:diode 6213 | 1306 | 3345.6 | 96% | 7% |
| models | electricity 1840, part:chip 0.17, mat:steel_010 0.5, mat:wire_copper 0.05 | 1 | 3.2 | 97% | 4% |

### Energy a MJ, in hours

| year | electricity | work:steam | work:ic | work | electricity, zero rents |
|---|---|---|---|---|---|
| 1750 | inf | 2.846e-1 | inf | 5.350e-2 | inf |
| 1800 | inf | 2.637e-2 | inf | 1.978e-2 | inf |
| 1850 | inf | 2.614e-2 | inf | 9.794e-3 | inf |
| 1900 | 3.314e-3 | 1.098e-2 | 4.732e-3 | 2.500e-3 | 3.317e-3 |
| 1950 | 5.842e-5 | 2.464e-3 | 4.727e-3 | 7.649e-4 | 2.018e-5 |
| 2000 | 2.693e-5 | 1.744e-3 | 4.837e-3 | 7.299e-4 | 2.017e-5 |
| 2050 | 2.778e-5 | 1.748e-3 | 4.839e-3 | 7.309e-4 | 2.017e-5 |

## What the numbers say

- **Every machine has a price from its year found, and no price matter wrote before moved.** The dump of
  every good's price at the six steps, 14,340 of them, is the same to the bit as main's, and the history run
  prints the same report but for its timings and the menu's size (2,410 goods and 21,823 rows, against
  2,390 and 21,768).
- **A machine's monthly cost hardly falls over two centuries.** Its minders dominate it, 208 hours each, and
  matter's own labour is the same at every date, so a machine built in 2000 takes about as many hours as one
  built in 1900. Only the steam machines fall, as the engines improve: the hoist from 482 to 268 hours a month
  at r = 0.06, the coal cutter from 731 to 440. The rate barely matters for the same reason: at 0.12 the
  costs rise by a few per cent, and the pictures at the two rates read the same.
- **Against the game's sizing, matter's machines are far cheaper a unit where history says one machine did
  the work of many hands, and dearer where it did the work of few.** At r = 0.12 the hoist's unit costs 0.037
  of a worker-month against the game's 1.04, the electric drive's 0.078 against 1.04, the moving line's 0.011
  against 0.25; the robot's 0.16 against 0.022, the automatic machine's 0.37 against 0.063, the lights-out
  line's 0.020 against 0.0017. Office computing (0.116 against 0.135) and the office machines (0.34 against
  0.45) come near. How far each lies rests mostly on `hands`, which is estimated for nearly every machine after
  1950.
- **Machinery costs two to three times core_bridge's stand-in a kilogram**: machinery in general 0.30 hours a
  kilogram in 1750 and 0.21 in 1900, against 0.10 and 0.08 for shaped metal. The machine tool is the dearest
  (0.49 and 0.29), the winding set the cheapest (0.15 and 0.13).
- **Electricity is nearly free in matter after 1900**: 3.3e-3 hours a MJ in 1900 and 2.7e-5 in 2000 at the
  history run's prices, so an electric machine's run is a rounding error beside its minders. That is matter's
  pricing of electricity, not this piece's.

## Each bill beside the top layer's remembered bill

`data/inventions.toml` writes some of the same machines whole, from numbers its head says were remembered,
not read. They are set here beside this page's bills; nothing was taken from them.

| machine | this page's bill | the top layer's remembered bill |
|---|---|---|
| typewriter | 8 kg cast iron, 4 kg steel of 0.8 per cent carbon, 3 kg hardwood; 60 h (1874) | 8 kg cast iron, 4 kg steel, 0.2 kg rubber; 40 h (1874) |
| tractor | 600 kg cast iron, 300 kg steel, 300 kg machinery, no engine (1917) | 700 kg cast iron, 400 kg steel, a 20 kW petrol engine, 200 kg machined; 300 h (1915) |
| combine | horse-drawn: 1,200 kg timber, 800 kg steel, 500 kg cast iron, 1,000 kg machinery (1918) | self-propelled: 5,000 kg steel, a diesel engine, 200 kg synthetic rubber; 2,000 h (1935) |
| lorry | 600 kg steel, 250 kg machinery, 200 kg timber, 50 kg rubber, no engine (1917) | a diesel lorry: 5,500 kg steel, a diesel engine, 300 kg synthetic rubber; 1,500 h (1924) |
| moving line | 20 t steel, 5 t machinery, 30 kW of motors (1913) | a whole works: 5,000 t steel, 2,000 induction motors, a building; 2 million h (1913) |
| robot | the Unimate: 1,200 kg steel, 200 kg cast iron, 300 kg machinery, 7.5 kW of motors, 500 transistors (1961) | 700 kg steel, 100 kg aluminium, four microprocessors (1982) |
| office computing | the IBM 1401's 1,389 kg: 900 kg steel, 150 kg copper, 4,315 transistors, 6,213 diodes (1959) | a transistor computer: 50,000 transistors, 8,000 kg steel, 1,000 kg copper (1959) |
| office machines | a Comptometer: 3 kg hardwood, 3 kg brass, 2 kg steel (1887) | the arithmometer: 4 kg brass, 1 kg steel, 3 kg hardwood (1851) |
| machine tool (a kind) | a kilogram: 0.80 cast, 0.15 forged, 0.15 cut away | a screw lathe: 800 kg cast iron, 50 kg steel, 20 kg brass (1800) |
| textile frame (a kind) | a kilogram: 0.50 cast, 0.40 forged, or a timber frame | a water frame: 600 kg hardwood, 200 kg cast iron, 30 kg brass (1769) |

## For the pieces that follow

- **matter-plant-bills** names the kinds above in its bills: `prod:machinery:mill_gearing`, `textile_frame`,
  `machine_tool`, `winding_set` and `general`.
- **matter-labour** reads `machines::table()`: each machine's `use`, `class`, `on`, `found`, `hands`,
  `life`, `run`, `minders`, `keyed` and `rented`, and prices `prod:machine:<key>` at the decade before's
  prices. It skips the keyed machines, copies each use's `from`, `reach`, `pace` and `cap`, and takes `scale`
  as above. The hoist's `hands` reads lifting, which the boundary prices as work (above).
- The two templates are `machinery` and `machine`; `data/kinds.toml` needs a kind for each (its neighbour
  "engine and machine works", flagged `schedule`) once the hooks are on main.
