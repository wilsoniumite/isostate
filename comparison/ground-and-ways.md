# Ground and ways: the old game beside the new

Read, not run. "By my pencil" marks a sum I did by hand from the new draft's own numbers; it can be off by half. A *hand-month* is 22 days of one labourer, about 200 hours. *The finder* is the piece of program that looks for a line for a road or railway.

**In short.** The new draft has the better plan: one line looked for from end to end, one bill, one book of the ground with exact outlines. Most of what went wrong with the old railways cannot happen in it. It lacks what the old game learned late: real prices to hold itself against, a stop on needless surveys, and small test landscapes. Lift those three first. Two old faults are back: works and roads can lie across each other, and tall viaducts are far too cheap.

## 1. Lift these numbers first

The old branches `rail-true` and `steep-2` read what real works cost and turned it into hands. The new prices follow from physics and memory, and nobody has held them against anything.

| | History, as the old game read it | New draft, by my pencil |
|---|---|---|
| A cubic metre of earth, dug and placed | 3.9 hours (Gillespie 1847, Vose 1857) | 4 hours. Right |
| A metre of double-track tunnel | 4,100 hours (middle of six, 1835 to 1875) | about 1,100 |
| A metre of viaduct, 30 m high | 5,200 hours (four English ones) | about 800, brick |
| The same, 80 m high | 30,000 hours (shape from seven, up to 78 m) | about 3,500 brick, 1,000 timber |
| A bridge over a river 25 m wide | 1,950 hand-months (a fit to nine, 1756 to 1814) | about 50 |
| A year's upkeep, a kilometre of railway | 53 hand-months (Britain, 1860 to 1880) | about 6 |

If this holds, the viaduct you said the base game should not build comes back: 80 m of height would cost no more than a tunnel, where in history the tunnel wins from about 26 m. And great rivers would be bridged at once, where a ferry should serve for a century.

Do not pick factors to close the gap. Print both columns side by side, and look for what is missing: foundations in water, floods, scaffolding, pumps. Two causes I can already see:

- **The cheapest to build is taken, not the cheapest to own.** A wooden pier is chosen for its price and then said to last 200 years, like a brick one (`cost/src/bill.rs`, line 49). The old design warned of exactly this. For retaining walls the new code does it right.
- **A timber bridge costs the same at any height or depth.** The program looks for a part called "pier", and this bridge has "trestles".

## 2. Would the new finder have avoided the old troubles?

| What went wrong | What the old game learned | The new finder |
|---|---|---|
| Railways on giant viaducts | Nobody paid for them. Once promoters did, lines found the passes | Avoided by rule, not yet by price (above) |
| A viaduct that ended 884 m above its town | Its last point was charged one metre of works | Cannot happen: both ends stand on their ground |
| Lines knotted to lose height, 2,301 km of it on eight planets | A least radius brought it to 25 km, and the search took a third of the time | Avoided, I think: sharp turns are refused, no place is passed twice |
| Canals with 3 to 7 locks a km; England has half a one | A lock must cost some 730 m of level canal, and water must keep its level through small rises | Better: boats pay for each lock, the top needs a stream or lake. But see below |
| Roads over one river four times | The old finder never knew of bridges | Better: crossings are priced while it looks |
| The first track over a hill made the hill free | Every load pays the climb, on any surface | Right from the start |
| Roads through works | In 1950, 8,322 of 16,431 works had a road through their squares | **Not avoided** |

**Roads and works.** Only rails, canals and motorways hold their ground in the new book. Any other road is just so many square metres of a tract, so a new works can be staked out right across the high road and nobody notices. The other way round, the track worn to each new works, and the roads of the first day, are looked for by a rule that gives all ground one price, yards and houses included (`building/src/joins.rs`, line 146). I would give every made road an outline, and let whoever builds across one pay for its new course.

**A yard between two steps.** The finder asks what ground costs only at the two ends of each step, and a step can be 280 m for a railway. So it can hop over a yard unseen. The next stage usually does see it, and gives up: "no line", though a few metres to the side would do.

**Canals.** Nobody digs the canal's own bed. Its bill says the digging "belongs to the ground", and the ground sees a level line and digs nothing: some 16 to 22 cubic metres a metre, most of what a canal is. A lock costs about a quarter of what Jessop paid in the 1790s. The two faults hide each other. Mend only the bed, and locks become cheap beside it and the endless flights return. Since 28 December 2026 the bed is dug, and the first canal that a company laid by itself had 29 locks on 49 km, 0.6 to the kilometre; the lock costs what it did.

## 3. How long a line takes

| Old game, for one piece of 2 km | Time |
|---|---|
| A usual road piece | about 1 ms |
| A turnpike piece, mean of two of the worst years | 12 and 21 ms |
| The worst single piece, across a deep valley | 0.84 s |

The new draft says "some milliseconds, a long railway some tens". Nobody has timed it. By my pencil it is 40 to 150 ms for 10 km of road and 0.1 to 0.4 s for 60 km of railway. That is good for what it does, but it is asked too often: every town, every year, up to two lines with all their stops, and a lane. With 400 towns that is some 1,500 searches a year, one or two minutes of work, where a whole year should pass in three seconds.

The old game fell into this hole too. On one planet 38,157 pieces were surveyed to lay 913, mostly because the money was looked for afterwards. What I would do:

1. **Look in the purse first.** The new company asks for coin only after the survey.
2. **Tell the finder the most a line may cost**, and let it stop there.
3. **Let a survey take a summer** (my own idea). Asked in May, answered in September. Then a season's surveys run side by side on every core, and no day waits for one.

## 4. Small landscapes that show quickly whether it works

The old finder had twelve small tests on made-up ground. They are smoke tests in your sense: they say nothing about any economy, and each takes a blink. I would write these for the new one before any region is made, and print the time beside each:

1. Flat ground: a straight line that costs its length.
2. A slope followed along its contour: no earth moved.
3. A hill 150 m high: the quiet road goes round, the busy one over.
4. A slope of 1 in 4: a cart road winds and never climbs more than 1 in 7.
5. A slope twice too steep for a train: no bend too tight, no place passed twice.
6. A lake in the way: round it, and a railway without coiling.
7. A river winding three times across the line: one bridge.
8. The same line looked for again on its own bed: no earth.
9. An old road 250 m aside: followed when it runs along, crossed when it runs across.
10. A canal over a small rise: cut through on one level.
11. *New:* one yard in the middle: a line that goes round it.
12. *New:* a town on a hill: the line ends at its door.

## 5. The ground itself

**The new way is better, and I would not go back.** The old book gave every works its squares of 125 m, but the picture hardly read it: of 8,821 works drawn in 1950, only 762 stood on any of their own. The new book has one outline to the centimetre, and everybody asks it.

**One bill: both came to the same idea.** The old game had reached only the railway's earth, viaducts and tunnels, on a branch never tested. The new one bills everything so.

**Do not lift** the old finder, its squares, its fixed point in every 2 km, or its limits by year on how long a bridge may be.

## 6. Smaller things worth having

- **Tunnel mouths** in three styles by year, ready drawn: `portal.rs` on `asset-portals`.
- **Digging does not get worse with size,** and what landowner and opener take in each trade: `docs/designs/coal.md` on `coal-dear`.
- **Rope inclines, cliff railways, canal lifts:** a sourced list for the content stage, in `docs/designs/steep.md` on `ground-page`. The new draft has a crane for quays and nothing for roads or rails.

## What I could not see

Nothing of the new draft has run, so none of its prices or times here is measured. `bill-rail`, `built-matter` and the end of `rail-true` were never tested: their code is a sketch, their sources are not. Some of those sources were read only in summaries, and the old pages say which.
