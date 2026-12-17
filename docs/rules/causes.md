# Ideas by their causes: step 4, stage 1

The first stage of step 4 of the order toward a stable core (docs/BACKLOG.md,
"Knowledge and the clock"): the years before which an idea could not be found
go, every machine for tasks is found as an idea, one chance finds them all,
and the years abroad are history's. The switch is `tree.causes`, fixed at the
start of a run, **off** under the game's rules: born asleep, so that the
game's golden hashes do not move. Built on 10 December 2026.

## What is so with it off (the game today)

- **Twenty-two floors.** Nine ideas of `data/content.toml` (offices and the
  steel frame 1901, managed woodland 1895, care 1908, the motor vehicle 1905,
  the moving line 1908, the automatic machine 1952, the industrial robot 1978,
  the line that runs itself 2030) and all thirteen machines of
  `data/tasks.toml` (1901 to 2030) cannot be found before a year
  (`found_after`). Most were set so that the island's thresholds had long run
  out by the floor, which then decides the year: a date in another dress.
- **Machines found by thresholds of their own.** Eight of the thirteen
  machines (the hoist, the electric drive, the tractor, the cutter, the
  combine, office machines, office computing, models) are found at the year's
  turn once the island has made so much of a good, with no draw; the other
  five wait on an idea of the tree.
- **Several chances.** The tree's ideas are found by `discovery_rate * p^4 /
  (1 + p^4)`, p the least over the idea's goods of made over needed: a chance
  that is never quite nothing below the thresholds, and only half the rate at
  them. The canal has its own survey, a fifth copy of the same sum. The ideas'
  plate and the inspector each had a copy too.
- **Abroad's table is partly the game's own.** `data/abroad.toml` takes the
  content's `target` where there is one, but never before a floor (the hoist's
  history year 1850 is written 1901), and the median of the game's own islands
  for seven ideas. A machine comes by sea `abroad.lag` (5) years after abroad
  has it (`abroad::use_comes`).

## What the switch does

1. **The floors are not laid.** Under the switch the overlay's `found_after`
   is left out as the tree is laid (`tree::lay_all`), so `Content::tech_after`
   is nought for every idea, whatever the content or a world wrote; and a
   machine's own `found_after` and thresholds are not read as the table of
   tasks is read (`tasks::table_from`). Every reader of a floor (the find,
   the sea, the ideas' plate, the inspector, the atlas) then sees none, with
   no branch of its own. No parent was added in their place.
2. **Every machine waits on an idea.** The eight machines with no idea of
   their own each wait on an idea of the same name, which the switch lays
   (`causes = true` on the entry in `data/content.toml`, as an idea of
   medicine is laid only while the people are played). Each carries the
   thresholds its machine had, as they stood, the office machines' three read
   a head (`per_head = true`, `Content::tech_per_head`). A machine is found at
   the year's turn after its idea and the machines it `needs`, and on nothing
   else: no draw, no thresholds, no floor, no lag by sea.
3. **One chance with a hard gate** (`tech::chance`): no chance at all until
   every threshold is met, then `discovery_rate`, 0.18 a year, so the mean wait
   is 5.6 years and the median about 4. Off, it is the old sum to the bit.
   Every finding and every reader of the chance calls it.
4. **History's table abroad.** The content's table of years abroad is
   `data/abroad_history.toml`: the year each idea was first used anywhere,
   each line with the event and a work that settles it, written before any
   island was played under the switch. It has no line for a machine apart from
   its idea. A world's own table (`abroad.file`) still wins. On 11 December
   2026 every year was checked against sources read on the web: of 54 lines,
   15 are confirmed, 32 corrected (25 years moved, 8 of them by more than ten)
   and 7 not checked against a source read, which those lines say. Seven
   lines marked "held" name an earlier use elsewhere that is not taken,
   because it differs from what the content's story describes or has no year
   on record (the coke furnace's Song China, Jingdezhen's divided pottery,
   Bologna's silk mills).
5. **In contact, nothing before the world.** While ideas come by sea
   (`abroad.ideas`, on at landfall), the island finds no idea of the table
   before the world's year for it (`tech::sought_from`): what is possible is
   capped by what has been discovered. An idea the table lacks is the
   island's own, with no cap. The island alone (ideas by sea off, the settled
   start today) finds everything itself, as before, on the one chance.
6. **The canal is an idea** (`canal`, laid by the switch, sought while
   `canals.enabled`). Its thresholds are those its survey waited on (coal 3
   million; stone 3 million times the tree's `canal_stone`, 0.35). Its year
   abroad is written 1600, the table's first year, for the first pound lock,
   on China's Grand Canal in 984 (the Canal du Midi's 1681 until the check of
   11 December; either way abroad knows it in full by 1750). `canals::knowledge` reads its find,
   year and town, in place of the survey; what a town knows of the canal still
   spreads by the canal's own rule (a town taught by its canal), and the
   canal's prices are untouched.
7. **Own draws.** Under the switch every idea draws its numbers from a stream
   of its own (`rng::idea_stream`), so that no find moves another's draws.

Also gone with this stage, outright and for both settings: a good that begins
on a year (`Begins::Year`). Nothing in the content or the worlds said it; a
good begins with its idea.

What is not done here, and is the later stages': readiness a head on one base
per good and thresholds read from Britain (stage 2; the thresholds the
switch's ideas carry are today's, set on the game's own islands); machines by
generations (stage 3); the tram as an idea (stage 2); the floors' lines
deleted from the data, and the old chance, `abroad.lag`, `use_comes`, the
canal's survey and its two numbers deleted from the code (the move, when the
switch is turned on for good); ideas by sea shown on the settled start's page.

## Measured (10 December 2026)

The gate's eight islands (6, 7, 11, 12, 13, 21, 22, 23), both starts, six
families, to 2050, under the game's rules with the switch off and on:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --out OFF
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --set tree.causes=true --out ON --compare OFF
```

**Off is the game to the digit**: against the commit it was built on, 0 of
4,838 facts differ on the settled island and 0 of 4,846 at landfall, and the
golden hashes hold.

**On, the years found** (the median island; history's year is the table's,
a ruler and never a target):

| | settled, alone | landfall, by sea |
|---|---|---|
| ideas and machines found, median of each one's lateness against history | +39 years (off: +26) | +9 years (off: +19) |
| more than ten years after history, of 59 (off: of 50) | 54 (off 43) | 7 (off 40) |
| more than ten years before history | 2 (models, 1998 to 2000) | none |
| finds in the old floor year, both starts | 2 of 198, 1.0 per cent (off: 35 of 210, 16.7) | |

- **At landfall the floors no longer decide anything.** Every idea comes by
  sea within about ten years of history's year: offices 1890 (floor 1901,
  history 1880), the steel frame 1894, care 1869, the motor vehicle 1896,
  managed woodland 1802 (its floor was 1895), the canal 1751. The machines
  come with their ideas: the hoist 1768, the combine 1844, office machines
  1885, the cutter 1898, the electric drive 1900, the tractor 1903, office
  computing 1961, models 2026. Off, the floor was the year on most islands
  for several of them: office computing came in 1960 on seven islands of
  eight, models in 2022 on seven, office machines in 1901 on four. On, two
  finds in all fell in a floor year, the electric drive in 1901 on two
  islands, which by sea is chance.
- **The settled island, alone, finds later than it did**, by a median of about
  13 years over the ideas. The hard gate gives no chance below the thresholds,
  where the old sum gave a little, and the thresholds are today's, read on the
  game's own islands under the old chance: stage 2 reads every threshold again
  from Britain, and nothing here was tuned. The machines that were found on
  thresholds with no draw now wait about five years more for their idea's
  draw, and the ones on oil much more, since oil from coal is found later and
  its works are built later still: the tractor 1991 (off 1943), the motor
  vehicle and the lorry 1997 (1956), the combine 2013 (1956), each never on
  four islands of eight. Models, whose thresholds are a head of electrical
  goods, come in 1998, ahead of the world, which an island alone may do.
- **Facts that move**: nearly all, as the start of every idea moves (settled
  4,277 of 4,790, 8 of them past the spread of seeds; landfall 4,340 of 4,845,
  145 past it). At landfall the starred ones are the machines' years and
  shares and what follows from them (the land's machines and minders, carting
  by lorry, care's spending and hands, offices' share of services).
- **The standing check**: the settled island's written check 13 of 29 met off
  and 11 on (the second town's share of the first's and the land's share of
  hands in 1900 leave their bands by a hair: 0.65 against a top of 0.65, 0.300
  against 0.300; output a head in 1900 over 1750 comes into its band, 3.19);
  landfall's 13 of 25 off and 15 on (the wage in grain round 1800 and 1900
  come into their bands, 1.16 and 3.02, and no year of hunger on any island;
  the least cost of living to 1900 leaves its band, 0.70 against 0.70); the
  colony's check 15 of 24 off and on (no years of hunger in, the cost of
  living and towns over the settled island's out). No run failed.
- **Islands 1 to 8**, on `main` of the same evening (heights in metres on in
  the game), `--seeds 1-8 --start settled,landfall --end-year 2050 --standing
  --set tree.causes=false,true`, 32 runs, none failed: the settled island's
  written check 13 of 29 off and 11 on (people in 2050 over 1900, 1.52 to
  1.20, and railway in 1900, 3.83 to 4.15 km a thousand, leave their bands);
  landfall's 14 of 25 both (the linked wage in 1900 over 1750 out, 3.01 to
  3.29; the wage in grain round 1900 in, 4.34 to 3.34); the colony's check 15
  of 24 off and 14 on, the one row moved being the real wage's growth while
  land feeds it, 1750 to 1850, 0.43 to 0.50 a year against a top of 0.50.

## Measured again with history's years checked (11 December 2026)

The table read against sources (point 4 above), the switch on, the gate's
eight areas of the globe, both starts, to 2050, before and after:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --set tree.causes=true --out AFTER --compare BEFORE
```

- **The settled island alone does not read the table**: 0 of 4,820 facts
  differ. Its lateness against history moves by the ruler alone, a median
  of +40 years to +44 (54 of 59 more than ten years late both times).
- **At landfall the finds follow the new years**: the median lateness is
  +9 years before and +8.5 after. More than ten years late: 3 of 59 before,
  10 after. Six of the ten are ideas whose year is now before 1750, found in
  1751, the first year the colony may; read no earlier than 1750, the count
  is 4 (the tractor, the cutter, office machines and the lorry, each +10.5).
  The median colony now gets its first railway in 1835 (1850 before), farm
  machinery in 1819 (1849), the engine works in 1751 (1781) and the rolling
  mill in 1825 (1790). Its real wage in 1850 is 1.72 times 1750's (1.45),
  and it has 584,000 people in 1900 (492,000).
- **The checks**: no run failed. The settled island's written check meets
  12 of 29 both times, landfall's 14 then 15 of 25, and the colony's check
  14 then 12 of 24 (people in 1900, the towns' share in 1850 over 1750 and
  the real wage's growth to 1850 leave their bands; years of hunger come in).

## The rungs' ideas (step 4, stage 3)

Under `tasks.rungs` ([tasks.md](tasks.md), "Rungs"; refused without this
switch) 31 more ideas are laid (`rungs = true` in `data/content.toml`), 29 of them a
later generation of a machine for tasks and two the first ideas of the pit's own machines, with history's year of first use in
`data/abroad_history.toml` and its parents (`needs`, `Content::tech_needs`),
all from [docs/designs/ladders.md](../designs/ladders.md). Their first rungs are
the machines' own ideas above. By machine, each with its parents:

- the electric drive: unit drive (electrical works), the fork-lift and the
  pallet (the motor vehicle), variable-speed drives (the electric drive);
- the tractor: rubber tyres and the power take-off (the lorry on pneumatic
  tyres), the three-point hitch (the tractor), the large four-wheel-drive
  tractor (the diesel lorry), steering by satellite (the computer on the desk);
- the cutter: the face conveyor (the cutter), the power loader (the cutter and
  the face conveyor), powered roof supports (the power loader);
- the combine: the self-propelled combine (the tractor), the corn head and the
  pipeline milker, and the rotary combine (both the self-propelled combine);
- office machines: punched cards (electrical works), the electric typewriter
  (unit drive);
- office computing: the computer on the desk (office computing), the web (the
  computer on the desk), computing by the hour (the web);
- models: models that reason (models);
- the moving line: the lean line (the moving line);
- the automatic machine: computer numerical control (the automatic machine and
  office computing), the flexible cell (computer numerical control and the
  industrial robot);
- the robot: the cheaper, faster arm (the industrial robot), the arm beside
  people (the cheaper arm);
- the lorry: the lorry on pneumatic tyres and the diesel lorry (the motor
  vehicle), the heavy articulated lorry (the diesel lorry), the container (the
  motor vehicle), lorries routed by computer (the articulated lorry and the
  computer on the desk);
- the pit's own machines ([docs/designs/pit-machines.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/pit-machines.md),
  "The new uses"), each the first idea and the one rung of a use laid only under
  the switch: locomotives and belts below ground, `pit_haulage`, 1912 (the face
  conveyor and the motor vehicle), and the pit run from one room, `pit_minding`,
  1976 (office computing).

Where the page names no parent the rung's parent is its own machine's idea
(five rungs). An idea with parents is found on the island only once every
parent is known there, by the one chance at a progress of 1 where it has no
goods to wait on (none of the rungs has until stage 2); by sea it comes in
history's year whatever its parents.

