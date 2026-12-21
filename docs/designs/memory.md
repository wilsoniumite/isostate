# What the game holds in memory

Measured on 21 December 2026, on main at d27d1e04, by the piece `memory`. The default game is planet 7, half settled, played with no window at the fastest the simulation goes. *Own use* is what the program's code holds, counted by its allocator (`diagnostics::in_use`, the script's `memory` step). *Private* is what the system says the program has taken: own use, the graphics driver's memory, and what the heap keeps for later. The peak is the highest private bytes between two marks, sampled every five seconds from outside.

## By decade, from outside (the default game, before the mends)

| Year | Own use | Private | Peak private since the last mark | Working set |
|---|---|---|---|---|
| start | 2.71 GB | 4.92 GB | 4.56 GB | 1.72 GB |
| 1760 | 2.77 | 5.10 | 5.80 | 2.21 |
| 1800 | 3.01 | 5.71 | 7.26 | 2.92 |
| 1850 | 3.40 | 6.38 | 8.04 | 3.55 |
| 1900 | 3.78 | 7.19 | 8.90 | 4.43 |
| 1920 | 3.96 | 7.73 | 9.27 | 4.78 |

**The game does not grow half a gigabyte a year.** Played from 1750 its own use grows 6 to 10 MB a year, and its private bytes 12 to 25. It *stands* high from the first frame, and it *spikes* about 2 GB above where it stands. The +2.1 GB in four years measured on `smooth` came after a game was opened from a save of 1900. Opened from a save, a game gains 0.9 GB of its own in its first ten years, which is not a year's growth. The books' history (`accounts::Hist`) is read back with room only for the years it holds, and its next year asks for room to 2050, about 0.57 GB, as a game begun in 1750 does at its start. The run's holds are laid out for 301 years again at the first year that comes (0.19 GB). Most of that room is not written before its year: the system counts it as taken, but it is not in the working set.

The Thin country (`--island density=9.08`) stands where the full one does: 2.73 GB own use and 5.06 GB private at its start, 2.99 and 5.90 in 1800, 3.10 and 6.08 in 1825. What is held is nearly all laid out by the region and the years, not by the people.

## By owner, from inside

**The core alone** (`cargo run --profile work -p isostate-core --example memory_weight -- half 1751,1800,1900`): 0.91 GB private at its start; 1.07 in 1800, 1.43 in 1910 and 1.45 in 1920, about 3 MB a year. A game played to 2050 opens with 1.40 GB, not 0.83: the books' dense tables are reserved for every year to 2050 when the books open (`accounts::Hist`), which the system counts as taken though nothing is written in them yet. The parts of the game as they stand, in 1920:

| Part | MB | A year, about |
|---|---|---|
| the books (`st.acct`, its history shared between copies) | 616 | 3.7 |
| the gauges' years | 85 | 0.5 |
| the reckoning | 48 | 0.3 |
| the paths' costs (`st.delta`) | 38 | stands |
| the chronicle | 32 | 0.2 |
| the record's layers | 30 | stands |
| the squares | 25 | 0.1 |
| the world | 22 | stands |
| everything else | 338 | 1 |

**The window's own owners** (the `memory` step with `ISOSTATE_OWNERS`, 1825 on the Thin country, out of 3.10 GB own use): the run 448 MB (laid out for 301 years from the first: its holds 237, the header 61, the layers 52, the towns' builds 31, the traffic 29), the months' prices and wages 94 MB, the meshes in hand 89, the plots 66, the pictures 44. The rest, about 2.35 GB, is the game on the simulation's thread (0.5 to 1 GB), the planet the start page held, about 1 GB, which `smooth` lets go of when the game begins, and the renderer's own.

**Copies of the game.** The game's thread holds the game. Take back holds one more after an edit by hand. The keeper held the one it was writing and the one asked for meanwhile: at the fastest pace a year of 1900 takes 5 to 9 seconds and its save 20 seconds of a processor, so from 1850 both were always held, about a gigabyte each in 1900. That is most of the spikes. The run itself is copied for each year as it comes in (`game::arrive`), off the main thread, and the old one let go.

## What grows

- The books' history: 3.7 MB a year in 1900, reserved ahead in the core and shared between the copies. Every chart's reach back to 1750 reads it. It stays.
- The months' figures in the window (`live::Months`): every town's price of every good and its wage, every month, 3.5 MB a year in 1825 on the Thin country and rising with the towns. **Mended:** the last ten years are kept (`live::MONTHS_KEPT`), so the months hold about 50 MB at the most. A map of an older month shows its year's figures, as a game opened from a save always did for the years before it.
- The gauges, the reckoning, the chronicle and the squares: a few MB a year together. They stay.

## What was mended

1. **A save is copied only when the keeper is free.** A save asked for while another is written is owed, and the game's thread copies the game for it once the keeper is done. One copy at the most, not two.
2. **A save is made by the clock, not by the year** ([saves](saves.md), "How often"): at a year's end once two minutes of the clock have passed since the last, and at once when the clock is stopped after play, on an edit, and on leaving.
3. **The months' figures keep ten years.**

A save of 1900 opened and played to 1950 at the fastest pace:

| | main | the saves mended | and the months |
|---|---|---|---|
| processor seconds over the fifty years | 2088 | 1398 | 1293 |
| peak private | 11.18 GB | 10.83 | 9.91 |
| mean private | 8.76 GB | 8.34 | 8.09 |
| own use in 1950 | 4.44 GB | 4.41 | 4.05 |
| own use a year, 1910 to 1950 | 15.9 MB | 16.7 | 7.6 |
| the newest save at the oldest | 104 s | 176 | 176 |

The newest save is older at the worst because a year of 1940 and its save are longer than the early years'.

Before and after, the new default game from 1750 to 1790 at the fastest pace: peak private 7.53 GB before and 6.16 GB after; 449 processor seconds before and 297 after, for the same forty years; the newest save at most 108 s old before and 144 s after. The bound is the stretch, plus one year played, plus one save.

## The books (books-sparse, 21 December)

**What was.** The books' history (`accounts::Hist`) kept its two large tables, goods by town and methods by town, laid out whole for every town slot every year, and asked for room to 2050 when the books opened, about a gigabyte at the first frame, of which a game in 2000 had filled 808 MB, and most of that nought. A slot with no town in it still kept the price it stands at, three numbers a good, so the numbers that were not nought were half of them prices of empty slots.

**What is.** Each table is kept as its first year laid out whole, and of every later year only the numbers whose bits differ from that year's, with a bit to each column saying which (`accounts::Sparse`). The last complete year is laid out whole beside it, which every rule that reads last year's books reads, at no cost; an earlier year is laid out again when asked for, the same to the bit. Nothing is reserved ahead: the years put away grow in steps of an eighth (`accounts::room`). The goldens did not move.

| A save of the default game | 1800 | 1900 | 2000 |
|---|---|---|---|
| the two tables laid out whole | 162 MB | 485 MB | 808 MB |
| kept so now (`examples/books_sparsity.rs`) | 18 MB | 74 MB | 156 MB |
| the save before, on the disk | 78.9 MB | 209.3 MB | 422.3 MB |
| the save now | 74.1 MB | 195.0 MB | 397.7 MB |
| the save as it stands, before packing: before, now | 672, 531 MB | 1,270, 862 MB | 1,933, 1,284 MB |
| written, before and now (seconds of the clock, a busy machine) | 1.5, 2.0 | 4.2, 4.6 | 11.5, 6.1 |
| opened, before and now | 0.5, 0.5 | 1.2, 1.3 | 2.3, 2.6 |

The memory falls six times over, the file hardly at all: deflate packed the noughts to nothing already, and what is left are the numbers themselves, which are as many as they were. Of a save of 2000 the books are still 200 MB packed (at deflate's sixth level, `save_weight`): their flows between towns 82 MB, the goods table 54, the uses 32, the methods 31. Kept a column at a time, the flows and uses pack a little better (layout 29). Keeping each number as its difference from the year before (XORed with it) packs to 8% less, not worth a year laid out again from every year before it; keeping each table against the year before, not the first, would keep 125 MB in place of 156, at the same price.

**A save of the layout before opens** (layout 28, `state_file::LAYOUT_BEFORE`): its books are read laid out whole and kept sparse as they are read. `tests/state_file.rs` writes a game in the layout before, opens it, and plays both five years.

**The run's tables by town and good** (the window's `Holds`: made, price, sent, received, used, reckoned, 232 MB laid out for 301 years from the first year) now hold the years played and grow as they come; a year not yet played reads as nought, as before. The run at the first frame is 167 MB where it was 448.

## From outside, after (books-sparse)

The default game, planet 7, half settled, played at the fastest pace with no window, sampled as above (`ISOSTATE_OWNERS`, `.claude`'s sample script).

| Year | Own use | Private, the script's | Own use before | Private before |
|---|---|---|---|---|
| start | 1.58 GB | 3.76 GB | 2.71 | 4.92 |
| 1800 | 1.88 | 4.64 | 3.01 | 5.71 |
| 1900 | 2.74 | 6.28 | 3.78 | 7.19 |
| 1950 | 3.33 | 7.77 | | |
| the peak, to 1950 | | 9.36 | | 9.27, to 1920 |

The first frame is 1.16 GB lower, and 1800 and 1900 about 1 GB. The bar's first frame under 3 GB is not reached: the graphics hold 1.25 GB of their own (below), and the window's run, plots and meshes in hand some 0.4. Nor is the bar's never over 6 GB: the peak to 1950 is 9.4 GB, the spikes of a year and its save on top of what stands, as before. The window's run grows to 691 MB by 1950, its header (the news, the works' list) 326 MB of it, and the tables by town and good reach in 2050 what they took from the first frame before. 2050 was not played here (1950 took two hours beside the tests), and the Thin country was not measured again.

## The graphics (books-sparse)

At the first frame wgpu's allocator holds 1,246 MB of graphics memory, 1,085 MB of it in use (1,562 and 1,397 in 1800). What the pictures and meshes say of themselves (`script::graphics`, printed with the owners):

- **Pictures on the card: 171 MB**, 60 of them. The largest are the window's own: two 1920x2688 Rgba16Float targets (79 MB), one Rgba8 of the same size (20), one at half size (10); then 17 pictures of 512x512 (17 MB), a 480x672 of four layers in Rgba16Float (13), and the terrain's and overlay's of the region's size (5 to 7 each). None is kept at a size no view shows: the largest follow the window, and the region's follow its cells.
- **Meshes: 87 MB kept in hand** by 1,266 meshes at the start, besides what the card holds: 189 of the scenery's make (position, normal, two maps, colour; 870,000 vertices, 66 MB), 6 of the land's (12 MB), 661 of the plain coloured make (9 MB); 407 more were handed to the card alone. A mesh kept in hand after it is drawn is kept twice. Whether each of the 189 is read again after it is drawn (a pick, an edit, a year's change) is not known here, so they are left as they are and filed.
- **The meshes on the card: about 700 MB.** `ISOSTATE_GPU_BLOCKS` with the `memory` step now lists the allocations by name with their bytes, the largest first. At the first frame: the meshes' vertex slab 511 MB, their index slab 129, two more vertex slabs 57 and 18; the pictures 175; the sun's shadow map 48, the lamps' 24; the window's targets, the depth and the screen-space shading's about 60 together. Bevy keeps meshes in slabs of up to 512 MB that grow by half again and never shrink; tried with slabs of at most 64 MB, they came out full, eight of 63 MB, and the allocator held 1,372 MB in place of 1,246. So the slab is not room kept empty: some 500 MB of vertices of the scenery are on the card, most of them meshes handed to it alone. That is the scenery's detail, the look's, and it is left as it is, filed.

What is a matter of the look (shadows, the window's sampling, the scenery's detail) is left: the look is Stella's.

## What remains

- **The standing memory.** Mended in part (books-sparse, above): the books reserve nothing and the run's tables by town and good grow with the years. Still laid out for 301 years from the first: the run's layers (52 MB), builds (31), traffic (29), towns' ground (17), series (15) and header; these are read by index in many places.
- **The graphics' 1.6 to 2 GB** in private bytes is the driver's.
- **The bar.** The default game stays over 6 GB private from about 1850, and Thin never comes under 2 GB. A player with 8 GB should expect the game to hold 5 to 7 GB, on either country.

## The save's 168 MB

year-fast laid it out by part. A save of 1900 is 1.26 GB before it is packed, and the books are 573 MB of that. Its pack level went from 6 to 1 on that branch, so a save of 1900 now costs 4.4 processor seconds where it cost 19.7. Nothing of the save's layout changes here.
