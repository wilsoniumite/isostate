# Speed: where a year goes, and what to change next

Measured on 22 December 2026, on the first draft on the evening it began to run. The first two parts are for Stella, the rest is for builders.

**What was measured is a starving region.** People die in the first year of every run so far, and the books stop in 1751 or 1752 in two of the four regions I used. The figures say what each kind of work costs. They do not yet say what a healthy year costs. Measure again when people eat.

## In short

- **The default region's first year takes 9 seconds on eight threads.** It took 29 to 39 with the program I was given. The history is the same to the last bit.
- **Most of that was one fault:** laying tracks. The half year after it took 315 seconds and takes 11 now. A year in which hardly any road is laid became only a fifth quicker (3.3 to 2.7 seconds in a small region).
- **The aim of three seconds for a grown region is still far.** By today's rates it needs 50 to 90 seconds of work, and eight threads that never rest have 24 to give. So the work itself has to become less, by half at the least.
- **Few towns help, and bring one new trouble.** Costs, routes and probably the number of groups shrink with them. But much of the work is shared out town by town, and ten towns are too few pieces for eight threads.

## Before and after

Seconds a year on a coarse planet (`--quick --number 7 --before 0`), old and new program side by side.

| Region | Year | Eight threads | One thread |
|---|---|---|---|
| Default, 115 towns | 1750 | 38.4 → **9.6** | 73.6 → **39.5** |
| Small (-41.81,-41.11), 23 towns | 1750 | 18.8 → **2.9** | 24.4 → **7.0** |
| | 1751 | 19.7 → **4.3** | 25.7 → **10.4** |
| | 1752, few roads laid | 3.3 → **2.7** | 10.5 → **9.1** |
| 45,-40, 30 towns | 1750 | 36.6 → **3.3** | |
| 48,20, 16 towns | 1750 | 4.9 → **1.7** | 8.2 → **4.5** |

The fingerprint of each of these years is the same before and after, and the same on one, eight and sixteen threads (default region). Memory went up: 985 MB after the default region's first year where it was 793, and 1,441 at the most where it was 1,259. That is the price of giving each thread its own.

---

# For builders

## How to measure

```
iso-run run --quick --number 7 --before 0 --to 1751 --marks --stopwatch
```

It prints for each year every step of a day: seconds, how often, how often it asked for memory, each part under its whole. At the end it tells the memory held, how many rows each list has and how many of them still stand, and what a kept year weighs.

- **A new step** is one line: `let _step = watch!("act/people/buying");`. It ends where the name goes out of sight. While nobody measures it costs one look at a flag. `world` reads no clock; `app` hands one in (`base::watch`).
- **For the work alone** set `RAYON_NUM_THREADS=1`. On several threads a thread that waits does somebody else's work meanwhile, and that counts twice. Top steps are always the clock's time.
- **Compare side by side.** The same program took 29 seconds on a quiet computer and 49 on a busy one. Start the old and the new at the same moment.
- **`--marks`** is the test for a cut. If a mark differs, the cut changed history.

## Where the first year goes now

Default region, 1750. About 6,000 groups, 950 works, 26,400 tracts, 124 towns, 67,000 promises.

| Step | One thread | Eight | |
|---|---|---|---|
| The parts act | 26.2 | 5.1 | |
| · building | 9.9 | | 7.7 of it once: the roads of the old country |
| · people | 5.6 | | |
| · fields | 3.4 | | a third is growing, every tract every day |
| · trade | 2.8 | | houses 1.6, routes 0.8 |
| · towns | 2.1 | | |
| · works | 1.3 | | nearly half is founders looking about |
| Night | 3.9 | 1.2 | what goods cost: 2.4 |
| Markets | 2.6 | 1.0 | |
| Acts carried out | 1.4 | 1.2 | coin and goods 0.8, one after another |
| Everybody hears | 1.3 | 0.5 | |
| Morning | 0.8 | 0.4 | |
| Month's end | 1.3 | 0.5 | copying 0.3, recording 0.6, checking 0.5 |
| **All** | **37.8** | **10.0** | |

**What each thing costs a year, on one thread:** a group 1.0 ms, a works 1.6 ms, a tract 0.15 ms, one town's costs 0.34 ms each week. In the old game a works cost 0.2 ms.

**What does not get quicker with more threads:** about 2.6 of the 9 ordinary seconds. Coin and goods 0.9, building's hearing 0.3, copies 0.3, lining up the market 0.25, promises that fall due 0.2, parting the books for the markets 0.2, sorting 0.25, the rest 0.2.

## A grown region by today's rates

A reckoning, not a measurement: 10,000 works, 60,000 tracts, 40 towns. Nobody knows yet how many groups there will be. If they go with the towns as today (56 each) it is a few thousand, and the design's older figure is 30,000.

| | Seconds of work a year |
|---|---|
| Works | 16 |
| Land | 9 |
| People | 4, or 31 with 30,000 groups |
| Markets and books | 8, or 19 |
| Everything else | 15 |
| **All** | **50 to 90** |

## What to change, in this order

The four changes of `comparison/speed.md` were reckoned before anything ran. Two of them matter as it thought, one has to be done differently, and one can be left.

**1. Share out the work inside a town.** *With `TOY.md`, not after it.* `people`, the markets, the costs and parts of `fields` and `towns` give each town to one thread. With 115 towns eight threads are 4 times as quick as one; in a region of 40 small ones only twice. With ten towns, one of them large, most threads will wait for the largest.
*How:* `people` first. What a town's groups share (shelves, prices, trades) is read once, then groups go in batches of about 64, each with a tray, joined in order. `works` and `trade` already do this. Goods of one town's costs hang on one another, so costs stay by town, and with few towns there is little of them.
*Gives, by my reckoning:* the difference between twice and five times as quick, so a year in less than half the time. No history moves.

**2. Let founders weigh only what could pay.** Every firm looks about once a year. It goes through all goods, and then reckons several recipes in several towns to the last penny. That is nearly half of what a works costs, and the monthly look at its books is most of the rest. The old game cut the same thing from 1.70 to 0.15 seconds with the same result: it asked first whether a plan could pay at all by the cheapest sum there is, and `cost` has that on the board.
*Gives:* about 6 of the 16 seconds that works would take in a grown region. A day, in `works`, when the menders are out of it.

**3. Write the books with more than one hand, but not by town.** 5,600 acts a day are written one after another. With ten towns, parting them by town gives ten uneven heaps. But 64 in 100 of them are runs (a meal, a batch, a harvest), and a run touches one store and, beside it, only sums. Every store that has only runs that day can be written at the same time, in the day's shuffled order, and the outcome is the same to the grain. Payments (23 in 100) come after, one by one. The notes about flows are sums of whole numbers and can be added up in any order.
Beside it: keep the desks of the markets from day to day instead of parting all purses and stores every morning.
*Gives:* about 1 of the 2.6 seconds that no thread can help with now, and more as the region grows. One or two days. No history moves.

**4. Let what is over leave the lists.** After 18 months 7,500 of 12,000 rows for groups are over, and 7,700 of 33,000 for purses. Today that costs perhaps 0.3 seconds. It grows every year and never shrinks, so it has to be in **before anybody measures a hundred years**. Promises already do it (`books::RESTS`).
*Gives:* nothing in 1751, and perhaps half of a late year. One or two days. Marks change, because the kept bytes do.

**5. Let the land grow a seventh each day,** with a week's weather at once. Growing is a third of `fields`.
*Gives:* 2 to 3 seconds of work in a grown region. Some hours. Histories move a little, so do it before tuning.

**6. Share what never changes in a copy of the land.** A copy takes 23 thousandths of a second at the end of each month, 17 of them for outlines that are the same as last month's. An `Arc` round `Tract::edge`, `Link::line` and `Street::line` writes the same bytes.
*Gives:* 0.25 seconds a year, less memory for each kept month, and no hitch when the month turns. A day.

**Leave alone:**
- *Fewer routes.* All routes of 124 towns cost 0.8 seconds on one thread. They go with the square of the towns, so with 40 they are nearly free.
- *Costs by the month and not by the week.* 40 towns come to 0.7 seconds.

## What was cut on the way here

One commit for each, with its figures. The largest first.

| What was done in vain | |
|---|---|
| A new track was held against every stretch of every old one, every 25 metres | `ways/src/act.rs`, `base::geo::Boxed` |
| The search for a line looked at the ground before it asked whether the line could still win | `ways/src/line/search.rs` |
| Tracks to new gates were looked for one after another | `building/src/joins.rs` |
| All threads fetched memory at one counter | `app/src/memory.rs` |
| Roots were worked out by hand that every processor rounds alike | `base::maths::sqrt` |
| Eight threads waited while one listed who sells what where | `cost::make_ready` |
| Every tract had the reason for its turn spelled out, twice a day | `look.turns` |
| Whole earthworks reckoned to learn whose field it was; the nearest harbour of all to learn there is none near | `Land::fields_under`, `Land::boats_within` |
| A route by wire looked for in 1750, for each good and founder | `cost::carriage` |

## Slips seen while measuring

Not mended, because mending them changes history or belongs to somebody else.

- **What a square of ground costs hangs on who asks first** (`ways/src/line/mod.rs`, `Case::price`). The price is kept by squares of 15 metres, and it is that of the first spot asked about. Asking at the middle of the square would make it one answer, and the search could then skip all it does in vain and not only most.
- **A debt runs away.** In the default region the books stop on 30 June 1751, and in region 48,20 in September 1752, because a project owes less than nothing, by 9 million million million millionths. That is where the number itself ends. `iso-run check` stops for the same reason, on its way through the years before the first. Where it begins, in region 48,20: in March 1751 one project that is being built borrows 138 pounds at a rate of 50, which is fifty pounds a year for each pound. The loan has no last day while the building goes on, the building never ends, and the interest is added each month. A year later it owes 45 thousand million. So two things want mending: who bids for a loan at any price, and what becomes of the loans of a building that stands still.
- **Passing on goes through everything.** Each time a group is folded into another or somebody dies out, every site, every house and every way of the region is asked whose it is (`land/src/act.rs` `pass_on`, `ways/src/act.rs` `PassOn`). Half a hundredth of the year now.
- **An edit to a recipe, made after another edit of the same morning,** may be reckoned with the old recipe until the evening: the sheet of the day does not look at the facts again (`cost/src/page.rs`, `is_for`). Read in the code, not tried.
- **Looking for one track takes 20 to 45 thousandths of a second.** That is well for a few a year. In 1751 nearly one town a day was founded, and tracks were two thirds of what the parts did.
