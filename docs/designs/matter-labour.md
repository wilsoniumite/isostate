# Matter's labour by era: machines take tasks as they come

Written on 14 December 2026 for matter's route (`matter-route.md`, "In short" and "The task margin"). Matter's
crate only: nothing in the game reads what is described here. Everything here is asleep behind `p.era.tasks`
(which turns `p.era.hand` on too), off by default, so with every switch off matter prints what it printed.

The question this piece answers is the route's first: is matter true where labour lives, by era? Until now no
hour of matter moved with the year. Only which rows were allowed moved. With `p.era.hand` on, bituminous coal
as mined took 19.36 hours a tonne in 1750, and the same in 1950. This piece is the tasks pass of the year's
menu: machines take the tasks a person's time sets, as they become cheaper than hands, by the game's own tasks
rule, measured in hours at the decade before's prices.

Which tasks go through the rule and which are bought as work (lifting, pumping, crushing, grinding, rolling)
was decided on 11 December in planning matter's route, not by the designer, who may overrule it: tasks that
physics sets by energy stay with work, draught or steam aboard, bought from muscle or engines by price, and
only the hand hours of the five classes go through the rule, so nothing is counted both ways.

## Written before any run

This part was committed before the first run of the pass, so that git log shows the order. It reads no new
rate of history: the machines are matter-machines' (`data/machines.toml`), the hand hours wave 1's, the rule
the game's (`data/task_rule.toml`). Two things are this piece's own: how a machine's productivity becomes the
rule's scale, and the places each machine reaches.

### How a machine's productivity becomes the rule's scale

The copied rule prices a *unit*. A machine of quality one does the work of one unit, and at task `z` of a
class a hand is worth `worth(z)` units; at the class's easiest task a hand is worth the lower knot, `lo`
(0.3 units in hauling, 1 in tending, 1 in clerking, 10 in judging: the game's calibration). A machine when found
takes the easiest tasks first, so what history says one machine did, the work of `hands` hands of its class,
is read at `z = 0`. One machine is then `hands x lo` units, and the rule's scale is its reciprocal:

    scale = 1 / (hands x lo(class))          qeff = quality x dial / scale = quality x hands x lo

This is matter-machines' conversion (`matter-machines.md`, "How one machine's productivity becomes the
copied rule's scale"), applied as written, with `hands` from `data/machines.toml`, for every machine but one.
The dial is 1, as in the game. Nothing here is fitted to a first share: no number was chosen to land the
hoist at 0.20 of hauling or any use at its game share.

**The hoist, the one place it cannot be applied as written.** The hoist's 222 hands are a hand crane's gang
of four lifting against a steam crane (4 x 500 / 9: the steam crane raises 500 ton-feet a minute where four
men at a hand crane raise 9). Lifting is work by the boundary above: matter's engines and a man's work
(75 W kept up) already price every lift as energy. Read whole, the 222 count the lift twice: once as the
work the row already buys, and again as hands the crane takes. The gang's hours at a hand crane are all
lifting: 9 ton-feet a minute is about 456 W, more than the 300 W four men keep up at matter's 75 W each (a
crank is worked hard for short pulls), so nothing of their time is left over for handling. What a crane takes that is not lifting is the
handling around the lift: the load filled, carried and set down by hand where no crane stands. So the hoist's
`hands` are read here as the hand handling of the loads one crane moves:

    hands = lifts an hour x mean load, t x (filling, h a tonne + one stage of the works' lead wheeled, h a tonne)
          = 10 x 2.5 x (0.43 + 0.0244 km x 12.8 h a tonne-km)
          = 25 t an hour x 0.742 h a tonne = 18.56 hands

- The hand rates are matter-haul's own, so that the crane takes exactly the handling the hand rows count:
  filling a tonne into barrows, 0.43 hours (`data/handwork.toml`, `fill_h_t`, Rankine 1862), and wheeling it
  one stage of a works' lead, 24.4 m at 12.8 hours a tonne-kilometre (`lead_m` and `wheel_h_tkm`, Gillespie
  1853 and Rankine 1862).
- Ten lifts an hour is **estimated, because no source opened in this sitting gives a works crane's lifts an
  hour**: a cycle of six minutes (sling, lift, slew, lower, unsling, swing back) for a crane that lifts 50 feet
  a minute at its full load.
- A mean load of 2.5 tonnes is **estimated, because no source opened gives a works crane's mean load**: a
  quarter of its ten tons, the load factor matter-machines takes for the hoist's run (its run is 45 kW at a
  quarter of the time), so that the crane's hands and its coal rest on one reading of how hard it works.
- The slinger at the hook stays: matter-machines' hoist has one minder, its driver. Netting one slinger out
  would give 17.6 hands. It is not netted, because the hand rows' filling stands for the slinging.

So matter's hoist does the handling of 18.56 hands, not 222: 12 times fewer. The example prints the hoist
read with the 222 as well (`--hoist-hands 222`), as a bound on how much the boundary's reading moves it. Every
other machine's `hands` is matter-machines', read at the same share of the time worked; for the other cranes
(the electric drive, 51 hands, read the same way from the same source) the same double count stands, and is
left as matter-machines wrote it: the brief names the hoist alone, and the electric drive takes the works from
the hoist once it is found (below), so this page lists it as a known fault rather than mends a second number.

### The places each machine reaches

Where a machine works is matter-machines' (`on` in `data/machines.toml`, in the words of the game's `on`):
"works", a land sector (farm, pasture, forestry, quarry, claypit, ironmine, coalmine), or "carting". A row's
place is its kind's nearest game kind or land sector (`neighbour` in `data/kinds.toml`): a land sector or
"carting" is that place; any kind of the game's works (furnaces, mills and factories, hand trades, builders,
power stations and the rest) is "works".

The rest is the game's, copied into one table in `src/labour.rs` (`GAME_USES`) and marked as the game's
calibration; `tests/labour.rs` reads the game's `data/tasks.toml` at test time and fails if the copy differs:

| use | replaces | needs | switch |
|---|---|---|---|
| hoist | | | |
| electric_drive | hoist | | |
| tractor | | | |
| cutter | hoist | | |
| combine | | | |
| office_machines | | | office_machines |
| office_computing | | | computing |
| models | | | models |
| moving_line | | electric_drive | tending |
| automatic_machine | | | tending |
| robot | | office_computing | tending |
| lights_out_line | | models | tending |
| lorry | | | lorry |

`wide` is not copied: `tasks.tending_wide` is off in the game.

How matter reads them, with the reasons:

- **The switches.** Under the game's rules `computing`, `models`, `office_machines` and `lorry` are on and
  `tending` is off (`TasksParams::game()`). Matter follows: the uses behind `tending` follow `p.era.tending`,
  a switch of matter's own, off by default as the game's is. No machine before 1901 names one of them as its
  nearest use.
- **`replaces`, by year.** In the game a use that is laid (its goods in the content) takes the places it is
  on from the use it replaces for the whole run. Matter lays every use, so read that way the electric drive
  would take the works from the hoist in 1750, and the steam crane of 1850 would work nowhere. So in matter
  the replacement takes effect in the years the replacing use is offered (found, priced the decade before, its
  row allowed, its switch on): from then the replaced use no longer reaches the places the replacing one is on.
  The cutter replaces the hoist only where matter's hoist does not reach (the pits), so the one that bites is
  the electric drive taking the works.
- **`needs`, by year.** A use is offered only once each use it needs is offered in the same year.
- **Two machines for one use.** Where history gives two machines for a use (Firth's pick machine of 1861 and
  the electric chain cutter of 1911 for `cutter`; the typewriter and the Comptometer for `office_machines`),
  the use's machine in a year is the one with the lowest unit cost of those offered; its run, wear, minders and
  interest are what the rows take.
- **Keyed machines.** The tractor, the combine and the lorry are priced but not applied: matter writes their
  work as keyed rows already (the crops, carriage), and keyed rows are left alone.
- **The reach.** A row's machines are those whose `on` names its place (`labour::reaches`, one function, so
  that a later switch could narrow it, for instance to tasks a process has learnt). New tasks with new
  processes are not agreed, and nothing is built for them.

## What the pass does

`labour::tasks_pass` (`crates/isostate-matter/src/labour.rs`) is the second pass of the year's menu
(`era::menu_at`), after the hand pass and before plant's, under `p.era.tasks`. For a year y (a decade of the
history run, or a step):

1. **The machines offered** (`labour::offers`). Every machine of `data/machines.toml` that is not keyed, found
   by y, whose product `prod:machine:<key>` has a row the year's capability allows and a finite price the
   decade before, and whose every run good had one too. A price that is not a number is no price, never a free
   machine: such a machine is not offered that decade, and the rows keep their hand hours of the class.
2. **A unit's monthly cost**, hours, at the decade before's prices (`cx.before.p`): the copied rule's
   `unit_cost(r, life, plant, run, minders, w, qeff)` = ((r + 1/life)/12 x the machine's price + its run's
   value + its minders x w) / qeff, with w a worker-month of 208 hours (`haul::HOURS_A_MONTH`), r the era's
   `p.era.r`, and qeff = quality x dial / scale (the scale above; the dial 1; quality from the copied `pace`
   and `cap`, counted from the machine's year found, in `labour::quality`, the one place that reads them). The
   plant's part is plant's convention through its one reader, `plant::charge`: wear as the product, interest at
   r on its value, as hours.
3. **The rule at each place** (`labour::at_place`): each use's machine (above), and the parts of each class
   the uses hold, cheapest first, within `from` and `reach` (`tasks_rule::all_parts`). Presence is closed.
4. **Each row the rule reads** (`labour::through_rule`: a `schedule` kind; `labour::takes`): its hand hours by
   class (the hand split, `tasks::split_with`, held to the hand pass's hours, `labour::hand_hours`) are worker-
   months; `tasks_rule::hold` gives the part of each class held and the machine-months of each use. The row's
   labour becomes the hand hours not held, plus the minders (machine-months x minders x w) and the interest
   (machine-months x r x price / 12). The machines' run goods and their wear (`prod:machine:<key>` at 1/(12 x
   life) a machine-month) join its inputs. Hours and inputs change; no good or row is added, so indices hold.
5. **What is left alone.** Keyed kinds (crops, cloth, sawing, earth, rock, tunnels, carriage, the steel routes,
   engines, work and draught) are as the hand pass leaves them, so the tractor, the combine and the lorry are
   priced and never applied, the ploughman stays in the crops' hours and the carter in carriage's. Tasks that
   physics sets by energy are inputs of work, draught or steam aboard and never in a class's hours, so no
   machine takes a lift, a pump's work, a grinding or a draught that an energy input already pays for.
6. **The carry** (`labour::Carry`): the machines at work in a decade are the machine-months the rows took times
   their activities, over twelve. As plant's carry does, the next decade's demand gets only the growth, max(0,
   X - S), built over ten years: replacement is already in the wear the rows take. A machine not offered is
   taken by no row, so none of it is demanded.

### The machines' own chain

The first run with wear and run as goods in every row lost the prices of about a thousand goods in each decade
a machine was offered, and 17 goods of the people's demand had no price. The cause is in how matter prices: the
recursion (`solve::recursion`) starts every price at infinity and lowers it, so a good is priced only once some
allowed row of it has every input priced. Once every works row takes the steam crane, the crane's steam needs
cast iron, cast iron a furnace's lining, the lining firestone, and the quarry that dresses firestone takes the
crane: a cycle with no row to start it. Charging the wear as hours alone did not mend it, since the run's steam
closes the same cycle.

So the rows of the machines' own chain take their machines' run and wear as hours at the decade before's
prices, the same cost, and every other row takes them as goods (`labour::own_chain`). The chain is found on the
menu without machines: each good's *first row*, the row that first gives it a price in the recursion's order
(every input of it priced before it); the chain is the first rows of the goods the offered machines are made of
or run on, of the goods those rows take, and so on down. The machines' goods are then priced in the year as on
the menu without machines, and every other row may take them. (A first try took the cheapest rows at the decade
before's prices; it failed where a cycle inside the chain, coal pumped by steam raised with coal, starts from a
row that is not the cheapest.) Few rows are in the chain: the counts are below.

With `p.era.plant` on, plant's pass (after this one) gives each billed row its plant product, so the maker of
the plant product of a row in the chain is in the chain too; and a plant product's way in, which is a price and
not a process (plant's pass sets its hours whole), is left to plant. Without these two, the run with tasks and
plant on lost its prices in 2030 and 2050, once models judged in plant's own rows.

**Under `p.era.rungs`** (15 December 2026, off by default; it turns `tasks` and `hand` on): `labour::quality`
reads every use's ladder, copied with each rung's year into `data/task_rule.toml`, each rung whole from its
idea's year in the game's `data/abroad_history.toml`, in place of `pace` and `cap`; and the pit's haulage and
minding, which the game lays only under its `tasks.rungs`, are offered. It is the world's frontier: history's
rulers are averages that lagged it. Measured in [pit-machines.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/pit-machines.md), "Measured".

## What the island does now

Printed by `cargo run --profile work -p isostate-matter --example labour -- [--set p.era.r=0.12]
[--set p.era.tending=1]` on Earth's menu, the generic endowment over 40,000 km2, by decade of the history run
from 1750 to 2050, three ways: every switch off, `p.era.hand`, and `p.era.tasks`. All four runs (r at 0.06 and
0.12, the tending machines off and on) priced every good in every decade: no good of demand went unmet.

### Coal's hours a tonne

Bituminous coal as mined, the ore the bridge's `counterpart` reads, the chosen row's own hours a tonne (the
whole chain's in brackets), at r = 0.06, tending machines off:

| year | every switch off | hand | tasks |
|---|---|---|---|
| 1750 | 1.550 | 6.774 | 6.774 (6.776) |
| 1850 | 1.550 | 6.774 | 6.774 (6.776) |
| 1870 | 1.550 | 6.774 | 5.844 (5.971) |
| 1900 | 1.550 | 6.774 | 5.047 (5.244) |
| 1950 | 1.550 | 6.774 | 4.478 (4.530) |
| 2000 | 1.550 | 6.774 | 4.129 (4.136) |
| 2050 | 1.550 | 6.774 | 3.739 (3.806) |

At r = 0.12 the same to the third figure (5.049 in 1900, 4.132 in 2000); with the tending machines on, the same
(no tending machine reaches a pit). Beside `data/rulers.toml`'s coal lines (tasks' row, and its ratio to history):

| ruler | year | history | matter, hand | matter, tasks | tasks over history |
|---|---|---|---|---|---|
| the north-east coalfield at the pit (a lower bound) | 1745 | 4.18 | 6.77 | 6.77 | 1.62 |
| the same | 1805 | 4.55 | 6.77 | 6.77 | 1.49 |
| the same | 1855 | 3.84 | 6.77 | 6.77 | 1.76 |
| Walker Colliery's hewer alone | 1765 | 0.95 | 6.77 | 6.77 | 7.15 |
| the United States, bituminous | 1900 | 2.96 | 6.77 | 5.05 | 1.71 |
| the same | 1949 | 1.37 | 6.77 | 4.48 | 3.27 |
| the United States, all coal | 1949 | 1.53 | 6.77 | 4.48 | 2.93 |
| the same | 2000 | 0.158 | 6.77 | 4.13 | 26.2 |
| the United States, deep mines east of the Mississippi | 1949 | 1.62 | 6.77 | 4.48 | 2.76 |
| the same | 2000 | 0.266 | 6.77 | 4.13 | 15.5 |

![Coal's hours a tonne by decade beside the rulers, log scale; the two rates lie on one another](../shots/matter-labour-coal.png)

The coal row (the underground mine at 50 m) reads its haul from physics and its clerking from its lots, and takes
tend and judge from its kind's fallback (`data/kinds.toml`, "underground mines": haul 0.8, tend 0.1, clerk 0.03,
judge 0.07, estimated); its deposit's line is marked `~` (unread) in `data/deposits.toml`. Firth's pick machine
takes a quarter of its haul from 1870 and the electric chain cutter, found 1911, more: 0.61 of the pits' haul in
1950 and 0.69 in 2000. Nothing takes the rest. No machine of the game's table tends in a pit, and judging is
taken only by models, from 2022. So coal falls from 6.8 to 4.1 hours a tonne by 2000 and stops: the tending,
clerking and judging the fallback gives the pit (1.3 hours a tonne) and the haul the cutter leaves are a floor.
That is a finding with a cause one can name: the game's table has no machine for a pit's tending (the
winding engineman, the onsetter, the pumps' minder), and history's last fall of coal's hours, the surface mines
of the west that matter's deposits do not hold, is not in matter.

### Hours a head by class

Hours a head a year, hand | tasks, r = 0.06, tending off. Tasks' columns are the hours not held, then the
machines' minders and the interest on them:

| year | haul | tend | clerk | judge | presence | all |
|---|---|---|---|---|---|---|
| 1750 | 50.7 / 50.7 | 87.6 / 87.6 | 12.3 / 12.3 | 14.3 / 14.3 | 6.2 / 6.2 | 171.1 / 171.1 |
| 1850 | 46.5 / 39.7 | 77.4 / 78.1 | 19.1 / 19.1 | 13.9 / 14.0 | 10.0 / 10.0 | 166.8 / 162.3 (minders 1.1, interest 0.21) |
| 1900 | 41.6 / 21.8 | 63.6 / 62.6 | 27.0 / 21.3 | 18.0 / 17.9 | 14.6 / 14.6 | 164.7 / 145.5 (7.0, 0.21) |
| 1950 | 40.2 / 11.4 | 59.8 / 59.8 | 28.7 / 22.2 | 17.8 / 17.7 | 15.3 / 15.3 | 161.8 / 134.7 (8.0, 0.18) |
| 2000 | 90.9 / 15.6 | 122.6 / 122.7 | 77.8 / 37.3 | 44.0 / 43.9 | 43.5 / 43.5 | 378.7 / 283.2 (19.6, 0.52) |
| 2050 | 99.5 / 18.2 | 132.5 / 132.8 | 83.6 / 15.1 | 48.0 / 6.3 | 46.7 / 47.0 | 410.3 / 241.4 (21.4, 0.56) |

With the tending machines on (`--set p.era.tending=1`), tend falls too: 43.7 hours a head in 1950 against 59.8,
64.6 in 2000 against 122.6, and all hours 118.6 in 1950, 235.6 in 2000. At r = 0.12 every figure is within a
few per cent of these (all hours 147.5 in 1900, 283.8 in 2000).

### Machines' share of each class

Over every place, of the hand hours of the rows the rule reads, r = 0.06, tending off:

| year | haul | tend | clerk | judge |
|---|---|---|---|---|
| 1850 | 0.231 | 0 | 0 | 0 |
| 1900 | 0.570 | 0 | 0.213 | 0 |
| 1950 | 0.803 | 0 | 0.234 | 0 |
| 2000 | 0.888 | 0 | 0.527 | 0 |
| 2050 | 0.871 | 0 | 0.827 | 0.889 |

By place: in the works haul is 0.32 held in 1850, 0.66 in 1900, 0.92 in 1950 and all of it from 2000 (the crane,
then the electric drive at its cap of quality); in the pits 0.26 in 1870, 0.46 in 1900, 0.61 in 1950, 0.69 in
2000; the farms, pastures, woods and quarries hold nothing until models judge there from 2022, because the
tractor and the combine are keyed and the hoist and the cutters do not reach them. With tending on, tend in the
works is 0.30 held in 1950 and 0.51 in 2000 (the moving line, then the robot), and 0.89 in 2050.

![Machines' share of each class's hand hours by decade, r = 0.06, tending off](../shots/matter-labour-shares.png)

Draught and power at a shaft by maker barely move with the machines (the boundary keeps them apart): in 1850,
92 MJ a head of draught from the horse and 100 MJ of power at a shaft from water; in 1900, 55 MJ of the traction
engine's draught and 388 MJ of water's power; from 1950 the tractor's own engine in the field (275 MJ) and the
motor (200 MJ). The traction engine's sweep of the horse from 1870 is matter-draught's known fault (no farm
size), not this piece's.

### Iron and steel, energy, the bridge's goods

Iron and steel a head (rulers.rs's arithmetic) rise a little under tasks, the machines' own metal: 8.8 kg a year
in 1900 by hand against 9.8 with machines, 49.3 against 52.4 in 2000. Energy a head: 4.38 GJ in 1850 by hand
against 4.90 with machines (the cranes' steam), 18.4 against 19.0 in 2000; the ruler for England and Wales is
35.3 in 1750 and 91.3 in 1850, so matter's energy stays a tenth to a twentieth of history's whatever the machines
do.

The bridge's goods at the steps, hours a kilogram, through era's step entry (`era::step_prices`), hand on and
tasks off | tasks on: at 1750 nothing moves (no machine found). At 1900: coal 0.0068 | 0.0052 (-23%), ironstone
0.0045 | 0.0035 (-21%), pig iron 0.0992 | 0.0913 (-8%), steel 0.0706 | 0.0647 (-8%), bricks 0.0262 | 0.0246
(-6%), shaped machinery 0.1215 | 0.1155 (-5%), rails 0.1285 | 0.1225 (-5%), grain 0.1263 | 0.1253 (-1%); timber,
stone and clay do not move (quarries and the wood are reached by no machine before models).

### The hoist

In its year found, at the decade before's prices with every switch off: a crane costs 6,845 hours, its steam
219 hours a month. Read as the handling around a lift (18.56 hands), a unit costs 0.415 of a worker-month at
r = 0.06 and 0.445 at 0.12, and the hoist takes 0.359 and 0.347 of hauling in the works. Read with
matter-machines' 222 hands (the bound), 0.035 and 0.037 of a worker-month, and 0.786 and 0.774. In the run the
crane holds 0.32 of the works' haul in 1850 (0.54 with the 222); by 1900 the electric drive has taken the works
from it (its part when found, 0.65 of the works' haul), and from then the two readings give the same island.

### Every ruler before and after

The rulers command now reads the era (`cargo run --profile work -p isostate-matter --example rulers -- --set
p.era.tasks=1`). Its coal lines still compare the row's own hours read on the menu *without* the year's passes
(`rulers::measures` reads the setup's menu), so they print 1.550 with every switch on or off; the whole chain,
which the command prints beside them, moves as above (6.776 in 1750 by hand and with tasks; 5.244 in 1900, 4.530
in 1950, 4.136 in 2000 with tasks). The rest, every switch off | hand | tasks: steel a head in the United
States' 1900 line 9.1 | 6.5 | 7.5 kg, 1950 16.9 | 17.2 | 18.7, 2000 45.2 | 45.5 | 48.4; iron and steel 1900 11.5
| 8.8 | 9.8; energy a head 1850 4.94 | 4.38 | 4.91 GJ, 1900 4.90 | 5.44 | 5.41, 2000 20.3 | 18.4 | 19.0; coal's
share of energy 1850 0.966 | 0.953 | 0.956. Its six steps are `principles::prices`, era off, and print 1.550 and
1.552 every way: the steps with the era are this example's.

### The working month, the mixed state and the time

**The working month** (`--working-month`: Britain's working month of the era, `rulers::working_month_britain`,
in place of 208 hours) moves little: coal 5.829 in 1870 against 5.844, 4.478 in 1950 against 4.478; the works'
haul held 0.247 in 1850 against 0.231; all hours a head 144.2 in 1900 against 145.5. A longer month makes a
hand's month dearer against a machine's and the share a little higher, but the minders, who dominate a machine's
cost, are paid the same month.

**The mixed state.** With `p.era.plant` off, every row keeps its plant hours, stated at 1900's pace, beside
labour that is now of its era: of the rows each year allows, 11,997 schedule rows carry stated plant hours in
1750, 12,324 in 1850, 19,802 in 1900, 20,742 in 1950 and 20,799 in 2000, most of them buildings (3,313 to 8,059)
and structures (4,916 to 5,861). With plant on (`--set p.era.plant=1`), the rows with no bill still do: 11,310 in 1750, 11,249 in 1850, 18,598 in
1900, 19,391 in 1950 and 19,447 in 2000, again mostly buildings and structures, which have no bill. With tasks and
plant on together every good is priced in every decade, and coal takes 6.51 hours a tonne in 1750, 5.67 in 1900,
4.62 in 1950 and 3.75 in 2000 (plant on alone, its own fault, swings from 1.3 to 314 and 2,426).

**The time.** The rulers command, processor time (PowerShell's `TotalProcessorTime`, the whole command with its
31 decades): every switch off 10.2 s, hand 14.4 s, tasks 33.6 s. The tasks pass reads the hand split again and
finds the machines' own chain in every decade with machines, and the solve takes more rounds.

## What moved and what did not, and why

- **Moved:** hauling in the works and the pits, and clerking in the works, from the decades their machines were
  found; judging everywhere from 2022; tending in the works only with `p.era.tending` on. Coal, ironstone, iron,
  steel and bricks get cheaper in hours from 1850 and 1870; hours a head fall by 12 per cent by 1900 and 25 per
  cent by 2000. Each for a cause one can name: a machine priced by matter, found when history found it, taking
  the tasks of its class where its unit costs less than a hand is worth there.
- **Did not move:** everything before 1850 (no machine found); the farms, pastures, woods and quarries until
  2022 (the keyed tractor and combine, and no machine of the table reaches a quarry before models); tend with
  the game's switch off; presence ever; the keyed rows; coal below about 4 hours a tonne (above).
- **The rate barely matters.** At 0.12 against 0.06 every share moves by a hundredth or less: a machine's
  monthly cost is mostly its minders (208 hours each), and its plant's part is a tenth or less.

## Also said

- **No craft factor.** The route's judge proposed a factor for each era. A factor would be a number aimed at
  history; here every hour that falls falls because a machine took it, and no number was chosen to bring coal
  nearer a ruler.
- **The hour is the numeraire.** A machine whose cost in hours falls (its steam cheaper, its iron cheaper, its
  quality grown) is the real wage rising against it. That is the whole mechanism.
- **The decade before's prices.** Every machine is costed at the decade before's prices (at a step, the step's
  first pricing with every switch off): the year has no loop through its own prices, and a machine is bought on
  what it cost when the decision was made.
- **The game's calibrations.** The schedule's knots, each use's `from`, `reach`, `pace` and `cap`, and
  `replaces`, `needs` and `switch` are the game's, inherited as they stand. The shares rest on the knots (how
  many machine units a hand is worth at each task) and on pace and cap (how fast a machine improves after its
  year found: the electric drive's 0.65 of the works' haul when found becomes all of it by 2000 through quality
  alone). Pace and cap are leaving the game: history's ladders (`docs/designs/ladders.md`) replace them, and
  `labour::quality` is the one place a later piece reads the rungs instead.
- **Static shares.** A row holds its target share at once: there is none of the core's eight-year adoption lag
  (`adopt_years`), so matter leads the core by about that lag.
- **The mixed state** of rows with no plant bill is counted above, not hidden.
- **Two ways machines come**: tasks set by energy are bought as work and only a person's time goes through the
  rule, a decision of 11 December made in planning the route, which the designer may overrule.
- **New tasks with new processes** (machines reaching a process's tasks only as it is learnt) are not agreed and
  not built; `labour::reaches` is the one place a later switch could narrow a machine's reach.
- **Which ratios rest on what.** Coal's rests on the underground mine's row: its haul from sourced hand rates
  (filling, wheeling, hewing and putting, `data/handwork.toml`), its tend and judge on its kind's fallback
  shares, estimated, and its deposit's line unread (`~`). The machines' `hands` are estimated for most machines
  after 1950 (`matter-machines.md`), and the hoist's here. The keyed rows' hours and the building hours are
  hours stated in code and were not read against a source.
