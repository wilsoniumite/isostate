# Matter's hand hours by class: tending, clerking and judging read from the process

Written on 11 December 2026, for the route's task margin (`matter-route.md`, "The task margin"). Every row of
matter now carries its labour as done by hand, about 1750 or in its process's first years, split into the
game's five classes of task: haul, tend, clerk, judge and presence (`data/tasks.toml`). Hauling is read from
physics by its own module (`src/hauling.rs`, `matter-haul.md`). This page is about the other four and the
split itself. All of it sleeps behind `p.era.hand`: with the switch off matter prints what it printed before.

## In short

- **Every row at work has its classes.** Each of the 21,768 rows of Earth's menu has a kind of process
  (`data/kinds.toml`) and a split by class, with no class below nought and none not a number, at every decade
  of the run and at each of the six steps. A test fails a row at work that has none.
- **Tend, clerk and judge are read from the process where they can be.** Tending from the plant kept running
  and how long it holds its charge; clerking from the lots that come in and go out; judging from the ore that
  must be assayed and the works that must be drawn.
- **Under `p.era.hand` a schedule row's labour is the sum of its classes.** Keyed rows keep their written
  hours, split by class without changing the total.
- **The sources are thin.** No open source opened for this piece gives the crew of any furnace, kiln, vat or
  pan. Every crew is an estimate, and so is the time to clerk a lot or assay one. What is sourced: the stoker's
  hours a tonne, the lots by road and waggon, the fee for drawing a work, and the charges and holds of half a
  dozen vessels.
- **Most of matter's hours are not read at all.** The ways, crops, food, cloth and animals hold nine tenths of
  the run's hours, and their hours are hand data already, stated by need. Their split rests on a fallback that
  is an estimate. With haul at nought on this branch, 98.6 per cent of the hand hours of 1750 rest on
  estimates or fallbacks; with matter-haul's module tried beside it, 92.3 per cent.
- **Coal is dearer by hand than as written.** A tonne of coal in 1750 takes 6.6 hours by hand without haul,
  and 19.4 with matter-haul's haul tried beside it, against the 2.2 hours its rows have written.

## The two ways machines come

Tending, clerking and judging are tasks a person's time sets, so machines take them later through the copied
tasks rule; nothing in these classes is bought as energy, and nothing is counted both ways. That boundary is
the matter session's decision of 11 December, which the designer may overrule.

## Pay by class is not modelled

Matter counts every hour alike: its numeraire is the hour. An hour of judging costs what an hour of hauling
does, and the fee for drawing a work (a share of its cost) is turned into hours at that one rate. The compile
should know this: a class's hours are not its wage bill.

## What each class is read from

The rates are in `data/kinds.toml`, each on its own line with its source and the date it was read, or with
"estimated, because" and why. They were committed before the first run that read them. Rates that are not a
kind's sit in one table at the file's head; the rest sit under each kind, beside the fields the hooks wrote.
`src/tending.rs` reads them with a reader of its own.

**Tend** is read three ways, by kind:

- *A vessel kept running.* A row's tend is the crew that minds one vessel, times how long it holds its
  charge, over the charge, for each kilogram the row puts through: crew x hold / charge. The charge is the
  row's larger side, leaving out the air and water drawn free (blown or run through a vessel, never charged
  into it), or, where the file says so, the main good the vessel gives.
- *A fire.* A firing row (fuel burnt to heat at a band) is tended by its stoker, at 2.33 hours a tonne of
  fuel shovelled. A fire fed by electricity has no stoker, and heat let down from a hotter band has no fire.
- *A site minded.* A horse's, a wheel's and a mill's work is minding: its written hours are its tend.

Each hour is counted once. A fire is tended in the firing row that burns the fuel and an engine in the
engine row that makes the work; a row that takes heat or work as a good tends its own vessel and charge,
never the fire or the engine behind it. The effort of lifting, pumping, crushing, grinding and rolling stays
in the row's work input. The furnace rows' 1e-4 hours a megajoule of fuel, stated in `rules.rs`, is what the
hand pass replaces; it is no rate of this piece.

**Clerk** is the lots a row takes and gives: every good with atoms, in and out, in lots of a cartload by road
or a chaldron by waggon (ore, crushed ore and minerals), at a quarter of an hour to weigh, enter and pay for
each. Energy, air and water, the fluids of wells, brines and the sea (which run by pipe and channel) and
products with no atoms (a metre of bridge is no lot) are not clerked. The seller clerks its lots out and the
buyer its lots in.

**Judge** is two things:

- *How much the inputs vary.* Every deposit comes in three grades (rich at twice the typical, lean at 0.4 of
  it: `deposits.rs`), so a lot of ore may hold five times the metal of another, and each lot of ore or
  crushed ore taken in is assayed, at half an hour an assay. A good of fixed composition needs none.
- *What drawing a work needs.* A work drawn to its measures (a product of the templates with parameters: a
  span, a height, storeys) pays the fee for drawing and superintending it, five per cent of its price the
  decade before. The price is the decade before's (`EraCtx.before`; at a step, the step's own pricing with
  every switch off), never the year's own, so the fee hangs on no price the year is solving for. Where the
  work had no price then, the row's own cost at those prices stands in; where neither is a number, the fee is
  nought. In the run that leaves 248 rows at work without a fee in the worst decade.

**Presence** is set by hand for each kind (below).

### The rates and their sources

| rate | value | source |
|---|---|---|
| a lot by road | 1,000 kg | `carriage.rs`'s own carts: a carter and a horse draw a tonne on earth |
| a lot by waggon | 2,690 kg | the Newcastle chaldron, 53 long hundredweight, fixed in 1694 (Wikipedia, "Chaldron") |
| clerking a lot | 0.25 h | estimated: no open source opened gives it; Babbage (1832), chapter 15, says verifying costs are "sometimes considerable" and gives no hours |
| assaying a lot | 0.5 h | estimated from Beringer, *A Text-book of Assaying* (9th edition, 1904): a pot assay fused about half an hour, cupels six to a muffle, a heap sampled one barrow in twenty |
| the fee for drawing a work | 5 per cent of its cost | the American Institute of Architects' schedule of 1903; Hansard, 4 July 1876 (the New Law Courts' architect, engaged in 1870). That the custom held in 1750 is assumed |
| the stoker | 2.33 h a tonne | the Titanic's 175 firemen and leading firemen, four hours on and eight off, firing 600 tonnes a day (Wikipedia, "Titanic" and "Crew of the Titanic"). 1912's rate, the last of hand firing; the same a tonne in 1750 is assumed |

The vessels, crew x hold / charge (each crew estimated, since no source opened gives one):

| kind | crew | charge | hold | source of charge and hold |
|---|---|---|---|---|
| charcoal and coke | 0.5 | 20 t of wood | 120 h | five days' burn (Wikipedia, "Charcoal"); the heap's size estimated |
| roasting and smelting | 2 | 12 t | 24 h | Pearce's reverberatories of 1878, 12 tons of cold charge a day (1911 Britannica, "Copper") |
| ironworks | 2 | 1,918 kg of iron | 24 h | Hopewell's charcoal furnace, 700 tons a year by 1789 (Wikipedia) |
| steelmaking, special steels | 2 | 180 kg | 3 h | Huntsman's twelve pots of about 15 kg, about three hours (Wikipedia, "Crucible steel") |
| lime and cement | 1 | 27.5 t of lime | 72 h | 25 to 30 tonnes a batch, three days' firing (Wikipedia, "Lime kiln") |
| tanning and paper | 0.02 | 2,500 kg | 6,205 h | a pit of 100 hides, 7 to 10 months for the better leather (1911 Britannica, "Leather"); a hide's weight estimated |
| salt works | 1 | 1 t of salt | 24 h | estimated; the hold within the 1911 Britannica's twelve hours to four weeks ("Salt") |
| crushing, picking, gravity, magnets and flotation, oil and gas, refining, leaching, electrolysis, reactive metals, heavy chemicals, wire, ceramics and glass, polymers, electrical materials | 1 or 2 | estimated | estimated | none found; each reason is in the file |

The salt works' estimate was restated after the first run. It was two tonnes of brine a pan a day, laid on a
row's larger side; in a pond in the sun that side is thirty kilograms of sea water for each of salt, and the
first run gave salt works a third of the hand hours of 1900. It is now a tonne of salt a day, of the main
good. The same run found that air blown through a furnace and water run through a vat were being counted as a
charge, and that brines and sea water were being clerked and assayed by the waggon; both were mended in the
code. No ruler was looked to for either.

## Two ways to a row's total

- **Read** (the schedule kinds, unless the file says otherwise). The classes a kind reads are what they are.
  Each class it does not read takes its fallback share of the hours other than presence, so those hours are
  the read ones over one less the unread shares. Presence is its share of the whole.
- **Written** (every keyed kind, and five schedule kinds whose hours are already hand data stated by need:
  the land's year, animals kept, food, the household and the ways). The written labour is the total. Presence
  takes its share, the read classes keep their hours (scaled down together if they come to more than is
  left), and what remains goes to the unread classes by their fallback shares. A keyed row's classes sum to
  its written labour to a part in a billion.

The hand pass in the year's menu (`tasks::hand_pass`, the first of `era::menu_at`'s passes) sets a schedule
row's labour to the sum of its classes. It changes hours only, never inputs, goods or rows; a keyed row is
left to the bit.

## Presence and the fallbacks

Presence is work only a person may do, the class the game closes to machines. In the game it is a tenth of
shops and trades and all of care. Matter has no care; its presence sits in the ways. The ways' share is 0.15,
set by hand: the coachman and the guard a traveller goes with, the teller of tales aloud and the clerk at a
counter are presence, while most of a way's hours are driving, carrying and reckoning, which machines may take.
Every other kind's presence is nought: none of its tasks must be done by a person by nature or by law. One
share serves all the ways, though they differ (reckoning by hand is all clerking, a tale told aloud nearly all
presence): the kinds cannot be split by a way's name without the hooks' reader changing, so that waits.

Each kind's fallback is its own estimate, a split of its hours other than presence over haul, tend, clerk and
judge, with its reason in the file. The game's own shares never fill a class: they are the ruler below.
What can be split by hand from a sentence about the work is: a man's work is haul (lifting, turning a shaft);
an engine is tended; a carter loads (haul) and drives (tend, the game's word for driving); spinning and weaving
are minding a wheel and a loom.

Whatever a split hands on for machines to take (`tasks::open_hours`) holds the four open classes only, never
presence; a test reads the game's `data/tasks.toml` at run time to check that its classes are matter's, in
matter's order, and that presence is its one closed class.

## Against the ruler

Measured with `cargo run --profile work -p isostate-matter --example tasks`, on the generic endowment (Earth,
40,000 km2). Every ratio rests on rows nobody has yet read against a source. Each kind's split is weighed by
the run's quantities with every switch off; "dist" is half the sum of the five shares' differences from the
game's shares for the kind's neighbour (nought alike, one nothing in common). Haul at nought on this branch;
the last column tries matter-haul's module beside this piece (merged for a trial, not landed).

| kind (share of hours, 1750) | matter: haul, tend, clerk, judge, presence | the game's | dist | dist with haul |
|---|---|---|---|---|
| services (38) | .21 .26 .26 .13 .15 | .15 .25 .25 .25 .10 | 0.12 | 0.12 |
| crops (26) | .51 .38 .01 .10 0 | .45 .40 0 .15 0 | 0.06 | 0.06 |
| food (12) | .30 .60 .05 .05 0 | .20 .60 .05 .15 0 | 0.10 | 0.10 |
| cloth (9) | .10 .82 0 .07 0 | .20 .60 .05 .15 0 | 0.22 | 0.22 |
| carriage (3.4) | .53 .42 0 .05 0 | .70 .20 0 .10 0 | 0.22 | 0.22 |
| firing (1.6) | 0 .96 .04 0 0 | .45 .40 .03 .12 0 | 0.57 | 0.34 |
| crushing (2.0) | 0 .91 .09 0 0 | .60 .30 0 .10 0 | 0.70 | 0.30 |
| gravity and washing (2.1) | 0 .85 .07 .08 0 | .60 .30 0 .10 0 | 0.62 | 0.26 |
| open pits and quarries (0.1) | 0 .10 .85 .05 0 | .60 .30 0 .10 0 | 0.85 | 0.25 |
| underground mines | 0 .10 .83 .07 0 | .60 .30 0 .10 0 | 0.83 | 0.23 |
| roasting and smelting | 0 .90 .08 .02 0 | .45 .40 .03 .12 0 | 0.55 | 0.16 |
| ironworks | 0 .98 .02 0 0 | .45 .40 .03 .12 0 | 0.58 | 0.46 |
| buildings | 0 .40 .01 .59 0 | .40 .40 .02 .18 0 | 0.41 | 0.36 |

What the table says:

- **The kinds that are written come near the ruler,** since their split is a fallback written with the same
  sort of sentence about the work as the game's. That is no test of matter.
- **The kinds that are read are far from it without haul, and come near it with haul.** Without haul a
  furnace is all tending; with matter-haul's haul the mines come within a quarter of the game's shares and
  smelting within a sixth.
- **Judging is too large in the works that are drawn** (buildings, structures, ways, vessels): five per cent
  of a work's price is a large share of its hours when everything else in the price is goods. The game's
  builders judge 0.18 of their hours; matter's buildings judge 0.54 even with haul in. This is a finding, not
  a fault to mend by a rule: either the fee is not all judging (the superintending is partly managing the
  hauling), or matter's building rows hold too few hours of their own.
- **The ironworks tend nearly all their hours** (0.86 with haul): a keeper and his helper day and night over
  under two tonnes of iron is 25 hours a tonne of tending, and the furnace's fillers are haul, read from the
  tonnes. The crew is the estimate this rests on.

## Hours a head by class

From the same example. "Off" is the run with every switch off, its quantities times each row's classes; "on"
is the run with `p.era.hand` on. Hours a head a year; haul at nought on this branch except as the fallback
share of written kinds.

| year | written (off) | hand, off quantities | hand, on: haul, tend, clerk, judge, presence | all, on | with haul, on |
|---|---|---|---|---|---|
| 1750 | 180.2 | 185.9 | 54.0, 81.1, 20.1, 18.0, 10.4 | 183.6 | 197.9 |
| 1850 | 188.2 | 192.3 | 50.7, 70.6, 32.0, 20.0, 17.5 | 190.8 | 200.0 |
| 1900 | 156.5 | 159.5 | 39.9, 56.8, 26.9, 17.2, 14.6 | 155.3 | 155.8 |
| 2000 | 370.8 | 374.7 | 81.7, 120.7, 77.7, 43.2, 43.4 | 366.8 | 378.0 |
| 2050 | 397.9 | 402.6 | 86.7, 130.6, 83.6, 47.0, 46.7 | 394.5 | 409.9 |

The level hardly moves, since nine tenths of the hours are in kinds whose written hours are kept. The mix is
the news: the pictures `matter-tasks-head-on.png` (hours a head by class, a line each, on a log scale) and
`matter-tasks-mix-on.png` (the mix as shares) are written by the example.

**The share resting on estimates and fallbacks**, of all hand hours with `p.era.hand` on: 98.6 per cent at
1750, 99.5 at 1900 and 99.6 at 2050; with matter-haul's haul beside it (counted as not resting on this piece's
estimates), 92.3, 98.7 and 96.3. Within the kinds that read their total, which hold 5.6 per cent of the hours at
1750, 75 per cent rest on estimates (38 per cent with haul in).

**Coal**, bituminous, a tonne in 1750 through the rows the prices chose (mined, crushed and washed): 6.6 hours
by hand without haul (tend 5.7, clerk 0.6, judge 0.3), 19.4 with matter-haul's haul (haul 11.3, tend 6.6, clerk
0.6, judge 0.9), against 2.2 hours written on the same rows. Matter's hand hours are dearer than its written
ones for coal by about nine times. matter-rulers had not landed when this was written, so no ruler is printed
beside it; its command (`--example rulers`) should be run with the switch on and off once it has.

**The run.** With `p.era.hand` on the history run settles as before but for two or three decades (1890, 1900
and 2000 left unsettled against 1900 alone with the switch off), and the ore mined past its deposits' capacity
rises at worst from 1.3 to 4.5 per cent (9.2 with haul in). No good goes unmet. Its time, by the wall clock on
a shared machine, one run after the other: 14.2 s off against 17.5 s on, and in two later tries 24.0 against
38.7 and 18.2 against 24.3. About a quarter to a half more: the split is read again each decade.

## The mixed state

- **Haul is a stub on this branch.** A schedule row's hand hours lack haul until matter-haul lands; the batch
  that lands both merges haul first. Every figure above without "with haul" has haul at nought but for the
  fallback share of the written kinds.
- **Nine tenths of the hours are written.** The ways, crops, food, cloth, animals and the household keep their
  written hours, split by a fallback. Their hours are hand data stated by need, and reading them from a process
  waits for a way to read a way (by its name or its need), which the hooks' kinds cannot yet do.
- **The crews are estimates,** every one. A source of furnace and kiln crews about 1750 (a works' wage book, a
  parliamentary return of the 1830s) would replace them.
- **The 248 drawn works with no price** take no fee: their judging is short.
- **Plant and drilling** have their presence and fallback, but no rows until their switches are on; machinery
  and machine (matter-machines' two kinds) get theirs when they reach this file.
