# Matter as the core: what could stop it, and the route in

Written on 11 December 2026, on her question of that day (`docs/BACKLOG.md`, "Matter from the world"): she
wants matter in, so is anything disqualifying, and when should it go in. Two studies answered it the same day.
One was a red team of five lenses (computation, the markets, truth to history, the data and its licence, the
game and its cost) with a verifier and a judge. The other was a study of the route, with four readers of the
core, three designs, a judge and a sceptic. Their working files are not in the repository. This page is what
she agreed from them. No code is built from it yet, and no island has moved.

It reshapes the migration path of `matter-core.md` (M1 to M6). M1 and M2 stand as agreed. M3 and M4, the
game's goods from matter, become the compile of today's goods at step 5's planned move. M5, the market for
joint products, is interface 2 of `core-interfaces.md`, built in step 5. M6, generated goods, becomes
matter's new families of goods, after 1.0.

## In short

- **Nothing disqualifies matter.** Of 21 charges, 7 are serious and each has a mend of known size, 13 are
  minor, and 1 is not real. Two came close: the market for joint products, and matter's labour, which is the
  same at every date.
- **Matter goes in as a compiler.** It writes each world's content once, into the world's folder, and never
  runs in the month. The core prices and times what matter writes.
- **It joins the core at the task margin.** Each of matter's methods carries its labour by class of task,
  hauling's hours from physics, and the tasks rule lets machines take them as they come.
- **When.** Matter's mends and checks start now, beside the order. Today's goods are compiled into a world to
  play by mid-January. The content move rides step 5's planned move, so every island moves once. Then the
  numbers are chosen once by hand. Matter's new families of goods come after 1.0.
- **Cost.** About 70 pieces of matter's own. 1.0 comes four to eight weeks after the draft road's May.

## Nothing disqualifies it

Two calls came close.

**The market for joint products.** `matter-verdict.md` says no rule was found that prices co-products. If that
held, every ore would break the core, since every ore yields several goods. It does not hold. Stage 4's bench
measured one rule, and the rule had two faults: a row ran only for its main good, and a full site's rent was
set against the importer at 100 times the price (`bench_market.rs`, near lines 263 to 279). With the rent set
at price less cost, a copy of the rule finds the linear programme's rents and hours exactly. The textbook rule
settles too: each price moves on its own excess demand, and each works decides on its whole revenue. After a
shock of a tenth, co-products settle again in 6 to 19 months, single goods in 6 to 11.

Still unshown: the core's own market with step 5's capacity rule and demand by need both on. In a crude toy,
Sraffa's square case swings 84 per cent once capacity follows use. Under demand by need, even goods of one
output swing 23 to 34 per cent. That is step 5's risk with or without matter. A chain that will not settle can
be netted into one row, as the gasworks' coke is today.

**Truth where labour lives.** Matter's mines and chemical works run at the pace of a mechanised works of
about 1900 at every date (`rules.rs`, its opening comment), and its plant is counted as hours, not goods.
- Deep coal takes 1.6 hours a tonne at every date, against 16 to 25 in England in the 1740s and 0.16 in the
  United States in 2000.
- Oil comes out about fifty times too cheap against coal in 1900.
- Iron and steel a head come out 1.3 to 21 times too low, and energy a head 33 to 35 times too low in 1900 and
  1950.

The verdict put this down to the missing stock of plant, which step 5 brings. The larger cause is labour that
never changes with the era. Taken into the game as it stands, matter would make the labour channel less true
than the hand-written content. So it is mended in the crate before any of matter's numbers enter the economy
(below, "The task margin").

Two charges were not close:
- **Computation.** With each town holding only its own goods, a run costs about 1.1 times today's. With
  today's dense tables over towns, goods and methods it would cost 2.9 to 4.2 times, and the gate's sweep
  would pass its 30 minutes. So the tables go sparse first.
- **The data's licence.** Facts carry no copyright, and the large sources are American. The fault was in the
  headers, which named sources the builders never read. That was corrected before the crate was pushed:
  each header now says its numbers were written from the standard tables as remembered, not read from them,
  and are not yet checked line by line.

## How matter goes in: a compiler

Three designs were judged:
- matter grown into the core from the outside in;
- a compiler;
- a second economy beside the old one, switched over whole.

The compiler was chosen, with the best of the other two grafted on.

- **Matter writes each world's content once,** into the world's folder, in the form the core already reads
  (`docs/worlds/README.md`). That content holds:
  - goods with a mass a unit;
  - methods with several outputs;
  - plants as bills of goods with a life;
  - deposits;
  - ideas with their parents and sources.

  It writes again only when that world's matter or know-how data are edited. It never runs in the month.
- **The core prices and times what matter writes,** with its own market, plants and ideas. Matter's recipes
  are where it is strong; its prices and timing are where it is weak, and those are the core's job.
- **On Earth matter gives the quantities,** and history's sourced figures give the prices wherever history has
  them. Other worlds take those figures scaled by matter's ratio of that world to Earth. A good Earth lacks has
  no ratio and plays at matter's own price, so matter's errors of level must be mended, not cancelled.
- **Needs, services and the classes of task stay hand data,** in named files that the gauge counts.
- **The hand-written tree stays,** as a world and as a ruler.
- **A save copies its world's folder,** about a megabyte, and plays from the copy. This is her rule of
  10 December: a child copies its parent; it does not point at it.

## The task margin

Agreed on 11 December. Each of matter's methods carries its labour as done by hand about 1750, from sourced
figures, split into the five classes of `data/tasks.toml`: haul, tend, clerk, judge and presence. The tasks
rule (`docs/rules/tasks.md`) then lets machines take those tasks as they come, and matter prices the machines
from the deposits up.

- **Keyed to kinds of process, not to names.** Today the classes are given by method name, and a method the
  file does not name has no classes, so no machine ever touches it (`data/tasks.toml`, the header of "The
  works"). The split moves to matter's kinds of process, about fifty of them (its row classes and its
  templates' kinds). A test fails when a method at work has no classes.
- **Haul from physics** (her direction, 11 December). Hauling's hours are the tonnes a process moves, lifts
  and breaks for each unit it makes, at what a person does by hand in an hour. Lean ore hauls more than rich
  ore, and a process with more slag or more fuel hauls more.
- **Tend, clerk and judge are read from the process where they can be.** Tending comes from the plant kept
  running and for how long; clerking from the goods in and out, and the lots they come in; judging from how
  much the inputs vary, and how much drawing a template needs. What an hour of each costs in a given year stays
  sourced. Today's shares in `data/tasks.toml` are the ruler.
- **Presence** stays hand data.
- **Machines.** Matter prices a machine's plant and its running: the hoist's 82 of machinery becomes the steel,
  copper, hours and energy in it. What a machine can do, and when it comes, stay history's.

Also mended in the crate:
- plant as a bill of goods with a life and a least size, charged at (r + 1/life) of its price, with r at 0.06
  until step 5 gives a rate;
- carting, dressing and the empty journey back;
- how deep a shaft or a well can go in each era;
- drilling by era, with pipelines paid as haulage;
- a wall for timber piers.

## When

The order's rule stands: what every rule reads is settled first, and nothing is tuned meanwhile. With matter as
the core, two things join what is settled first: what things are made of, and what each way of making them
costs.

1. **Now, beside the order, in matter's crate, touching no core file.**
   - The probe of joint products. The core's own rule of stock and price is copied into matter's bench, and
     run on copper and sulphur, wool and mutton, the refinery's split and a full deposit. About 3 pieces; its
     pass mark is written before it runs.
   - Matter mended at its causes (above).
   - About 200 rows read against their cited sources, with the hit rate published. Later, before any of
     matter's numbers move the game, a script checks the tables against open data: NIST's open tables,
     Wikidata and USGS.
   - A page that maps the compile: land sectors, heat by band, needs.

   Beside these, in the core, come physical units (M2) and the card of structures (M1). On Earth the card is
   now worth the material it picks by height, era and rock, since the railway's price list and bank already
   bring the bill near history's.
2. **By early January.** Interface 2's rules for co-products go in behind a switch in the core, tried on the
   game's own joint products, the gasworks' coke and a pasture's mutton. Each co-product must be steady within
   a tenth inside 36 months.
3. **About mid-January.** Today's 30 goods are compiled from matter, as a world she can play beside the game.
4. **Before step 5's design study.** Matter's bench is re-run with the textbook rule, and a year is timed on
   300 goods and 1,200 methods. Step 5's brief gains four lines:
   - plants as bills of matter's materials, at user cost;
   - each plant keeps its fuel for life;
   - only goods that change hands are traded, each town holding only its own;
   - the core's own trade between towns is the spatial price system.
5. **Step 5's planned move is also the content move.** In the same move the game's content becomes the
   compiled 30 goods, so every island moves once. Before it comes a labour report (below, "At the move").
6. **Then the numbers are chosen once by hand,** and the labour core is built on ground that stays.
7. **Matter's new families of goods come after 1.0,** one at a time, each behind its key:
   - copper with its sulphur;
   - tin, lead and zinc;
   - salt, soda and the acids;
   - oil's fractions;
   - cement;
   - aluminium;
   - rubber and plastics.

   By then the core has matter's shape and saves carry their world, so a 1.x game does not change under its
   player.

Two points can stop the move: the probe of joint products, and the compiled world she plays. Everything before
them is worth having whichever way they fall: the units, the card, the interfaces, a core that holds many
goods, and matter mended.

## At the move

- **A labour report beside main,** on the same seeds:
  - work's share of income in 1900, 1970 and 2050;
  - machines' share of each class, by decade;
  - the hands in services, on the land and in the pits;
  - pay by class;
  - each machine's cost a unit in 1950 and 2000.
- **A list of faults, checked by code:**
  - money;
  - mass;
  - a town's output or a price falling tenfold in a year;
  - a good wanted and not on offer for five years;
  - prices apart by more than carriage.
- **A prediction written before the run,** with its cause, of which way each standing fact moves.
- **Her yes, after she has played it,** as for the globe.

## Decided, with reasons

- **A price abroad for goods that can be traded, never for land.** Interface 3 as written, "a price abroad for
  every input nobody makes, land included", would cap the rents of land and sites, and rents are what the cost
  recursion is for. Land and sites are rationed by rent, never capped.
- **The settled island stays alone by default,** as the game's name says, and trade abroad is a setting. Demand
  by need lets households go without, which keeps rents finite.
- **The growth guard** (`crates/isostate-core/src/standing.rs`) becomes declarable before the move, so that an
  honest, slower century can land with a written reason: a band is a ruler, never a gate (her rule of
  27 November).
- **Matter's new families of goods come after 1.0.** The core takes matter's shape before 1.0, so adding them
  later rebuilds nothing.

## Open

- **Mithril's name.** It may be a registered trade mark for game software; to be checked before any world
  ships.
- **How an island alone finds a key with no base.** Either by a hazard, once its parents are known and its
  inputs are made there, or never alone.
- **The sandbox's tools from matter.** A ground brush for each family of deposit, and a world's matter edited
  by hand and recompiled into a child world.

## Cost

About 70 pieces are matter's own. They come beside 17 already agreed: M1, M2, and the lists of outputs with
roles. Of the 70, 35 to 40 touch no core file and run from the first day. 1.0 slips four to eight weeks from
the draft road's May, since the move sits on the long chain between step 5 and the labour core.

## Where things are

- `docs/designs/matter.md` and its pages, among them `matter-verdict.md` and `matter-core.md`.
- `docs/designs/core-interfaces.md`, the four interfaces. Its third changes as decided above.
- `crates/isostate-matter`, the crate. The game uses none of it yet.
