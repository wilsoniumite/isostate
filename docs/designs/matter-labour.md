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
