# Speed: how to measure, where a day goes, what to change next

Every cut from 23 to 25 December 2026, and what was tried in vain, is told in `archive/speed-to-0.17.md`: look there before you cut anything. The findings of the night of 27 December are `look-speed.md` and
`read-speed.md` (`OPEN.md` says where they lie).

## In short

* **30 December, 0.18.15: hold two ages of one country beside each other on one thread, and put a watch into the step that grew** (`D:/WS/isostate-work/scratch/probes/*.py` set such watches and `git checkout -- crates` takes them out; a watch is only printed under a step that has a row of its own).
  A founder's look took 14 thousandths of a second in 1836, a third of it for looking at places on which something stood already, and at each spot he passed every piece of ground that was ever levelled within a kilometre. By the clock of twelve threads the same step seems to be 60 in 100 of a day, for whoever waits is counted too.
* **30 December, 0.18.11 to 0.18.13: film a day before you change anything.** `run --stopwatch --film N` writes down who did what on the Nth day, and `python tools/film.py film.csv` draws it: a row for each thread, and under it what works while all others rest. The stopwatch also names the ten slowest
  days with what each waited for, and the longest single piece of every step. A long run says SLOWER when a head takes half as long again as in its first years, and `--not-slower X` stops it there. What an old country waits for, and what that asks of the architecture: `.claude/reports/day-30-dec/for-the-architecture-review.md`.
* **A year of a small region** takes 35 to 55 seconds of work in 1750 and 65 to 100 in 1754 (version 0.17.1, planets 7 and 5, one thread, on a busy computer). On planet 5 it went from 46 to 279 in fifty years, while people grew by a half.
* **The evening of 29 December, 0.18.1 to 0.18.4:** a hundred days of planet 3 (120 by 160 km, 390,000 people, taken up in 1755) went from 12.6 seconds to 8.5 by the clock, and where somebody thinks of a canal from 15.8 to 9.7. What did it, largest first: the menders added up all their orders again for each new one (`building/menders.rs`, on one thread, while all others waited); promoters walked every yard of a line they only wondered about (`LineAsk::rough`); purses asked for old walls and weighed plots twice (`towns/purses.rs`); leases read one after another in the letting (`towns/rooms.rs`); three room markets a week, now two; the program built as one whole (`[profile.shipped]`).
  **Look by the clock and not by the work:** `run --stopwatch` with all threads beside `--stopwatch --work` with one (`D:/WS/isostate-work/bench`: `race.sh`, `clock.sh`, `day.py`). What takes as long by the clock as by work is what everybody waits for. By that the next are `hear/building` (7 ms, the whole of `hear`), `carrying out` (11), `night/post` (5.5, nine parts one after another; side by side since 1 January, below), and the letting in `act/towns/towns day` (11).
* **The nine parts write their pages side by side since 1 January 2027** (`world/parts.rs`, `post`). By the clock, old and new in turn from the same kept morning while others were at work: planet 5, 240 by 300 km in 1901 (29 towns, 1.8 million people), six threads: 16.3 ms a day for the pages before and 7.9 after, of a day of some 560; 120 by 160 km in 1901 (10 towns, 680,000 people), eight threads: 5.9 and 2.9 of 215; the same region in 1751 (6 towns): 2.9 and 1.9 of 40. By the work of one thread nothing is lost. What is left is `towns` with `people` behind it, and then the longest of fields, works, merchants and building sites, which take about as long as each other.
* **Version 0.18.0, 29 December, on a quiet computer:** planet 7, 240 by 336 km at 40,10, 470,000 people, all threads: a new game stands after 14.1 s (0.17.0: 13.9), a hundred days of 1750 take 5.8 s (4.8). One thread, 120 by 160 km: 116 s a year on planet 3 (99), 104 in the cool country (90), means of 1750 to 1754.
* **Tried on 29 December and no use:** 6, 8, 12, 16 or 24 threads (3.3 to 3.7 seconds for sixty days, luck of the clock); the streets of a town looked at side by side for whoever would build (`towns/purses.rs`); another allocator (we have our own). A day of 60 ms by the clock is fifty small steps now and none stands out: act 22, carrying out 13, night 9, markets 8.
* **What would help, by `iso-run rows` after half a year of planet 3:** the country falls into crumbs. Works go from 592 to 815 and the middle one has 1.3 hands where it had 6.7; benches from 1,475 to 5,704; of 2,420 projects 2,282 stand for less than half of what one did; of 39,952 holdings 18,886; purses from 2,595 to 10,848. Every row costs the same day whether two people stand behind it or two hundred. One row for all the small ones of a kind in a town, as groups of households are one row already, would make the program quicker and simpler at once.
* **A year of the usual region** (170 by 238 km; 470,000 to 610,000 people in 7 to 14 towns as these four begin, 430,000 to 850,000 on planets 1 to 12) takes 80 to 145 seconds of work in 1750, 105 to 175 in 1751 and 180 to 290 in 1759 (28 December, with what_is_over; planets 2, 3, 5 and 7, one thread, on a full computer).
  By the clock, on sixteen threads of the same full computer, 1751 took 28 seconds on planet 7 and 44 on planet 3. The large region is about twice as dear.
* **A late year of a large country is ten times as dear as an early one, for four times the people.** Stella's game (0.17.0, 2.8 million people) took some 40 seconds for 1750, 220 for 1800 and 560 for 1854, by the clock.
* **Nearly all of that surplus was a handful of searches** through lists that only ever grow. They are gone since 28 December (`piece/late-day`): a late day costs a little more than half of what it did, with the same history. Most of the lists are still long, because whoever is gone never leaves the books.
* **The aims, said honestly,** by the clock at the fastest speed, on eight cores that have nothing else to do: 5 to 7 seconds for a year of the small region, about 10 for one of the usual region in its first years, and a few minutes for three million people. Until 28 December 2026 this page promised three seconds and half a minute, and nothing led to either: for three million people today's markets alone, merely held, are 62 seconds of work a year. If something gets below these, so much the better.
* **The player is told what a year takes** on his own computer before he begins (`game/pace.rs`): by the games he has played, which write the seconds of a day into `vitals.csv` (`day_seconds`), and as long as there are none by a short sum that is parted among threads as a day is. `iso-run look --sized small` (or `usual`, `large`) prints the same.
* **More than eight to twelve threads help little** (sixteen is the most the game takes). About half of the clock's time of a late day is outside the hour in which the parts act side by side.

## How to measure

```
iso-run run --quick --number 7 --before 0 --to 1752 --marks --stopwatch --work
```

It prints what the beginning took, and for each year every step of a day: seconds, how often, how often it asked for memory, each part under its whole. At the end it tells the memory held, what a kept year weighs, and for each list how many of its rows live, what one of them stands for beside the same at the start, and what it costs a day.

* **A new step** is one line: `let _step = watch!("act/people/buying");`. It ends where the name goes out of sight. While nobody measures it costs one look at a flag.
* **What does a row stand for?** `iso-run rows` prints that last table by itself, for a young country or one taken up (`--take-up`). A list that grows while what it holds does not is the next thing that makes a year dear: 47 of 76 markets of Stella's country had hardly anybody in their streets for fifty years, and nobody looked. It warns where a row has come to stand for less than half of what it did.
* **`--marks` is the test for a cut.** If a mark differs, the cut changed history. `tools/alike.sh OLD NEW` does it for eight countries, two of them grown old.
* **On a busy computer the clock lies,** by three times and more on eight threads. Go by the work of one thread: `RAYON_NUM_THREADS=1` with `--work`. Only a minute with a high priority, old and new one after the other, says how well eight threads share.
* **`--apart`** lets the nine parts act one after another. What a part takes by the clock with 8 and with 40 threads says how much of it one thread has to do by itself.
* **Measure on a country that is old.** No table of 1750 to 1760 showed any of the faults of 1854. Stella's country lies in `D:/WS/isostate-work/scratch/hot-lands/worlds`, seven days of it take under a minute; only a program of 0.17.0 opens it (branch `look/hot-lands`),
  so put a cut on a second branch from there as well. A run of seven days overstates the fields by some 0.6 seconds a day, because they wake once after a world is taken up.
* **`iso-run view --flight`** does the same for the picture: once round a place, down and up again.
* A figure of speed is taken with the shipped program (`--profile shipped`), old and new alike.

## What a row stands for

`iso-run rows`, Stella's country (0.17.0) on 23 June 1854 beside itself at the end of 1751 (28 December 2026, branch `try/shape-1`). There were 664,000 people then and 2.84 million now. Hollow: less than half of what the middle one stood for in 1751.

| List | Rows then | Rows now | One stands for, on the mean | Hollow now |
|---|---|---|---|---|
| groups | 2,721 | 5,718 | 244, now 497 people | 1,430 |
| markets | 28 | 76 | 2,300, now 2,998 people in its streets; the middle one 2,174, now 824 | 46 |
| works | 1,886 | 15,071 | 2.9, now 2.1 hands | 7,765 |
| firms | 1,899 | 19,229 | 2.9, now 1.6 hands | 13,151 |
| shelves of merchants | 62,281 | 336,543 | 115, now 781 pounds sold a year | 3,194 |
| holdings on tracts | 262,038 | 355,850 | 42, now 31 hectares; the middle one 17, now 2.6 | 211,787 |
| pieces of way | 12,040 | 25,712 | 2.6, now 1.0 kilometres | 20,074 |
| open purses | 40,536 | 1,379,976 | 57, now 30 pounds; more than half are empty | |
| promises of work | 17,375 | 126,886 | 4.0, now 1.5 hands | 83,380 |
| leases of land | 3,428 | 988,041 | 8, now 40 pounds a year | |
| savings | 744 | 525,793 | 511, now 49 pounds | 485,000 |

Purses, stores, leases and savings grew so because whoever was gone never left the books; since `what_is_over` (FORM 55) he does, and nobody has weighed a late country since. The rest is what the next steps are about.

## Where a day goes

Version 0.17.0 (1aa00446; finer steps from d816cbc90). Stella's country, thousandths of a second of work on one thread for a day, the mean of seven; single figures may be off by a seventh. The last column is the same day with the ten cuts as they were first tried (branch `look/hot-lands-speed`).

| Step | January 1753 | January 1844 | June 1854 | with ten cuts |
|---|---|---|---|---|
| People; towns | 0.68 million; 28 | 2.59; 74 | 2.84; 76 | |
| **The parts act** | 1,370 | 7,550 | 8,880 | 4,870 |
| · works | 170 | 3,350 | 4,390 | 1,800 |
| · trade | 135 | 2,070 | 2,100 | 900 |
| · fields | 700 | 840 | 940 | 880 |
| · people | 180 | 410 | 430 | 380 |
| · banks | 8 | 360 | 410 | 360 |
| · building, towns | 160 | 250 | 410 | 350 |
| · knowing, state | 16 | 260 | 210 | 200 |
| **Everybody hears** | 120 | 1,230 | 1,890 | 630 |
| · of it the farms | 5 at most | 530 | 940 | 170 |
| **Night** | 95 | 690 | 940 | 380 |
| **Markets** | 100 | 530 | 600 | 520 |
| **Acts carried out** | 80 | 240 | 290 | 250 |
| **Morning, sorting and the rest** | 23 | 140 | 150 | 130 |

What a day of 1854 is dear for, the largest first: founders who walk through every bed of ore, of which four in five are heaps of rubbish (3,300, with the cuts 1,150); merchants who work out anew how old the oldest news is (1,900, then 720); farms that look through all leases of a town for each new one (800, then 40); pits that villages have left (500, then 110);
what everything costs in a town (470, then 190); half-built houses that look for their heap (280, then nothing).

**With all of `piece/late-day`,** old and new one after the other on a full computer, thousandths of a second of work a day on one thread. Every figure of both months is told as before.

| Step | January 1844, mean of 32 days | 16 to 30 June 1854 |
|---|---|---|
| **The whole day** | 8,270 → **4,840** | 10,660 → **5,640** |
| · works, with the founders | 2,360 → 940 | 3,440 → 1,170 |
| · trade | 1,970 → 870 | 1,920 → 810 |
| · banks; knowing | 290 → 240; 155 → 90 | 340 → 220; 150 → 90 |
| Everybody hears; of it the farms | 1,100 → 480; 500 → 140 | 1,630 → 630; 880 → 270 |
| Night; of it what everything costs in the towns | 600 → 260; 320 → 60 | 790 → 280; 390 → 70 |

What is left is flat: the first of all lines are the desks of the markets (2.2 in 100) and farms that go through all leases of their town when ground is sold (3 in 100, `piece/own-country`). A founder's look still takes 12 in 100 in the first days after a world is taken up, since where each outcrop lies has to be found once.

**What is held.** A kept year weighs 210 MB in 1752 and 1,490 in 1854; the program holds 2.0 and 6.4 GB, 10.9 at the most while it keeps a year. Of 460,000 lines of households 5,730 live, of 1.38 million open purses 1.17 million belong to somebody who is gone.

## What to change next, in this order

1. **Whoever is gone has left the books** since 28 December (`world/over.rs`, `books/places.rs`): five weeks after her last day 209,000 purses are open for 1.38 million and 1.83 million promises stand for 2.68; the books of a kept year weigh 345 MB for 485. A day costs what it did, so this was a fault and no speed.
2. **On the board and in `works` they leave a stone** since 28 December (treaty: *Who is gone leaves a stone*): 89 of 1,280 MB of the kept year of 1843, some 10 of which went back to the founders' sums, since the cards of works that are gone tell them (reckoned: 39,238 sums in 1854). What is still long there: the temper in each household's stone (some 40 MB, reckoned from its size), used-up heaps on the list of pits and of beds. The lines of finished plans were left whole: what they were is what people ask of them.
3. **One lease for each landlord in a town.** 975,000 leases stand for 25,600 pairs, and each year adds more (`fields/owners.rs`, `books/act.rs`, `join`). `piece/own-country` has it (12f5aa775): measure again when that is in.
4. **More hands for the long chains:** the yearly rounds of the promoters; farms that hear town by town, once `own-country` is in, since both change the same lines. People and merchants do so already, and works with what the markets said. While the parts hear everybody waits for the slowest, some 60 to 100 thousandths of a second each.
5. **Fewer, larger pieces, as families already are.** 3,200 merchant houses have 336,000 shelves for 409 goods in 76 towns, and 15,000 works are mostly small. Alike houses and shops of one town as one row with a count, shelves and works that sleep until something they go by has moved. This changes histories and is a design of its own.
6. **A good that hardly moves meets once a month** and not once a week. Changes histories.
7. **The picture:** the ground of a town of 1950 (14 million triangles in 280 patches), and things that are sorted by their shape five times for each picture (`draw/lists.rs`).

**Leave alone:** single days (a week at a time would save about a tenth and cost a rewriting of all nine parts), a market for each good in each town each week, the nine parts posting one after another, the check of the books at the end of each month, asking for memory, keeping every year.

## What a build costs

`cargo build --release` is the builders' profile (head of the profiles in `Cargo.toml`): of a crate that has changed only what really is other is compiled anew. All of ours from the start takes the processors 1,350 seconds and other people's libraries 780 more, once for each copy; a sum in a rule of `fields` 22; a number in `ways` 72; a field more in what a farm remembers 240; a figure more on the board 480.
The mark of a year is the same under it and under `shipped`. `BUILDERS.md` says how to keep it cheap, the archive how it was found: keeping pieces, no optimising across them, the nine lowest crates in one piece each.

## The beginning

A whole region stood in some 18 seconds on eight threads on 24 December (land cut along its streams 5.6, the first day thought out 7.2, the rest drawn and laid out), a small one in 4 to 6. A beginning in a later year takes one to four minutes, and nearly two thirds of that go to the ways laid since (`building/since.rs`, `lay_since`: 167 rounds in which every two neighbouring towns are asked anew).
A packed copy could bring its ready planets with the region already begun; then there is no wait at all.
