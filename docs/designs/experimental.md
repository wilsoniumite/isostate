# The experimental rules

Historical design through 0.6.0. The [new game](../../data/matter/README.md)
has one economy. Causes, Rungs, Reviews, Ports and Whole tasks are in it.
Abroad and Acts are out. The preset and its command-line option have been retired.

One choice on the start page, **Rules: Game or Experimental**, off as the page
comes, that plays the newest switches before they are the game's. Built on 11
December 2026, on Stella's ask of that day for "an experimental build
alongside the release, one with more of the latest systems turned on, even if
they don't pass our release standards".

It is a choice in the same program, not a second build. A second build would
be three platforms built twice, and its saves and notes would not say which
rules they were made under. Here a saved game and a note say so themselves.

## What it turns on

The set is one list in the core, `SET` in
`crates/isostate-core/src/experimental.rs`. Each line is a switch by its
dotted name, as `--set` takes it, and the value it is set to; the start page's
tooltip shows each line's name and one plain line, with a link to Wikipedia
where there is one. No number is chosen there: each switch keeps the values
its own piece landed with.

| Switch | On the page | What it does | Its page |
|---|---|---|---|
| `abroad.ideas` | Abroad | technology comes by sea to the settled island too (it is on at landfall already) | [../rules/abroad.md](../rules/abroad.md) |
| `tree.causes` | Causes | technology discovered by its causes, not after a year; the years abroad are history's (`data/abroad_history.toml`, read against sources on 11 December) | [../rules/causes.md](../rules/causes.md) |
| `tasks.rungs` | Rungs | each machine for tasks gets better in a town only as that town learns its generations, the rungs of its ladder read from history (`data/tasks.toml`, docs/designs/ladders.md), in place of a yearly pace up to a cap. Added 15 December 2026: see "Rungs joins" below | [../rules/tasks.md](../rules/tasks.md), "Rungs" |
| `state.book = "history"` | Acts | history's book of acts: schools, pensions, the roads on the rates and the universities in the years they came, England's on the settled island and New Zealand's at landfall | [../rules/state.md](../rules/state.md), "History's book" |
| `firms.by_month` | Reviews | each firm reviewed in its own month, each town's entry in its own month | [../rules/works.md](../rules/works.md), part K |
| `ports.enabled` | Ports | every shore a landing unless a town's harbour trust has built a quay, a dock or a terminal there where its trade pays, each berth charging a ton by its kind and year from sourced rows. Added 15 December 2026 | [../rules/ports.md](../rules/ports.md) |
| `tasks.whole` | Whole tasks | as hauling machines take a part of a place's hauling, the tending and judging that served it go with them (form A, `share × (1 − theta × H)`), each hand freed charged to the hauling machines; only the collieries have a `theta` (tend 0.81, judge 0.51, read from Britain's pits). Added 15 December 2026: see "Whole tasks joins" below | [../rules/tasks.md](../rules/tasks.md), "Whole tasks" |

`abroad.ideas` and `tree.causes` together are "ideas that come by sea at
history's years": the first alone reads the game's own table of years abroad,
not history's.

No line of the set is the land's now, so an experimental game is on the
game's own planet. From 11 to 14 December 2026 the set's first line was the
planet's lowland (`land.globe.arcshore`, "Lowland"), and an experimental game
was on another planet than the game's, kept under a name of its own. On 14
December the lowland became the game's (see below), and that planet is now the
game's: the same settings make the same file's name, so a player's kept
experimental planet is read as the game's. Should a line of the land join the
set again, the start page asks for its planet apart
(`island_map::planet_of`).

## The lowland leaves the set, 14 December 2026

The planet's lowland was switched on in the game's rules
(`GlobeParams::game()`, docs/designs/globe.md, "The lowland made the game's"),
on Stella's yes of 11 December. In the set it would then set what is already
set and tell the player nothing, so its line was taken out in the same commit,
and the set has five lines. The sweep of 11 December below stays as it was
measured, with the lowland among the five systems then; the game's own sweep
on the lowland is in globe.md, which sets the lowland's part of those moves
apart from the other four's.

A game begun under the experimental rules before this stood on the lowland,
and is played again there; one begun under the game's rules stood on the
planet without it, and is played again on that one (`save::Save::on_lowland`;
saves since this day say `"lowland"` themselves).

## Curves leaves the set, 16 December 2026

The railway's least radius (`ways.rail_radius`) was switched on in the game's
rules (`WaysParams::game()`, [../rules/rail-course.md](../rules/rail-course.md),
"The least radius made the game's"), on Stella's yes of that day. Its line
was taken out of the set in the same commit. Nothing in the economy reads the
course it lays, so a game under either rules plays as it did; only the line
drawn moves. "Curves joins" below stays as it was measured.

## Considered and left out

Every switch off under the game's rules was read (the gauge's list,
`docs/gauge.txt`, against the parameters a run writes), and those landed since
1 December 2026 weighed:

- `machines.rungs` (15 December): the land machines' ladder, landed with
  `tasks.rungs` and measured beside it. Its own reading of the wheat series
  gives 4, 4, 4 where the design asked 4, 6, 9, and switched on, farm output
  a worker stands still to 1950 and the wage of 2050 is a fifth lower. Not
  weighed for the set yet: a piece of its own.
- `lorry.from_motor` (3 December): under history's book it is never read (the
  book decides when roads are kept and when the trunk roads begin), so in this
  set it would do nothing.
- `canals.climb`, `canals.water` and `railways.climb` (10 December): their
  own page says "neither should be switched on as it stands"
  ([../rules/canals.md](../rules/canals.md), "What a climb costs"). Not
  finished by their author's word.
- `machines.husbandry_bought` (11 December): it has no lift yet.
- `longrun.standin_growth`: a stand-in to be deleted, not a system.
- Matter's switches (`p.era.hand` and the rest): matter's crate, which the
  game does not play.
- The globe's `deep.delta`: it costs land, islands and limestone and makes the
  farmed land rougher in every arm it was measured in (globe.md).
- Switches older than 1 December that are off (`tasks.tending`,
  `tasks.tending_wide`, `prices.exports_ask`, `prices.spoils_unkept`,
  `people.carry_hands`, `towns.mean_hands`, the mines' `adopt_pumps` and
  `adopt_wagonways`, `roads`, `commons`, `carriage`): each was left off on
  purpose when it was measured.
- The landfall start's own (`start.landfall`, `frontier`, `immigration`,
  `mines.glut`): part of a start, not of the rules.

## Adding or taking out a switch

1. Add a line to `SET` (or take one out): the dotted name and value as
   `--set` takes them, a name of one word in the game's words
   ([words.md](words.md)), a line of twelve words at most, a Wikipedia title
   or nothing, and the switch's page. The core's test
   `tests/experimental.rs` checks that each line sets, moves the settled
   island's parameters, keeps to twelve words and names a page that is there.
2. Play it: `isostate-core sweep --seeds gate --families 6 --start
   settled,landfall --end-year 2050 --standing --experimental` (with
   `ISOSTATE_GLOBE_CACHE` pointing at a folder of its own, since its planets
   are not the game's). A switch that makes any run fail comes out.
3. Say it in the table above and in the newest version's part of
   [../WHATS-NEW.md](../WHATS-NEW.md).

A switch moved into the game's rules (`default_params()`) leaves the set in
the same commit: in the set it would then do nothing.

Saves: a game begun under the experimental rules keeps `"experimental": true`
in its save (`save::Switches::experimental`) and is played again under the
set as it is then. A line added or taken out later changes such a game when it
is gone on with, as any change of the rules does, and its card says that the
rules have changed where its orders could not all be given again.

## Where it shows

- **The start page**: Rules, under Start, with its tooltip, and the line
  under it ("8 newer systems on. Not yet through the checks."; 6 until 14 December 2026 with the lowland, 5 on 14 December, then 6 with Rungs, 7 with Ports and 8 with Whole tasks, all on 15 December). The command at
  the page's foot says `--experimental`.
- **The command line**: `--experimental` for the viewer (a new game), and for
  `isostate-core run` and `sweep` (laid on the start, before `--params` and
  every `--set`; a sweep's columns keep their names, so it compares with one
  under the game's rules).
- **A saved game**: the start page's list says "experimental rules" beside
  it, and so does the card of a game gone on with.
- **A new family game's opening card** says "Experimental rules: newer
  systems, not yet through the game's checks."
- **A note typed with N** says "experimental rules" among its settings, and
  its command to make the same planet anew carries `--experimental`.

## Measured on 11 December 2026

The gate's eight areas, both starts, six families, to 2050, under the game's
rules and under the experimental rules:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --out DEFAULT
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --experimental --out EXPERIMENTAL
```

(the second with `ISOSTATE_GLOBE_CACHE` at a folder of its own, where its
eight planets were made in the same sweep).

- **No run failed**: 16 of 16 under each, and none failed its money check.
  The experimental sweep took 962 s on the clock with its eight planets made,
  against 597 s for the game's, on a shared machine.
- **The written check**: the settled island meets 15 of 29 (13 under the
  game's rules: the first railway, 1831 in the mean against 1843, and the
  share of hands on the land in 1850, 0.29 against 0.37, come into their
  bands); landfall meets 15 of 25 (14). **The colony's check**: 13 of 24
  (15): the towns' share in 1850 over 1750, the real wage's growth while land
  feeds it, and the years of hunger from 1770 to 1900 (0.1 a run) leave their
  bands, and the years of hunger after 1900 come in.
- **What moves most**, the mean of the eight areas, the game's rules then the
  experimental:

| | settled | landfall |
|---|---|---|
| people in 1900 | 391,000 → 450,000 | 552,000 → 709,000 |
| people in 2050 | 532,000 → 495,000 | 1,662,000 → 1,587,000 |
| real wage in 1850 over 1750 | 2.29 → 3.24 | 0.90 → 1.19 |
| real wage in 1950 over 1750 | 4.42 → 7.31 | 0.99 → 1.40 |
| real wage in 2050 over 1750 | 7.31 → 9.05 | 0.98 → 1.28 |
| output a head in 2050 over 1750 | 6.14 → 7.31 | 0.93 → 1.12 |
| railway km in 1900 | 1,281 → 1,594 | 1,203 → 1,403 |
| towns in 2050 | 11.8 → 14.1 | 14.5 → 11.0 |
| road's share of freight, 1960 | 0.08 → 0.25 | |
| lorries' share of carting, 1920 | | 0.01 → 0.21 |

The spread between the areas narrows under the experimental rules: people in
1900 on the settled island run 315,000 to 515,000 (202,000 to 485,000), and
at landfall 408,000 to 960,000 (148,000 to 730,000). The lowland gives every
area more level land near the sea, and history's years abroad bring the
railway, the motor and offices to the colony sooner. Nothing was tuned: this
is what the five systems do together.

## Curves joins, 11 December 2026

The railway's least radius (`ways.rail_radius`,
[../rules/rail-course.md](../rules/rail-course.md)) joined the set as its
sixth line the same day. Nothing in the economy reads the course it lays, so
with it the sweep above gives the same facts to the last digit: the written
check meets 15 of 29 settled and 15 of 25 at landfall, the colony's check 13
of 24, and all 16 runs to 2050 finish. What it moves is the rail log. The
gate's eight areas, both starts, to 2050 under the experimental rules,
without Curves and then with it (`run --experimental`, with a parameters file
setting `rail_radius = false` for the first), summed over the eight areas and
measured as on the railway's page:

| | settled 1900 | settled 2050 | landfall 1900 | landfall 2050 |
|---|---|---|---|---|
| km of line | 18,171 → 15,483 | 23,913 → 20,298 | 15,727 → 13,543 | 26,463 → 22,550 |
| km coiling | 801.6 → 2.8 | 1,094.3 → 4.2 | 646.1 → 3.0 | 1,242.3 → 4.9 |
| km in tunnel | 1,679 → 1,841 | 2,170 → 2,386 | 1,475 → 1,595 | 2,532 → 2,778 |
| km on viaducts | 160 → 204 | 263 → 327 | 115 → 154 | 248 → 322 |
| links laid straight or not found | 1,503 → 1,739 of 6,637 | 1,974 → 2,322 of 8,757 | 1,429 → 1,630 of 5,808 | 2,412 → 2,795 of 9,867 |

On the experimental planet the coils go as they do on the game's (99.5 to
99.7 per cent of their length), and the price is of the same kind in other
proportions: fewer links are laid straight than on the game's planet (3.5 to
4.0 more in a hundred, against 6.6 to 7.4), but the viaducts grow more (1.24
to 1.34 times, against 1.10 to 1.16 at the same years), on a planet with far fewer of them to
begin with.

## Rungs joins, 15 December 2026

The machines' ladders (`tasks.rungs`, [../rules/tasks.md](../rules/tasks.md),
"Rungs") joined the set as its sixth line, after Causes. Each machine for
tasks then gets better in a town only as that town learns its generations,
read from history (docs/designs/ladders.md), where the game grows one quality
for the whole region by a yearly pace up to a cap. It is the rule that a
maturing switch is played in the set before it is the game's: it passed the
standing check 12 of 12 on both starts when it landed, behind Causes and
Abroad, and the set already has both.

**How it leans on the others.** It is refused without `tree.causes`: each rung
is an idea discovered by its causes, with its parents and history's year. With
`abroad.ideas` the rungs come by sea in history's years, which is how every one
of them arrives in the gate's areas. Without it the settled island finds a
machine for tasks no sooner than 1950 (its facts with the rungs and without are
the same to the digit until then), and a rung is drawn by the one chance once
its parents are known. Acts, Reviews and Curves do not touch it.

**Measured.** The gate's eight areas, both starts, six families, to 2050, the
experimental rules with the line and with it set off, each with Abroad on and
off:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --experimental --set tasks.rungs=false,true --set abroad.ideas=true,false --out DIR
```

64 runs, none failed. With Abroad on, as the set has it, the mean of the
eight areas, without the line and then with it:

| | settled | landfall |
|---|---|---|
| standing check, with against without | 12 of 12 inside | 12 of 12 inside |
| written check | 13 → 14 of 29 | 13 → 14 of 25 |
| the colony's 24 | | 11 → 12 |
| real wage in 1900 over 1750 (chained) | 6.47 → 7.07 | 3.71 → 3.77 |
| real wage in 1950 over 1750 | 16.50 → 15.97 | 8.57 → 8.19 |
| real wage in 2050 over 1750 | 22.89 → 22.74 | 11.10 → 11.16 |
| output a head in 1950 over 1750 | 6.44 → 5.83 | 1.44 → 1.27 |
| people in 2050 | 493,000 → 499,000 | 1,623,000 → 1,478,000 |
| processor time, eight runs | 1,069 → 1,046 s | 1,077 → 988 s |

The written check gains "a town's prices over its city's, greatest,
1750-1900" on the settled island, and "years with hunger, 1901-2050" at
landfall (0.1 a run to none), which is also the colony's row it gains. The
cost is the middle of the century: a machine's quality no longer runs up to
its cap by a yearly pace but climbs as its generations come, and the electric
drive's ladder ends at 3.2 where the pace took it to 8 by 1970, so output a
head in 1950 is a tenth lower and the wage of 1950 three to four per cent
lower; by 2050 the wage is where it was. Landfall has 9 per cent fewer people
in 2050. Nothing was tuned. It goes in: the game's own rules and hashes do not
move, and the ladders are the rule the game is meant to come to.

## Whole tasks joins, 15 December 2026

Machines that take a whole task (`tasks.whole`, [../rules/tasks.md](../rules/tasks.md),
"Whole tasks") joined the set as its eighth line, after Ports. As hauling
machines take a part of a place's hauling, the tending and judging that served
it go with them, each hand freed charged to the hauling machines at the price
of the hauling it served. Only the collieries have a `theta` (tend 0.81, judge
0.51, read from Britain's pits after 1950); every other place's is 0. It is in
because, measured when it landed, it harms no check on either start under the
game's rules or these, it costs no processor time, and it is the general form
that later places' `theta` will need. It is refused without `tasks.enabled`,
which the game's rules have on; it leans on no other line of the set.

**Measured.** The gate's eight areas, both starts, six families, to 2050, the
experimental rules with the line and with it set off:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --experimental --set tasks.whole=false,true --out DIR
```

32 runs, none failed, and every fact the same to the digit as the arm the
switch's own piece measured. The mean of the eight areas, without the line
and then with it:

| | settled | landfall |
|---|---|---|
| standing check, with against without | 12 of 12 inside | 12 of 12 inside |
| written check | 16 → 16 of 29 | 16 → 16 of 25 |
| the colony's 24 | | 12 → 12 |
| coal a colliery hand, 1983 over 1950 (`examples/coal_hand.rs`) | 0.84 → 0.82 | 0.71 → 0.73 |
| collieries' share of hands, 2050 | 0.085 → 0.080 | 0.094 → 0.092 |
| real wage in 2050 over 1750 (chained) | 20.51 → 20.34 | 10.28 → 10.10 |
| people in 2050 | 489,000 → 489,000 | 1,542,000 → 1,544,000 |
| processor time, eight runs | 1,244 → 1,249 s | 1,292 → 1,269 s |

Under these rules the collieries read their own line of tasks, which has less
tending and judging to free than the line they share with the woods under the
game's rules, so the switch does less here: the hands an hour of the
collieries' work fall from 1950 to 1983 to 0.86 of 1950's on the settled
island with it, against 0.89 without. Coal a colliery hand still stands still
or falls after 1950, where Britain's nearly doubled by 1983, and the island's
pits barely close; that is an open finding for the backlog, not a fault of
this line. Nothing was tuned.
