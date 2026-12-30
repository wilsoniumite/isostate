# What a day waits for: evidence for the architecture review

Written on 30 December 2026 by the manager, after a night and a day of measuring. Everything here was measured on whole regions with sixteen threads of a computer on which others were at work too, so the
shares are worth more than the thousandths of a second. The country is planet 1, luck 1, begun in 1750 (`D:/WS/isostate-work/bench/late/p1-1790.world` and `p1-1815.world`).

## Half of an old day nobody helps

| Phase | 1790 (750,000 people) | 1815 (767,000 people) | What it is |
|---|---|---|---|
| morning | 9 ms | 12 ms | debts paid one after another |
| act | 50 to 60 ms | 83 ms | the nine parts, side by side |
| carrying out | 21 ms | 25 ms | acts entered in the books one after another; ground and ways beside it |
| markets | 15 ms | 28 ms | who trusts whom, the stalls of each town side by side, all of it written down |
| hear | 7 ms | 10 ms | the nine parts, side by side |
| night | 19 ms | 25 ms | nine parts write their pages one after another; costs; indices |
| **a day** | **about 130 to 145 ms** | **186 ms** | |

A day of 1790 is 480 ms of work and takes 130 to 145 by the clock. Films of single days (`run --stopwatch --film N`, `tools/film.py`) show that for two thirds of the time no more than three threads are at work.
Eight threads take 170 ms, twelve 153, sixteen 155, twenty-four 149. **More threads or smaller pieces do not help any more; only fewer phases that wait for each other do.**

## Three questions for the review

1. **Must the night be one after another?** Each part writes pages of its own on the board; only `trust`, `uses` and `would_have` are shared by three. If each drew up its pages side by side and pinned them up in turn,
   12 ms would become 3. It touches the trait of all nine parts, so it is cheap once and dear later.
2. **Must every act wait for the end of the acting?** Books, ground and ways are entered when all nine parts have done, and the slowest part is a chain in works (founders, then the overview, then the commons). A part that is done early could have its acts sorted meanwhile.
3. **Why does a country grow dearer with age when its people do not?** From 1790 to 1815 people grew by 2 in 100 and the work of a day by 47. What grew most: who trusts whom (three times), trading houses' market days (twice, houses went from 870 to 1,197, each with
   more shelves), the stalls (twice), founders (1.7 times), parishes that look for lanes (2.7 times, for every lane is a place on the way). None of that is a list of the dead. It is a country with ever more small shops, traders, lanes and shelves for the same people.
   **So the question is one of the model before it is one of speed:** what makes 1,200 trading houses out of 870 for the same people, and would a country with half as many differ in anything that anybody sees?

**A hundred shelves for each house.** On New Year's Day 1836 the 1,224 trading houses have 122,000 shelves for 790,000 people, one for every six or seven, and think about 17,500 of them a day: the largest single step there is, a seventh of all work. 17 in 100 are empty and sell nothing.
Of what is called a works 1,058 were flats, 3,250 stood empty or in ruins and some 3,900 were open (0.18.16 and 0.18.17 have mended the first two), and those that are open sell a tenth to a fifth of what their founders thought (`what-founders-promise.md`). These two are one question: **why does everybody begin so much more than there is custom for?**

## Rows of the dead

Of building plans 78,684 rows stand for 2,582 that are not over, of firms 24,203 for 3,830, of works 15,223 for 4,455, of groups 14,396 for 1,259, after forty years. To go through them is cheap (a list of the living in `works` brought nothing at all).
What was dear each time was somebody who searched the whole list **for each of many questions**. Found and mended on 30 December, always with the same history: the accounts of all that was ever built, read for each new plan; a yard's orders, searched for each payment; every street of a town,
measured for each dead works that is for sale. Whoever looks for more of them: hold two ages of one country together, step by step (`run --stopwatch --work` with `--take-up` of both), and look at what grew.

## Heaps: one tip instead of sixty thousand beds

A house that is taken down leaves a heap, and `world/weighed.rs lay_open` makes of each heap a bed of its own for every thing that can be had from it: gravel, clay, limestone, bricks, timber, scrap iron and copper, tin, lead. In 1836 that is
12,155 beds of gravel with two tonnes in the middle one, 9,734 of firewood, 5,799 of limestone, 5,172 of clay, beside 380, 0, 107 and 216 real ones; in 1885 twice as many. They are walked through by founders (mended in 0.18.15), by whoever goes
through heaps by hand (`works/commons.rs`), by whoever keeps account of what is known below the ground (`knowing/below.rs`), and they fill a kept game.
**A town has a tip or two for each of its quarters, and rubble is carted there or used again next door.** One heap for each quarter, with the same things in it, would be a hundredth of the beds, and would be worth a works. That is also the
place for Stella's wish that the last tenth of all scrap be dearer to have than new metal (OPEN.md): thinner heaps are dearer, as in a mine.

## What was tried and brought nothing

A waiting thread for each of the nine parts (worse), smaller pieces inside a founder's round (worse), a list of the living works and firms (nothing, and by some slip another history), an index for the places of heaps (nothing), the newer instructions of processors since 2013 (one or two in 100),
more than twelve threads (nothing). **A build that goes by what a training run did** (`llvm-tools`, `-Cprofile-generate`, `-Cprofile-use`, trained on 1815 and 1757, judged on 1790 and 1836, three pairs side by side): the same history and 2.5 in 100
less time, every time. Each version would have to be built twice on three systems and live some days in between; not worth it as long as single faults bring as much. Of ten guesses that night seven were wrong. **The film shows in a minute what a table of means hides:** one step that sits there alone for ninety thousandths of a second, once a month.

**Added in the afternoon of 30 December:** the question "what would it fetch if I came with so much of it?" is asked in three places and answered wrongly in each: founders, by-products, new lines. The numbers are in `what-founders-promise.md`, `whose-ground.md` (at the end) and `what-lines-promise.md`. It is the best candidate for the first shared question.
