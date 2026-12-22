# Speed: where a late year goes

Written on 21 December 2026 by Claude (piece `year-fast`). This page answers two questions: what a year of a full game costs, and in which parts; and what a save costs. It ends with two designs, both not built: a month worked on several threads, and works pooled by kind.

Stella, 21 December 2026: "The biggest challenge right now is stabilizing the market and making it good, and also making the game run smooth." The bar is the manager's reading, not her words: the slowest year of a whole game under six seconds on her machine, and three as the aim.

## In short

**The late years are slow because of the number of works, each at main's cost.** This was timed with carting paid in hands (branch `freight-in-hands` at 7527e702, which cures the full countries' famine), half start, one core thread, in processor seconds:

| planet | 1946-50 | 1996-2000 | slowest year | works then | towns then |
|---|---|---|---|---|---|
| 7 | 5.9 | 10.5 | 12.8 (2033) | 21,000 | 66 |
| 1 | 8.5 | 13.4 | 17.4 (2004) | 37,900 | 64 |
| 8 | 11.0 | 13.8 | 21.5 (2032) | 46,700 | 74 |

The 310 s a year once seen on planet 8 near 1884 was the crowded machine's clock: that year now takes about 6 processor seconds.

A works costs the year about 0.2 ms, on main and with carting in hands, at 10,000 works and at 47,000. The market's month is about 60% of a late year, and entry another 10 to 12%. The cures are therefore fewer works for the same make, and the month worked on several threads. Both belong to the market's rework (`supply-turn`); both are designed below.

**The save was the largest single cost** (16.9 to 34 processor seconds a year). Packing now costs a ninth of what it did (`state_file::LEVEL`, below).

## The measure

The turn's timer (`turn_times.rs`, `ISOSTATE_TURN_TIMES`) now keeps two figures for every step:

- the clock's seconds, as before;
- the process's processor seconds, from all its threads together.

It also hands the last year's steps to any program that asks. `examples/year_parts.rs` plays a history and writes one row a year to a table:

- people, works alive, records and towns;
- the year's processor seconds and the clock's;
- every step's processor seconds.

It also writes saves at the years asked for. `--keep-yearly` saves every year, as the game's window does. Each history's table is laid out by half-century by a short script (`E:` scratch, not kept: the row's own columns are enough to do it again).

The timer reads nothing of the state and writes nothing to it, and it costs nothing when it is off.

How to read the figures:

- **One core thread.** The histories were played with `ISOSTATE_THREADS=1`. The processor seconds are then the work itself, and are not inflated by threads that spin while they wait.
- **Processor seconds, not the clock.** A dozen builders shared the machine. On its busiest hour the clock read seven times the processor.
- **Small steps are coarse.** Windows counts processor time in ticks of 15.6 ms, so a step that takes a few milliseconds reads as 0 or 15.6 ms. Over a year's dozens of calls the sums come out fair. A step under about 0.01 s a year is noise.

```
ISOSTATE_THREADS=1 cargo run --profile work -p isostate-core --example year_parts -- --seed 7 --start half --to 2050 --out p7.tsv
```

## A year by its parts

Half-settled start at the full default (about 900,000 people in 1750), 1750 to 2050. Each row is the mean of the five years ending at the year shown, in processor seconds.

The parts are named as a player would know them:

- **market**: the market's month, `econ::month_ledger`, from what households want through to the books;
- **works**: works founded and closed (the review and entry by month, the room, the year's ground);
- **land**: the land's bids, the towns' ground, the mines, and each good's delivered price on every square;
- **routes**: routes and carting (the cost graph, the year's roads and courses, canals, ports, railways planned, the far cost, the ways' works by month);
- **books**: the reckoning and the books (accounts, reckoning, gauges, owners, the state's purse, tasks, pay);
- **chronicle**: the chronicle, news and record (chronicle, observer, record, squares, the rest of the year's end).

Towns founded, ideas, the works' productivity, the harvest and the households' years (ages, who works, care) are each under 0.05 s and are left out of the table. The save is measured apart: it runs on the window's own thread, after the year.

### On main before carting was paid in hands (d27d1e04)

On these histories the full countries starve after 1950. Planets 1 and 8 lose two thirds to four fifths of their people while their works multiply in churn: the grain famine traced on main as "grain-short" and cured by carting paid in hands. Their late rows are a dying country's, not the game a player will have. They are kept because they show what the year's cost grows with.

**Planet 7**

| years | people | works | records | towns | processor s | clock s | market | works | land | routes | books | chronicle |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1756-60 | 1.00 M | 2,933 | 3,515 | 9 | 1.14 | 1.25 | 0.45 | 0.09 | 0.25 | 0.26 | 0.02 | 0.04 |
| 1796-1800 | 1.40 M | 7,306 | 9,886 | 13 | 3.27 | 3.84 | 2.14 | 0.18 | 0.42 | 0.34 | 0.04 | 0.05 |
| 1846-50 | 2.10 M | 11,625 | 22,744 | 22 | 4.82 | 6.13 | 2.87 | 0.28 | 0.43 | 1.02 | 0.06 | 0.06 |
| 1896-1900 | 3.82 M | 10,702 | 37,316 | 24 | 4.90 | 5.86 | 3.08 | 0.53 | 0.34 | 0.66 | 0.07 | 0.08 |
| 1946-50 | 5.42 M | 11,477 | 56,806 | 31 | 4.92 | 6.30 | 2.75 | 0.63 | 0.35 | 0.92 | 0.08 | 0.07 |
| 1996-2000 | 5.73 M | 14,070 | 78,856 | 38 | 6.31 | 8.03 | 3.63 | 0.88 | 0.47 | 0.98 | 0.15 | 0.07 |
| 2046-50 | 3.52 M | 15,019 | 98,601 | 46 | 9.02 | 10.73 | 5.50 | 1.15 | 0.47 | 1.47 | 0.20 | 0.07 |

The slowest year is 2047: 9.9 processor seconds.

**Planet 1**

| years | people | works | records | towns | processor s | clock s | market | works | land | routes | books | chronicle |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1756-60 | 1.00 M | 3,051 | 3,744 | 10 | 1.49 | 1.79 | 0.47 | 0.10 | 0.32 | 0.50 | 0.02 | 0.04 |
| 1796-1800 | 1.31 M | 8,643 | 11,743 | 19 | 4.46 | 6.03 | 2.07 | 0.19 | 0.49 | 1.52 | 0.04 | 0.06 |
| 1846-50 | 1.96 M | 12,999 | 27,217 | 29 | 7.11 | 17.64 | 3.27 | 0.42 | 0.38 | 2.75 | 0.08 | 0.10 |
| 1896-1900 | 3.41 M | 8,739 | 42,536 | 33 | 5.08 | 7.58 | 2.65 | 0.63 | 0.40 | 1.11 | 0.07 | 0.08 |
| 1946-50 | 4.27 M | 14,791 | 63,919 | 36 | 6.76 | 10.76 | 3.68 | 0.82 | 0.53 | 1.30 | 0.15 | 0.15 |
| 1996-2000 | 1.14 M | 38,725 | 117,302 | 44 | 11.07 | 16.66 | 7.51 | 1.28 | 0.53 | 1.18 | 0.22 | 0.11 |

The slowest year is 2011: 14.6 processor seconds, with 0.76 M people and 40,750 works. The first year, 1750, takes 11.2 s, nearly all of it the road courses (`end: courses` 10.2 s): it is the year the run's roads are first given courses.

**Planet 8**

| years | people | works | records | towns | processor s | clock s | market | works | land | routes | books | chronicle |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1756-60 | 1.04 M | 2,331 | 2,783 | 7 | 1.07 | 1.23 | 0.39 | 0.09 | 0.27 | 0.20 | 0.02 | 0.05 |
| 1796-1800 | 1.45 M | 6,815 | 8,849 | 15 | 3.13 | 4.69 | 1.88 | 0.14 | 0.32 | 0.59 | 0.03 | 0.06 |
| 1846-50 | 2.28 M | 14,177 | 24,935 | 28 | 7.29 | 9.23 | 3.71 | 0.42 | 0.40 | 2.46 | 0.07 | 0.09 |
| 1896-1900 | 3.97 M | 14,813 | 47,814 | 39 | 5.98 | 9.66 | 3.60 | 0.73 | 0.28 | 1.01 | 0.13 | 0.08 |
| 1946-50 | 5.19 M | 17,924 | 75,832 | 41 | 7.63 | 34.50 | 4.52 | 1.14 | 0.46 | 1.06 | 0.18 | 0.11 |
| 1996-2000 | 1.84 M | 44,465 | 132,249 | 47 | 13.15 | 23.63 | 9.01 | 1.78 | 0.54 | 1.15 | 0.27 | 0.13 |

The slowest year is 1998: 14.7 processor seconds.

**What blew up.** On main nothing does. The 310 s a year on planet 8 in 1884 and the 250 s on planet 1 near 1970 were measured on other branches: carting paid in hands, and least sizes. On main the late years are slow for one plain reason. In the famine the works multiply as the people fall:

- **Planet 1:** 4.3 M people and 14,800 works in 1950; 1.1 M people and 38,700 works in 2000.
- **Planet 8:** 5.2 M people and 17,900 works in 1950; 1.8 M people and 44,500 works in 2000.

The market's month follows the works.

### The top five, and what each grows with

1. **The market's month, 55 to 68% of a late year.** It grows with the works at work.
   - It takes 0.20 to 0.25 ms a works-year on all three planets, at 10,000 and at 44,000 works alike. Planet 7 runs 2.75 s at 11,500 works; planet 8 runs 9.0 s at 44,500.
   - Its sections spread the cost evenly: the works' coefficients, trade between towns, the money's flows, the asks, the clearing, the books, the labour market and the works' make. Each is 0.4 to 1.0 s in a late year, and no one section is the cost.
   - Each section walks the works, and for each works its own goods (`goods_of`, `Pin`). Trade also walks pairs of towns.
   - The land's 28,000 to 34,000 units add a part that stays nearly flat.
2. **Routes and carting, 15 to 30% before 1900 and 12 to 20% after.** It grows with the roads worn and the towns, not the works.
   - The year's road courses (`end: courses`) are 0.2 to 1.7 s. The cost falls once most links have a course, and rises again where roads rise a level.
   - The cost graph and each town's paths (`update_transport`) are 0.1 to 0.3 s, and grow with towns times squares.
   - The canals' traffic and promoters are 0.1 to 0.2 s. The railways' promoters are 0.04 to 0.8 s, worst in the years the lines are planned.
   - The harbour trusts are up to 0.47 s after 1900, when the railway is a layer of its own. Until now they searched each town's costs afresh, one town after another (see "Cut").
3. **Works founded and closed, 10 to 13%.** It grows with the works and with entry's proposals (review and entry by month, 0.2 to 1.8 s).
4. **The land, 6 to 9%.** Each good's delivered price on every square (`land: delta`) is 0.15 to 0.56 s. It grows with the goods bought as inputs (69 to 74 of them) times the squares. It is already worked on the core's threads, one search per good. No two goods share the same squares of makers, so nothing is searched twice.
5. **The books, 2 to 3%.** It grows with the years kept (the accounts) and with the towns.

The chronicle, the record, the households' years and ideas are each under 0.15 s.

### The market's rework, beside it

`supply-turn` (not on main) was timed on its own build, from its own save of planet 1 in 1899 (half start). Its year of 1900 took 14.2 processor seconds and 21.6 s by the clock, against about 5 on main.

By the clock:

- the month's line (`month: line`) took 4.2 s;
- review and entry by month took 4.6 s, of which entry was 3.7, and entry's weighing of sites (`entry: sites`, `firms::evaluate_sites`) alone 2.9;
- the works' coefficients took 1.6 s, and the money 1.3 s.

It held 28,284 works, 4,410 of them with no hands.

### Routes: what is done again, and what moved

Each year the cost graph is built afresh, and every town's costs to every square are searched on it (`land::update_transport`). A search repeated on an unchanged graph would be a cut that changes nothing, so `examples/graph_moves.rs` played planet 7 on from its saves and compared each year with the year before:

- 1851 to 1854: 1,300 to 1,600 of 161,280 edges moved (about 1%), and the railway's edges moved every year. That changed 16 to 18% of the 1.9 million costs from a town to a square.
- 1951 to 1953: 240 to 330 edges moved (0.2%), the canals' boats once, and 22 to 24% of the costs.

So nothing comes round the same: the year's searches are not repeated work, and no year can keep the last.

What remains is incremental work. A search from last year's costs over the edges that moved touches about a fifth of the squares, not all of them. `ways::improve_into` already does that where edges only grow cheaper, but a road that wears or a charge that rises makes an edge dearer, and that needs the squares behind it searched again. There is a second difficulty. A cost found by another path of the same length can differ in its last digit (a sum taken in another order), so an incremental search must be shown to give the same bits as a fresh one before it can be called a cut. It is a design for after the rework, not a cut for today.

The searches of the harbour trusts and of the promoters are repeats of a kind: each searches each town's costs on its own graph (the year's with the railway flattened, the promoters' with their own line and rivals laid), so they cannot share the year's paths. They now run on the core's threads.

### The closed records

By 2050, 85% of the works' records are of closed works: 98,600 records, 15,000 of them alive.

A year's loops do not walk them, apart from the filter that picks the living:

- the month's `(0..F_count).filter(alive)`, once a month;
- the year's handful of such filters (delivered prices, peopling, owners, squares, tasks).

These filters read 100,000 booleans, under a millisecond each. In a save the records of works, living and closed, are 4% of the bytes (70 MB of 1.87 GB in 2000).

Who reads a closed record:

- the chronicle (a works' name, founding year and town);
- the yearly record and the works' cards (`record.rs`, `inspect.rs`);
- Take back (`take_back.rs`, which reads a works' name);
- the owners' books (`owners.rs`);
- the plans' parent (`f_parent`).

They could move out of the played state into a book of the closed. It would gain little time, and saves a few per cent. It is filed in the backlog, not built.

## The save

The game saves every year on the window's own thread. It takes a copy of the game, then writes it in blocks. A block that the last save already held is copied from it. The rest are packed on up to 16 threads.

One save laid out, in processor seconds (`examples/save_parts.rs`, planet 7):

| | 1900 | 2000 |
|---|---|---|
| the game copied | 0.36 | 0.38 |
| written to bytes | 1.88 | 2.16 |
| bytes before packing | 1,261 MB | 1,866 MB |
| the blocks' checks | 0.1 | 0.1 |
| packed, deflate level 6 (until today) | 16.9 s, 155 MB | 30.0 s, 292 MB |
| packed, deflate level 1 (since today) | 2.6 s, 183 MB | 3.2 s, 338 MB |
| the history's check in the head | 0.02 | 0.03 |

What the save holds, before packing:

- **The books (`st.acct`) are half of it:** 573 MB in 1900 and 978 MB in 2000. They keep every year's tables.
- Then the gauges (79 to 132 MB), the reckoning (45 to 74 MB), the delivered prices, the series, the road courses, the chronicle and the squares (20 to 50 MB each).
- The yearly record is 180 to 214 MB.
- The works' records are 40 to 70 MB.

A save as the window makes it each year (`year_parts --keep-yearly`, the copy and the write with what the last save packed), planet 7, processor seconds:

| | before (level 6) | after (level 1) | file before | file after |
|---|---|---|---|---|
| 1901, nothing copied from a last save | 19.7 | 4.4 | 158 MB | 186 MB |
| 1902, a year after the last | 12.1 | 3.7 | | |
| 2001, nothing copied | 34.3 | 7.0 | 295 MB | 342 MB |
| 2002, a year after the last | 16.0 | 6.7 | | |

The game played is the same in both (the same people, works and records each year, and the goldens unmoved). A save written after opened in the build before and played on.

**Cut.** Deflate's first level replaces its sixth (`state_file::LEVEL`):

- packing costs about a ninth of what it did;
- the file is 16 to 18% larger;
- the layout stays 27.

Deflate unpacks every level alike, so a save made before opens after, and a save made after opens in the build before. Blocks copied from the last save keep whatever level they were packed at.

**What the books keep** (`accounts::Hist`, planet 7 in 2000, 251 years kept). Every year adds a full table, at four bytes a number:

| table | MB | nought |
|---|---|---|
| by town and good, 21 columns | 504 | 82% |
| by town and method | 307 | 92% |
| trade between towns (3.6 million flows) | 71 | none: kept as a list of what moved |
| what each works' method used (1.9 million rows) | 37 | none: a list |
| by town and sector | 28 | |
| by town, and needs | 4.5 | |
| by works | 1.1 | the last year's only |

The two tables by town are laid out for every town's place (`T_max`) and every good or method, whether the town stood or made it. Most of their bytes are noughts. Trade and uses are already kept as lists of what moved.

**Who reads the old years.** The rules do not: the gauges and the reckoning read only the year just closed (`Books::year(n - 1)`). The old years are read by the screens (a good's card and charts, the towns' cards in `inspect.rs`, the laws' tab) and by the report.

**What a thinner keeping would cost.** Keep the two tables as the trade is kept: per year, the rows that are not all nought, each with its town and good. In 2000 they would shrink from 811 MB to about 100 MB, and the save from 1.87 GB unpacked to about 1.1. The screens would read a year through `Books::year` as now, from rows found by a search in place of an index. Those reads happen once per chart drawn, not once per month. The layout would move (a new number, and the reader keeping the old form) and the screens' readers would need one pass. It is worth it once a save's size or the keeper's copies are the next thing to cut. Filed in the backlog.

The works' closed records are the same question on a smaller scale (see "The closed records"): 4% of a save, read by the chronicle, the cards, Take back and the owners. They are not worth moving before the books are.

**Not cut, and worth a piece.** The books are half a save, and most of them are past years that never change again. The blocks are cut where the bytes say (a rolling hash), so an unchanged stretch should be copied from the last save. Yet a save of 1850 played on a year and saved again cost 10 to 14 s of 14, so little was copied. Two readings fit, and neither was checked: the year's tables are interleaved with the past years' (each row grows by a year), or a count early in the stream moves every block after it. If the books' past years were written so that they stood still from save to save, a yearly save would pack only the year's new bytes.

## Cut

The cuts that change nothing, taken from the table, outside the files the market's rework (`supply-turn`) rewrites:

- **The save packed at deflate's first level** (above).
- **The harbour trusts' searches on the core's threads.** After 1900 each trust searches its town's costs on the graph with the railway put back on the ground, one town after another. They are now searched on the core's threads (`threads::pool`), each from the graph alone, and come back in the towns' order.
- **The promoters' searches on the core's threads.** The railways' and canals' promoters search each served town's costs the first time a line's sums ask for them (`ways::Net::sums`). Those not yet searched are now searched together on the core's threads, and kept by town.

These two change no processor seconds. They change the clock: on her machine the year's thread waits for one search where it waited for forty.

## Design, not built: the month on several threads

A year keeps one core busy: another builder measured 1.07 to 1.28 threads over a whole history. The market's month is 55 to 68% of the year, and it runs on the year's own thread. It is being rewritten on `supply-turn`, so nothing is built here. This is what its builder should read when it comes to speed.

**The house's rule** (`threads.rs`): every piece of work given to a thread is worked out on its own, from the state as it stands. Its result is laid on the state by the year's thread in one fixed order, or written to a row of its own. The game is then the same to the bit on any number of threads, one among them. `tests/threads.rs` holds a history to it.

**What is independent, section by section:**

- **The works' coefficients, the asks, the make (execute):** independent by works. Each works reads its town's prices, its own square's delivered prices and its own record, and writes its own row. Work them as `par_chunks` over the works, each writing its own row, as `land::delta_fields` does by good.
- **What households and landlords want:** independent by town. A town's buyers read their own prices and incomes.
- **The labour market:** independent by town, since one wage clears each town. A town's bisection reads only its own supply and demand. The demand is a sum over the town's works (see below).
- **The clearing and the prices:** independent by town and good, each a market of its own. Work them by town.
- **Trade between towns:** by pairs. The flows out of a town depend on the other towns' prices as the month began, not on each other, so they are independent by sending town. Where each town's flows are added into the receiving towns, lay them by the year's thread in the order of the sending towns.
- **The money's flows and the dividends:** independent by town once each works' revenue and costs are known (by works). The merchants' paid share is a town's own sum.

**Where the order of a sum matters.** A floating-point sum depends on its order. Today the per-town sums run `for k in works { sum[town[k]] += x[k] }`, works in ascending order. Each town's sum is therefore the sequence of that town's works in ascending order. There are two ways to keep it:

- each town's sum taken on one thread over that town's works, kept in ascending order; this is the same sequence of additions, so the same bits;
- each works' term worked out in parallel into a row, and the sums taken after on the year's thread in the same loop as now.

The pairwise sums (`util::pairwise_sum`) are fixed by their own order and can stay as they are.

**What would break it:**

- a works that reads a sum another works is still adding to within the month;
- a random draw taken inside a parallel loop (the month draws none today; entry by month does, so it stays on the year's thread);
- an unordered map met while summing.

**What it would give.** The sections independent by works are the larger part of the month (the coefficients, the asks, the make and the works' part of the money: about half its seconds). With the rest by town, the month could run on as many threads as there are towns (30 to 49 late) or more. Allowing for the thread's start and the year's thread laying results in order, a late year's month might take a third to a sixth of its clock time on her machine. That is a guess from the shares, not a measure.

## Design, not built: works pooled by kind

The manager's idea: one record and a count for works alike in town, method, founding year and size, so that a year's cost follows the kinds of works and not their number.

**Counted** (`examples/pool_count.rs`). Each reading of "alike" counts works of one town and one method:

- **strict:** same square, same founding year, same plant to the last digit and same count of shops;
- **middle:** same founding year, plant within a tenth, any square of the town;
- **loose:** same decade of founding, plant within a factor of two;
- also counted: same square and same year, any plant.

Records a pool, under each reading:

| save | works alive | strict | middle | loose | same square and year |
|---|---|---|---|---|---|
| main, planet 7, 1850 | 11,836 | 1.00 | 1.01 | 1.51 | |
| main, planet 7, 1900 | 10,462 | 1.00 | 1.00 | 1.33 | |
| main, planet 8, 1850 | 14,473 | 1.00 | 1.01 | 1.49 | |
| supply-turn, planet 1, 1899 | 28,284 | 1.00 | 1.71 (largest 40) | 3.34 | 1.00 |
| supply-turn (k0), planet 1, 1899 | 19,522 | 1.00 | 1.78 (largest 40) | 2.92 | 1.00 |

**On main, pooling gives nothing worth its cost.** A record already counts its shops (2.9 shops a record in 1900). Works alike to the digit do not occur. Even the loosest reading pools 1.3 to 1.5 records into one, and it would change the game, because the works it joins stand on different squares. Dropped for main.

**On the rework it is worth a paragraph.** The middle reading pools 42% of the records: 28,284 into 16,545. That would take about 40% off the month's works-driven part. But the alike works stand on different squares of the same town, never on one: up to 40 of one method founded in the same year. So a pool would change what each pays in rent and carriage, and pooling is a design change there, not a cut.

The cheaper cure lies in entry. When a town's proposals for one method in one month come to many small works, found one works on the best square with that many shops. The record already carries the count (`f_shops`).

What reads a single works today, and would have to be served from a pool:

- the works' card (`inspect.rs`), with its name, its reasons and its plant on order (`f_order_K`);
- Take back and edits by hand (`take_back.rs`, `edits.rs`: a works built or closed by name);
- the chronicle's closures and foundings (`f_name`, `f_born`, `ev.firm`);
- the plan of a works and its parent (`f_reason`, `f_parent`);
- its owner's purse (`f_cash`, `owners.rs`, `money.rs`);
- the tasks' machines by works (`tasks.rs`);
- the map's works drawn by square.

The rework's builder should choose between pooling and founding fewer, larger works. Its own measure of entry (`entry: sites`, 2.9 s by the clock of 4.6 s by month in 1900) says entry's proposals are where its count is born.
