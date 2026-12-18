# Saves that keep the world

The first piece of the road. Nothing here is built, but the hard question was answered by a probe on 12 November 2026 (in the tag v0.6.0: `docs/probes/dx-save-state.md` and `crates/isostate-core/examples/save_state.rs`).

## Today

A save is a list of the edits made by hand. Opening it plays every month again from 1750. On the 300-goods game a settled save from 1905 takes about ten minutes to open, and any change to a rule turns an old save into a different history. Anything that plays a long game waits on this.

## What we know

- The probe wrote the whole state to bytes and read it back. Played on ten years, the game was the same to the last digit. Reading was about a thousand times quicker than playing again.
- Nothing needs working out again on loading, and nothing may be: the paths between towns, made again from the same ground, came out different.
- JSON will not do. The state holds infinities and is mostly long lists of numbers.
- Three things stood in the way: the random streams hide their state (the `serde` feature of `rand_pcg` shows it, with no new crate), the books keep private fields, and the list of fields was kept by hand.

## What it weighs

Measured on 17 December on the colony of planet 7, each part packed by zlib at its fastest, on one thread:

| | 1800 | 1900 |
|---|---|---|
| People; works open, and ever | 78,000; 8,000, 8,800 | 1,106,000; 86,000, 136,000 |
| Written as it stands | 245 MB | 914 MB |
| Packed | 28 MB | 112 MB, in 5 seconds |
| of that, closed years: the books, the record, the series, the news | 8 MB | 69 MB |
| of that, the living state | 20 MB | 43 MB |

The books' rows of trade and of what each method used come on top: 17 MB unpacked in 1900. A copy of the whole game in memory takes a quarter of a second in 1900 and half a second in 1950, when the colony has 2.4 million people and 129,000 works. So an autosave can copy on the simulation's thread and pack on another.

What is large and why:

- **The books** (31 MB packed in 1900) keep a dense table of every town by every good by 22 columns for every year, and most of it is nothing. They kept a row for every works in every year too, until 17 December: that was half of them, and no screen read it.
- **The record** (26 MB) is the map's own history, for going back in time.
- **What each good costs to bring to each square** (`State::delta`, 14 MB) is a price list by 315 goods and 9,600 squares. It is worked out from the roads. Whether it comes out the same to the bit when worked out again has to be tried before it is left out.
- **Why each works was founded** (`f_reason`, 7 MB) is kept for closed works too.

Counting the shops ([works](works.md), W2) will take most of the works' part away.

## To build

1. **The picture of the world.** One module in the core, `state_file.rs`: a small writer and reader for numbers, strings, lists, options, maps and the state's structs, every number as its bits. A field left out must not compile. Everything a run needs goes in: the state, the random streams, the books, the record, the news, the rules it was begun under, and a copy of the content, so that a later "Edit physics" world can be opened too.
2. **The file.** A short readable head (game version, planet, region, name, date, people, a small picture), then the two parts packed: the closed years, a block for each, and the living state. A closed year never changes, so its block is written once and copied as it is from then on. Only the living state is packed anew. That keeps an autosave in 1900 to about 45 MB of work. Saves have names the player gives. The old list of edits stays inside it, for the undo and for a note of what was done.
3. **Autosave** each January, on a thread of its own, without a hitch on the screen. The last three are kept.
4. **Opening.** Straight into the month it was left. A save made by another version opens if every part can be read. If not, the game says so in one sentence.
5. **One test holds it all:** save in any month, open, play five years, and compare with the game that was never closed. Both starts, at 1751, 1800 and June 1800, and once at 1900 by hand.
6. Then delete the replaying: `save::load`'s months, "drifted", the waiting card and its words.

## Done when

A game from 1950 opens in under five seconds, a colony of 1900 is under 100 MB on the disk, and the test above passes.

**What it opens up:** playing a long game at all, *What if* (two worlds from one edit are two copies of the state), and judging a change at 1900 without playing to it first. It also means that a save no longer depends on two machines working out the same history, so a difference between machines becomes a fault to look into and no longer a danger to somebody's game.
