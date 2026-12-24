# Speed: where a year goes, and what to change next

Measured again on 24 December 2026, with ground of their own, one plan for the first day, water and wires, money and true bills in. The first two parts are for Stella, the rest is for builders.

## In short

- **A year of a whole region takes 20 to 30 seconds** on eight threads that nobody disturbs, where it took 32 to 60 the same night. That is 1.2 million people in 26 towns. What happens in it is the same to the last bit.
- **A small region takes 6 to 8 seconds a year** and not 9 to 13. The aim is three, so it is halfway there; a whole region is far from it.
- **Later years no longer get slower and slower.** The tenth year of a whole region took half as long again as the second. Half of that was one thing: whenever a household died out, every street of the region was asked whose houses stood in it.
- **The wait before a game** is 17 to 22 seconds for a whole region, and was 31. (The making of the planet comes before it, the first time.)
- **More than sixteen threads help nobody.** The game now takes no more than that for the world. With 47 a year took a quarter longer whenever something else ran on the computer.
- **What is left** is builders with their tens of thousands of plans, then households, then towns.

## Before and after

Seconds a year on a coarse planet (`--quick --number 7 --before 0`), the same game without and with the cuts of this night. The threads were let go before those of other programs, on a computer on which others were at work: a single year may be off by a fifth.

| Region | Year | Eight threads | One thread |
|---|---|---|---|
| Whole: 26 towns, 1.2 million people | 1750 | 38.5 → **29.2** | 172 → **146** |
| | 1751 | 31.8 → **23.8** | 148 → **109** |
| | 1752 | 54.2 → **23.0** | 170 → **120** |
| | 1759 | 50.2 → **29.5** | |
| Small (`--cut 120,160`): 190,000 people | 1750 | 12.7 → **9.3** | 29.1 → **24.1** |
| | 1752 | 9.0 → **6.7** | 27.6 → **19.8** |
| | 1759 | 10.9 → **8.2** | 28.9 → **22.6** |

All ten years of both regions have the same mark before and after. Three small cuts came after this table (the dead left out of the lists, plans found by their number, the weekday of each good): with them the first three years of the whole region took 22.6, 19.1 and 26.7 seconds on eight threads. The program holds 1.7 GB for the whole region after ten years, 2.2 at the most, and 0.5 for the small one.

---

# For builders

## How to measure

```
iso-run run --quick --number 7 --before 0 --to 1752 --marks --stopwatch
```

It prints what the beginning took, and for each year every step of a day: seconds, how often, how often it asked for memory, each part under its whole. At the end it tells the memory held, how many rows each list has and how many of them still stand, and what a kept year weighs.

- **A new step** is one line: `let _step = watch!("act/people/buying");`. It ends where the name goes out of sight. While nobody measures it costs one look at a flag. `world` reads no clock; `app` hands one in (`base::watch`).
- **`--marks`** is the test for a cut. If a mark differs, the cut changed history.
- **On a busy computer the clock lies**, by three times and more on eight threads, because whoever holds a piece of the work is sent to sleep and all others wait for it. Two ways out:
  - `RAYON_NUM_THREADS=1` with `--work`: the stopwatch then goes by what the thread did, and hardly minds the others.
  - Start the program with a high priority for a minute, old and new one after the other. Only that says how well eight threads share the work.
- **`--apart`** lets the nine parts act one after another, each with all threads. What a part then takes by the clock with 8 and with 40 threads says how long its longest chain is: how much of it one thread has to do by itself.
- **`iso-run view --flight`** does the same for the picture: once round a place, down and up again, with what each part of each picture took.

## Where a year goes now

Whole region, 1751, undisturbed. About 4,000 groups, 900 works, 29,000 tracts, 190,000 promises, and tens of thousands of plans that are not over.

| Step | One thread | before | Eight | before |
|---|---|---|---|---|
| The parts act | 75.9 | 105.7 | 12.2 | 15.8 |
| · building | 31.9 | 54.5 | | |
| · people | 14.4 | 14.2 | | |
| · towns | 13.2 | 18.8 | | |
| · fields | 8.7 | 8.8 | | |
| · works | 4.5 | 5.3 | | |
| · trade | 2.2 | 2.2 | | |
| Markets | 10.3 | 13.5 | 2.6 | 4.2 |
| Night | 6.9 | 7.8 | 2.5 | 2.5 |
| Acts carried out | 5.4 | 9.9 | 2.2 | 5.1 |
| Everybody hears | 5.0 | 4.7 | 1.9 | 1.7 |
| Morning | 3.4 | 4.1 | 1.7 | 1.7 |
| Copying, recording, checking | 2.6 | 2.6 | 0.9 | 1.0 |
| **All** | **109** | **148** | **23.8** | **31.8** |

**Eight threads are four and a half times as quick as one**, and forty are no quicker than sixteen. Two things hold them up. What only one can do comes to about 9 of the 24 seconds: what everybody hears (building 1.6), the night's pages (1.4), what falls due in the morning (1.1), lining up and sorting for the markets, the ground's own acts. And while the parts act, the longest of them is waited for: building by itself takes 7 seconds on eight threads, towns 4, fields 3.

## What was cut on the way here

One commit for each, with its figures. The largest first.

| What was done in vain | |
|---|---|
| Whenever a household passed on what it had, every site and every street of the region was asked whose it was | `land::cells::Near`: who has what, kept beside the tracts |
| Runs in the books one after another, though a run touches one store | `books::run_together` |
| Every project reckoned every day what it needs of everything, to bid for the seventh that is sold today | `project.rs` (`sold`), `Board::weekdays` |
| All that lie behind a finished project moved up, a thousand bytes each | projects in boxes |
| Fifty sums to close in on a return that could not be the least of three | `cost::Hope::earns_or` |
| A large town let its rooms by one hand while the others waited | `towns/src/rooms.rs` |
| A whole road walked to learn whose fields it takes, before a look into the purse | `building/src/links.rs` |
| A new promise held against all that its owner is owed, to see whether it is a second savings book | `books::index::Of::saves` |
| Every stretch of a new lane looked at from end to end, because there is a ferry somewhere | `ways/src/line/search.rs` |
| For each debtor of a bank every street in the region | `Land::houses_of` |
| Whoever wants the living went through the dead, six for each after ten years | `Board::groups_alive`, `projects_alive` |
| Two outlines held against each other side by side before anybody asked whether one lies in the other | `land::shapes::meet` |
| `iso-run` handed each step of a day to the threads and slept until it was done | `World::day` |

## What to change, in this order

**1. Builders: tens of thousands of plans.** Three tenths of all the work. At the end of 1751 there are 35,500 in a whole region: 5,300 wait to begin, 7,700 rise, and 22,400 stand still. Whether it rises or stands still, each looks every day what is sold today, and adds up its bill once or twice a week, again for the loan it asks for. What a plan takes in the next weeks changes only when its stages do: kept with it as two short lists (goods, hours), the bill is one look at the prices for each. *Gives:* by my guess a third of building. Half a day. No history moves. Why two plans in three stand still is another question, and a larger one than speed.

**2. Share out a town's households.** `people` gives each town to one thread, and towns are of very different size. The groups of a town look at one shelf and change what stands beside it (`Town::week_of`), so what they share has to be read once and written after them, in batches as `works` does it. *Gives:* a second or two on eight threads and more on sixteen. A day or two, when nobody else is in `people`.

**3. Let the land grow a seventh each day,** with a week's weather at once. Growing is more than a quarter of `fields`. *Gives:* 2 to 3 seconds of work. Some hours, after `harvests`. Histories move a little, so do it before tuning.

**4. Let what is over leave the lists.** After ten years 28,800 rows for households stand for 4,600, 72,900 for plans for 20,500, and 115,000 for purses for 47,600. Nobody walks through the dead households and plans any more, but the rows are still copied each month, kept each year and written to the disc: 18 MB of a kept year of 164 are the board. After a century it will be ten times that. Promises give their places back (`books::RESTS`); purses, stores and plans could do the same. *Gives:* nothing in 1751, and memory and hitches in a late year. Marks change, because the kept bytes do.

**5. Hearing, posting and the morning with more than one hand.** `building` hears by itself for 1.6 seconds a year: every answer looks up its plan. The nine parts post one after another because they share one board; those that write different pages need not. *Gives:* 2 of the 9 seconds that no thread can help with.

**6. Share what never changes in a copy of the land.** An `Arc` round `Tract::edge`, `Link::line` and `Street::line` writes the same bytes. *Gives:* 0.4 seconds a year, and no hitch of forty thousandths when the month turns.

**Leave alone:** fewer routes (0.4 seconds), costs by the month (3 seconds of work, but nearly evenly shared).

## The beginning

A whole region on eight threads, 17 to 22 seconds. Nothing of it is unseen years; it is this:

| | Seconds | |
|---|---|---|
| Land cut along its streams | 5.6 | mostly one thread: the outlines of the tracts |
| Water ways | 0.4 | |
| Old country drawn | 1.7 | 7 before |
| First day thought out | 7.2 | some forty rounds; 12 before |
| Laid out | 2.7 | 5 before, nearly all of it to learn which ores the old country knew |

Next to go would be the cutting (`land/src/pieces.rs`, `drain.rs`), and the same bill reckoned in each of the forty rounds for things whose price has not moved. A packed copy could bring its ready planets with the region already begun: then there is no wait at all.

## The picture

`iso-run view --flight` over the largest town of June 1750, 1600 by 900, best quality, while others used the same card. Thousandths of a second for a picture:

| | In the middle | One in twenty | Worst |
|---|---|---|---|
| What is to be seen | 0.3 | 1.1 | 4 |
| Names on the map | 1.3 | 2.7 | 4 |
| New land handed to the card | 1.3 | 12 | 27 |
| The card told what to draw | 8.6 | 14 | 18 |
| Drawn | 13 | 26 | 38 |

The names took 3.8 before. **Shadows** were out of all proportion: the pieces in view have half a million triangles, and eighteen million were drawn into the four sheets of shadow. A thing near the eye was put into every sheet that covers it, though each spot of the land asks only the smallest. Now a wider sheet leaves out what a smaller one serves. Five views, dot by dot the same picture:

| Largest town, from | Millions of triangles in the shadows | One picture, thousandths of a second |
|---|---|---|
| 900 m | 6.3 → **4.9** | 5.2 → 4.5 |
| 1,500 m, at dusk | 8.4 → **6.2** | 6.9 → 5.2 |
| 2,500 m | 17.6 → **11.6** | 11.6 → 11.5 |
| 9,000 m | 30.6 → **14.2** | 25.0 → **10.5** |
| 40,000 m | 11.5 → **4.3** | 8.7 → **5.6** |

(The table of the flight above was made before that.) What is left could be halved again by a coarser shape: a tree whose shadow is six dots wide is still the tree that is drawn from afar. **Telling the card** takes too long as well: things are sorted by their shape five times for each picture, once for the eye and once for each of the four sheets of shadow (`draw/src/lists.rs`). The four could be kept while the sun and the land stand still, or be sorted side by side. New land that arrives costs a hitch of a hundredth to a fortieth of a second: it is handed over patch by patch, and a large patch is not cut in two.

A town of 1950 has not been measured: no game begins so late yet.

## Slips seen while measuring

Not mended, because mending them changes history or belongs to somebody else.

- **What a square of ground costs hangs on who asks first** (`ways/src/line/mod.rs`, `Case::price`). Asking at the middle of the square would make it one answer, and the search could then skip all it does in vain.
- **An edit to a recipe, made after another edit of the same morning,** may be reckoned with the old recipe until the evening (`cost/src/page.rs`, `is_for`). Read in the code, not tried.
- **Looking for one lane takes 12 thousandths of a second.** In the first January four thousand of them are looked for on one day, which is a stop of six to ten seconds on eight to sixteen threads and the one thing a player still sees stand still.
