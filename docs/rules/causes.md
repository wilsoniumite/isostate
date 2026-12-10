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
   its idea. A world's own table (`abroad.file`) still wins.
5. **In contact, nothing before the world.** While ideas come by sea
   (`abroad.ideas`, on at landfall), the island finds no idea of the table
   before the world's year for it (`tech::sought_from`): what is possible is
   capped by what has been discovered. An idea the table lacks is the
   island's own, with no cap. The island alone (ideas by sea off, the settled
   start today) finds everything itself, as before, on the one chance.
6. **The canal is an idea** (`canal`, laid by the switch, sought while
   `canals.enabled`). Its thresholds are those its survey waited on (coal 3
   million; stone 3 million times the tree's `canal_stone`, 0.35). Its year
   abroad is the Canal du Midi's, 1681. `canals::knowledge` reads its find,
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

## Measured

See the section below, written from the sweeps of 10 December 2026.
