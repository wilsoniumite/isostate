# Matter as the core: what could stop it, and the route in

Written on 11 December 2026, on her question of that day (`docs/BACKLOG.md`, "Matter from the world"): she
wants matter in, so is anything disqualifying, and when should it go in. Two studies answered it the same day.
One was a red team of five lenses (computation, the markets, truth to history, the data and its licence, the
game and its cost) with a verifier and a judge. The other was a study of the route, with four readers of the
core, three designs, a judge and a sceptic. Their working files are not in the repository. This page is what
she agreed from them. No code is built from it yet, and no island has moved.

It reshapes the migration path of `matter-core.md` (M1 to M6). M1 and M2 stand as agreed. M3 and M4, the
game's goods from matter, become the compile of today's goods, which enters the game at the content move (since
15 December a planned move of its own, before step 5's study: below, "When"). M5, the market for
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
- **Matter writes and the game computes** (15 December). Matter's own history run is no longer read against
  history; its content goes on being mended. The game's engine prices and times that content, and prospecting
  and capital are the game's own rules.
- **When.** An order, with what each step waits on, and no dates. Today's 30 goods are compiled into a world
  first, played beside the game and judged. Its mends follow. The content move is then a planned move of its
  own, before step 5's design study, with a fallback if the world is not ready. Step 5 is built on the compiled
  content. Then the numbers are chosen once by hand. Matter's new families of goods, toward about 300 goods,
  come after 1.0.
- **Cost.** About 70 pieces were matter's own when the route was agreed; the pieces that measured matter's own
  run have stopped. The compiled world and its move are about 20 pieces, most of them beside the order; the
  move itself comes between step 4's move and step 5's study (below, "Cost").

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

This part is an order, not a calendar. Each step says what it waits on and about how many pieces it is (a piece
is three to five hours of a builder's work); none has a date, and none should be given one. Since 15 December the
road carries no timeline: a step takes what it takes.

### 15 December: matter writes, and the game computes

Until 15 December most of matter's work was spent reading its own history run against history: a linear
programme solved each decade from 1750 to 2050, its rents found by tatonnement, and its energy a head, energy
mix, coal's price, iron and steel a head and discovery set beside history's rulers. The game's engine will answer
each of those questions its own way, with its own market, its own tasks rule, its own carriage, and its own
prospecting and capital. So every answer of matter's own run would be thrown away at the move. What lasts is
matter's content: the dated ways, the hours by class read from sources, the yields, the deposits as data and the
plant bills. From that day:

- **Matter writes; the game computes.** Matter's own runs are no longer read against history. Its examples stay
  and still run, but nothing is mended to bring their numbers nearer history's. Its tests that pin its own
  history run are set aside with one reason (`#[ignore]`; the crate's README lists them). Its tests of content
  stay on: atoms, books, threads, the sources' marks and the bills.
- **Content mends go on,** ranked by what the compiled world reads: food first, then the hours by class of the
  rows the game's methods use, the plant bills, the machines' bills, and the ways of searching that prospecting
  asks for. A mend changes matter's data outright, with no new switch of the era. Matter's switches all stay off
  by default; the question of its defaults is closed, since its own run is no longer a measure.
- **The compile computes as little as it can.** It reads matter with the hand pass on (each row's hours by class,
  done by hand about 1750) and every other switch off, since the others compute what the core computes its own
  way. It solves no programme of matter's: which of matter's rows stands for each of the game's methods is a hand
  table, and the base prices come from a cost recursion over the compiled cards themselves.
- **The compiled world of today's 30 goods comes first:** the 30 goods, 7 sectors and 51 methods, written from
  matter where it can and kept where it cannot, as a world folder the game can play beside its own content.
- **The content move is a planned move of its own, before step 5's design study.** On 11 December it was agreed
  that the content move would ride step 5's planned move, so that every island moved once. The order's own rule
  decides it the other way. Step 5 sizes plants, counts them against their markets and sets a rate of interest;
  measured on content about to be replaced, each of those numbers would be fitted twice. Two moves, each with its
  own measure, also say which change moved what, where one move with two causes cannot. Islands move twice, which
  costs a second re-anchor and labour report; saves carry no promise before the release candidate. The managing
  session decided this on 15 December and put it to Stella with its reason; she may turn it.
- **The fallback.** If the compiled world is not a candidate when step 4's move lands (step 5's study follows
  it), the study goes ahead on today's content, and the content move rides step 5's move as agreed on
  11 December. Nothing built before then is wasted either way.
- **Prospecting is the game's.** How the island comes to know its ground is a rule of the core, designed in
  `docs/designs/prospecting.md` (which lands with its first stage). Its first stages run on today's four digging
  fields and do not wait on the compile. Matter supplies content only: the ways of searching, what each show at
  the surface means, and, at prospecting's last stage, deposits as fields. Capital is the game's too: step 5
  takes its plants from matter's plant bills.
- **The direction is about 300 goods.** Today's 30 come first. Matter's new families of goods then bring the game
  toward about 300, one family at a time, and a game of 300 goods asks for its interface to be rethought: the
  lists of goods, the cards and the map views were made for 30.

### The order

The steps are numbered here alone. "Step 4" and "step 5" in this page are, as everywhere, the
order toward a stable core's (`docs/BACKLOG.md`): knowledge and the clock, and capital as a market.

1. **The stop.** Docs and matter's tests only; the game does not move. *Waits on:* nothing. One piece.
2. **Three pieces at once,** sharing no file of code. *Waits on:* the stop. About seven pieces in all.
   - The compile and its world: today's 30 goods from matter into `data/worlds/matter/`, with a table of the gaps
     and a prediction committed before the world's first run.
   - Interface 2's rules for goods made together, in the core behind a switch born off, tried on the gasworks' coke
     and a pasture's mutton. Each co-product must be steady within a tenth inside 36 months.
   - The move's faults checked by code, with the labour report (below, "At the move"), run first on the game as it
     is, so that the game's own faults are on record before any world is read by them.

   None of the three moves an island.
3. **The compiled world played and judged,** on sixteen seeds and both starts to 2050, beside the game, with arms
   that say which cause moved what, and a page with the verdict: each fault named as matter's content, a core rule
   meeting honest numbers, or the hand's. *Waits on:* the compile and the faults. One or two pieces.
4. **Mends, in three lines at once.** Content in matter's data, ranked by the verdict. The compile's further parts:
   co-products written as outputs once interface 2 is in, needs from physical properties, heat by band. The core,
   where honest numbers break a rule, each mend behind a switch or moving nothing. Beside them, the viewer learns to
   play a world folder, so that Stella can play the compiled world and not only watch it; and the growth guard is
   made declarable. *Waits on:* the verdict. Eight to twelve pieces.
5. **The content move,** a planned move of its own. Before it: the world a candidate by the verdict and its mends;
   the labour report and the faults beside main on sixteen seeds; a prediction of each standing fact, written
   first; and her yes after playing it. In the move the compiled content becomes the game's, built in as today's
   content is; the hand-written tree stays as a world and as a ruler; every golden hash and standing fact is taken
   again once, with its reason. *Waits on:* the mends, and step 4's move (so that the move is measured on the
   rules the game keeps). About two pieces. If step 4's move lands with no candidate world, the fallback above.
6. **Before step 5's design study,** matter's bench is run again with the textbook rule, and a year is timed on
   300 goods and 1,200 methods. Step 5's brief gains four lines:
   - plants as bills of matter's materials, at user cost;
   - each plant keeps its fuel for life;
   - only goods that change hands are traded, each town holding only its own;
   - the core's own trade between towns is the spatial price system.

   *Waits on:* nothing but itself; it must be done when the study starts.
7. **Step 5, capital as a market built of plants, on the compiled content.** Its study is measured on the compiled
   world; its first piece is the full site's auction (interface 2's second half), in place of the rules of room;
   its plants come from matter's plant bills, each with a life and a least size. Its planned move is every
   island's second. *Waits on:* the content move (or, by the fallback, carries it), and step 4's move. Twenty to
   twenty-seven pieces, as the roadmap has it.
8. **Then the numbers are chosen once by hand,** and the labour core is built on ground that stays. *Waits on:*
   step 5's move.
9. **Matter's new families of goods come after 1.0,** one at a time, each behind its key, toward about 300 goods,
   with the interface rethought for many goods before they come:
   - copper with its sulphur;
   - tin, lead and zinc;
   - salt, soda and the acids;
   - oil's fractions;
   - cement;
   - aluminium;
   - rubber and plastics.

   By then the core has matter's shape and saves carry their world, so a 1.x game does not change under its
   player. *Waits on:* 1.0, and the hard names of goods in the core's code turned into roles.

Beside the three pieces, the played world, the mends and the content move runs **prospecting**, from its design: its stages S0 to S4 on today's digging fields, each
landing off and switched on in its own move, five to eight pieces; deposits as fields from matter's content come at
its last stage. *Waits on:* its design, and nothing of the compile's.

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

When the route was agreed on 11 December, about 70 pieces were matter's own, beside 17 already agreed (M1, M2,
and the lists of outputs with roles); of the 70, 35 to 40 touched no core file. Since 15 December the pieces that
measured matter's own run have stopped, and the count is by the order above:

- the three pieces at once, about seven;
- the compiled world played and judged, one or two;
- the mends, eight to twelve: content five to eight, the compile's further parts two or three, the core two to
  four, the viewer one, the guard one;
- the content move, about two;
- prospecting, five to eight, beside them and not on the chain.

So about 20 pieces stand between today and the content move, and about twelve of the compile map's 25 pieces for
the whole compiler are built by then; the save's copy of its world, prices abroad and the new families come
later. The move itself comes between step 4's move and step 5's study, beside the first century's other work, and joins
the long chain to 1.0 only if the world is late. The roadmap (`docs/ROADMAP.md`) counts pieces and gives no dates.

## Where things are

- `docs/designs/matter.md` and its pages, among them `matter-verdict.md` and `matter-core.md`.
- `docs/designs/core-interfaces.md`, the four interfaces. Its third changes as decided above.
- `crates/isostate-matter`, the crate. The game uses none of it yet.
