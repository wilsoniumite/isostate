# Ideas on history's schedule

Written on 19 December 2026 by Claude, and built the same day on the branch `thresholds`. The rule's page is [rules/tree.md](../rules/tree.md).

## Why

Stella, 19 December 2026:

> "I was thinking that we might want to just make technology mostly exogenous. Like just have a schedule when things are discovered… of everything that I'd want to pin, I'd want that to be pinned. With that said, I still think like one could force, like, you can't discover something if you just simply don't have the precursor, you haven't been like using the precursor. I also think maybe the discovery could be localized to a town that's producing a lot of the precursor."

Before this, an idea was found once the region had made so many loads of the goods of its practice: matter's 8,000 loads of machinery or 15,000 of the practice, the tree's years of the region's own making in 1750 ("x28" of coal), and science's lag of 27.69 years from parent to child after that. Counts read a region's size, not what its people knew. Over the six histories of planets 1 to 3 to 2050, 530 ideas came more than 40 years before history's year on main and 774 on the thresholds branch: nylon in 1804, a chat model in 1893. The lag that was tried against it sent the germ theory to 1916 and antibiotics to 1992 on the median. Settled hunger after 1900, part of the slowest year and a colony's canal of 1751 traced back to early ideas (DEVLOG.md, 19 December).

## The rule

1. **History's year is a floor.** Every idea not known in 1750 carries history's year: `crates/isostate-matter/data/abroad_history.toml`'s, with its source, where it has the idea; else the first decade of matter's row (or, for a works that waits on its first buyer, the buyer's); else the year the tree's entry aims at. The export writes them as one table, `[history]` in `data/matter/content.toml`, which a sandbox may edit as one. No number is drawn for an idea before its year. An idea may be late, never early.
2. **Precursors in use.** After its year a region finds an idea only when its parents are known on the island and every good of its practice (`uses`) was made in the region in the year just ended. The goods are named, never counted: coal and iron for the engine works, cloth for the mule, machinery, electricity, cloth, iron or tools for matter's ideas by their group.
3. **Take-up.** Once ready, an idea is found at the one chance, 0.18 a year: half within 3.9 years, nine in ten within 12.8.
4. **Found in a town.** It is found in the town that makes most of what it waits on: the goods it uses and the output of each parent that is a works, each read as the town's share of the region's making, so that coal by the million does not drown glass by the load. Where the region makes none of them, the town that knows its parents best. That town knows it at 0.25, and it spreads as before (`tech::diffusion`).
5. **The world's pace.** `tree.pace` moves every floor at once by a number of years: 0, history's own, in the game; -20 a world twenty years ahead. It is kept with the other settings and has no control on the screen. It is the later unpinning: a world that runs ahead of history, or behind it, by one number.

Science's lag (`tree.lag`, `LAG_YEARS`, choices.toml's `[lag]`) is gone: history's years now say what the lag said, for every idea and each century, where one mean of 27.69 years said it for all. The counts are gone too: matter's `[discover]`, the tree's "xN" in the game, and the compile's 40 years of cloth for the mule. The content of the game is refused if an idea not known at the start still waits on a count (`tree::lay_all`), and the export refuses a count, since `uses` holds no number. The tests' thirty goods keep their thresholds, with `tree.causes` off.

## The scale, and why it is one

The brief asked for a fixed scale for "in use": per head, or a count of works. The scale is one: a works, a field or a mine made more than a crumb of the good in the year (`prices::UNIT_CRUMB`, a hundredth of a load). Claude's reasoning:

- The year holds the pace now. What the precursor test must say is the cause, whether the thing is there at all, which is Stella's "you haven't been using the precursor". Any scale above one is a number picked by hand that a region's size reads, and that was the fault of "x28".
- Per head was tried on the switches branch for sums since the start, and larger peoples found more, not fewer (BACKLOG.md, "No switch born off").
- A count of works above one would hold a colony back by its size: honest for a canal, which wants a trade, but not for an engine, which a colony with a pit could build (the first Newcomen engine in America pumped a New Jersey copper mine in 1755, from memory).

**Parents are a gate when known, not when in use.** A parent that is a works is read for the town, not for the gate. Its works may wait on its child for a buyer, as copper wire waited on the telegraph (export.rs keeps such rings out of the parents), and a gate on its output would hold both for ever.

## The chance, from the adoption lags

Comin and Hobijn measured the years from an invention to its first use in each country: 45 years on the mean over 15 technologies and 166 countries ("An exploration of technology diffusion", American Economic Review, 2010; its abstract, read). A region with the precursors in hand is among the first users, not the mean. Fink, Menéndez and Raffo extend the series to 31 technologies and 139 countries ("How do new technologies diffuse?", WIPO working paper 91, read), and their Table 1 gives the percentiles: over the 31, the first percentile's lag has a median of -2 years and the tenth percentile's a median of 12 (17 for the 18 invented before 1950). The game's 0.18 a year puts half of all finds within 3.9 years of the day they may come and nine in ten within 12.8: between the first users and the tenth percentile, where a region with the precursors stands. The number was not changed; it is now read, where it was picked by hand.

## What it trades away

- **A region can lag history, never lead it.** A region rich in coal and engineers finds nothing sooner than Britain did; what it does better shows in what it makes of an idea, not in when it has it. That is the trade, and it is meant.
- An idea's year no longer answers to the region's own economy, only its lateness does. The ideas that wait on a scarcity or a trade, not a good, are found in the first years: managed woodland (history's 1600: the woods cut out) and the canal (1600: a heavy trade). Whether woods are planted and canals dug is their own rules' reckoning.
- Lateness comes from parents. Matter's rows are decades and some are late: sulphuric acid's row is of 1860, so the alkali works, history's 1791, waits until the 1860s, and sheet glass and the germ theory after it. A line in `abroad_history.toml` with its source mends each such parent.

## Not this piece

Spreading town to town along the roads, so that the map shows an idea moving out from its finding town, is a map layer (BACKLOG.md).

## Measured

Played on 19 December 2026, planets 1 to 3, both starts to 2050 (the devlog of that day has the whole table):

- Ideas found before history's year: main 403 of 958, the schedule none of 1,230. Every idea of the game is found by 2050 on every history.
- Years after history's year, the median and the ninth tenth: matter's ideas 6 and 23, the tree's 7 and 46. The latest on a settled start are the alkali works and the soap works, on sulphuric acid's row of 1860, and the textile mill, on the power loom's of 1830.
- Medicine, median of six histories (history's year): the germ theory 1879 (1865), the central station 1894 (1879), antibiotics 1939 (1935), modern medicine 1965 (1962).
- The engine, the railway and farm machinery come at their years, decades before main's islands found them, so the settled region is richer sooner and has fewer children, and canals are half main's as the railway takes their trade.
