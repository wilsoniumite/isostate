# Speed: what the old game measured, and what it says about the new one

For Stella. Figures of the old game were measured. Figures of the new one are my reckoning from its code, because nothing in it has run yet. Take them as "large" and "small", not as forecasts.

## In short

- A late year of the old game took 5 to 10 seconds of work, and 9 to 13 once the market was reworked. The bar of six seconds was never shown to be met.
- The new game asks for more. It is reckoned for 400 towns, where the old one had 30 to 70, and it lives by the day, where the old one lived by the month.
- I expect the first late year that runs to take **15 to 45 seconds** on eight processors. The aim is three.
- That is no reason to doubt the design. It is easier to make fast than the old one was, since almost everything in it can be worked on side by side. But four things should change before more is built on them, and today each costs hours or a day.

## What the old game measured

*Seconds of work* means what one processor would need alone. The clock shows less when several share the work, and more when the computer is busy.

| Planet 7 | People | Works | Towns | Seconds of work a year |
|---|---|---|---|---|
| 1760 | 1.0 M | 2,900 | 9 | 1.1 |
| 1900 | 3.8 M | 10,700 | 24 | 4.9 |
| 1950 | 5.4 M | 11,500 | 31 | 4.9 |
| 2000 | 5.7 M | 14,100 | 38 | 6.3 (slowest, 2047: 9.9) |
| 1951, market reworked | | 25,300 | | 12.2, then 9.2 after a day of cuts |

- **Where it went:** the market's month 55 to 68%, roads and carting 12 to 30%, founding and closing works 10 to 13%, the land 6 to 9%.
- **Memory:** about 1.2 GB for the economy in 1900 and 1.8 in 2000. The whole program took 4 to 14 GB, and copies of the game made most of the peaks that were traced.
- **A saved game:** 195 MB on the disc in 1900, 398 in 2000.

**What helped**
- *Weighing only what could pay.* Founding works fell from 1.70 to 0.15 seconds a year, with the same result.
- *Asking once.* Little repeats from month to month, but much repeats within one. Six such cuts saved a quarter.
- *Looking only nearby.* Every road was tried against every canal: 22 seconds. Trying only neighbours: 0.03.
- *Packing saves lightly.* 16.9 seconds became 2.6, for a file a sixth larger.

**What did not**
- *Sharing the old month among sixteen threads* (workers inside the program) gave only a tenth to a fifth at first.
- *Finding prices by going round again and again* never came to rest, and a year took 13 to 64 seconds. Going through once was calmer and quicker. The new market already does that.
- *Keeping last year's routes.* One road in a hundred changed, and with it a fifth of all distances.

## The new design beside it

For a grown region: 400 towns, 30,000 groups of people, 10,000 works, 60,000 tracts.

| Choice | Why it costs | Seconds a year, by the clock |
|---|---|---|
| One hand writes the books | Some 14,000 to 36,000 wages fall due each day, and about 40,000 meals, runs and loads are entered, one after another | 5 to 14 |
| What every good costs in every town, each week | A thousand recipes gone through, 20,800 times a year | 3 to 9 |
| Every town's markets, each week | 24,000 stalls a day; the old game held about 240,000 in a whole year | 3 to 5 |
| Each day a round | Whole lists gone through 365 times: every purse and store ever opened, every way, every larder | 1.5 to 4 |
| Routes from all to all | 400 towns look six times a year, for goods and for travellers. One search took the old game about 5 thousandths of a second | 1 to 4 |
| The land lives by the day | 22 million tract-days a year | 1 to 3 |
| A copy of land, ways and board each month, the state kept each year | A quarter of a gigabyte late in a game; the old one needed 0.10 to 0.16 seconds for as much | 1 to 3 |

**The five coin histories** come on top. With the region left alone that is six more whole regions beside the game. The old game kept two, and late in a game they took 2 to 3 GB each. Six would not fit into most computers, and would lag far behind.

## Four changes to make now

1. **Keep the books town by town, for real** (about a day). Wages, meals, runs and market sales stay inside one town, so all towns can be written at once, and only what crosses between towns goes one after another. The design promises this, but only the markets do it so far. Whole numbers make it safe: they add up the same in any order. It takes most of the first row away.
2. **Let what is over leave the lists** (a day). In 1951, 92% of the old game's works were closed, and every one was still carried along: by 2000 that was 508 MB, for 564,000 works of which 27,000 stood. The new tables say "rows are added and never removed", for groups, works, firms, projects, purses and stores, and they are gone through daily and copied monthly. Promises already give their place back after a hundred days. Do the same everywhere, and leave the story to the record.
3. **Look for routes only to towns one deals with** (a day). Merchants keep an eye on sixteen towns, yet every route to all 400 is searched and stored with every road on it. Keep the full way for the nearest forty or so, and for the rest only what it costs. Search again once a year, or when a way nearby changes. This also takes away most of what a kept year weighs.
4. **Share what never changes** (a day). A tract's outline and climate, and a road's line, are copied every month although they stay as they are. Put them where all copies point to the same one. And let the record read the month where it stands, so that a copy is made only when the picture wants one.

**Three dials cost minutes:** what goods cost, by the month and not by the week; the land, a seventh of the tracts each day with a week's weather; one coin history at first, and more only while the game rests.

Together I would expect about 6 to 14 seconds. The rest has to be found by measuring, and the markets are then the largest piece. **One question for you:** does a grown region need 400 towns? Nothing else moves the speed as much.

## Take over as it is

- **A memory store for each thread** (`heaps.rs`, 234 lines). On Windows all threads queue for memory at one counter. Twelve islands played side by side took twice as long each for that reason alone, and the new game asks for memory far more often.
- **Which thread goes first.** With the simulation ranked below other programs, a year of 8 seconds took 135 on a busy computer. The window belongs one step above normal, the world at normal. The new game ranks nothing, and starts about twenty threads on eight processors.
- **The stopwatch.** Seconds of work for every step of a year, written as a table. Every cut above was found with it. The new world is forbidden to look at a clock, so `game` has to hand it one.

## The same history on every computer

The old game parted twice.
- First, each system rounds powers and logarithms its own way. After five years one island had 137,329 people on a new Mac, 137,333 with the same app's Intel program, and 137,397 on Linux. A maths library inside the program cured it, and the new game has it from the start.
- Later, the Intel program run on a new Mac through Apple's translator gave another history now and then, on the very same machine. On a real Intel Mac it never did. The cause was not found. So: build both Mac programs, and never trust a check made through the translator.

## Where to begin

1. Get it running, with the stopwatch and the memory store in from the first day.
2. Make the four changes. Nothing is tuned yet, so nothing is lost if histories move.
3. Two smoke tests only: a year on one thread and on eight must be the same game, and so must a year kept, fetched and played on.
4. Measure 1750, 1850 and 1950. Then cut whatever is largest.

*The old figures stand in `docs/designs/speed.md`, `memory.md` and `saves.md`, and in `month-speed.md` and `month-threads.md` on the branch `month-less-work-2`, which was never merged.*
