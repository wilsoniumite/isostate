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

### How often (21 December 2026)

A save protects the player's time, and the player's time is the clock's, not the game's years. At Fastest a year of 1900 takes 5 to 9 seconds and its save 20 seconds of a processor, so a save each January kept the keeper always at work and a whole copy of the game, about a gigabyte in 1900, always in memory, with a second waiting behind it ([memory](memory.md)). Since 21 December 2026 the game is saved:

- at a year's end, once two minutes of the clock have passed since the last save (`live::AUTOSAVE_EVERY`, picked by hand);
- when the clock is stopped after months played unsaved, so a game paused on a decision is saved at once;
- after every edit by hand, kept to wait or carried out, and every take back;
- as the game is left.

The game is copied for a save only when the keeper is free: a save asked for while another is being written is owed, and the game's thread copies the game for it once the keeper is done, as the game then stands, which holds all the owed save would have. So no more than one copy is held besides the game. An owed save is meant to stand in the month it was copied, mid-year as often as not: a save opens in the month it was left, and the year's end it was owed for is in it. The two earlier saves kept beside the latest are kept a stretch apart, not a year apart. The tests' table saves every year's end, to wait on each.
4. **Opening.** Straight into the month it was left. A save made by another version opens if every part can be read. If not, the game says so in one sentence.
5. **One test holds it all:** save in any month, open, play five years, and compare with the game that was never closed. Both starts, at 1751, 1800 and June 1800, and once at 1900 by hand.
6. Then delete the replaying: `save::load`'s months, "drifted", the waiting card and its words.

## Done when

A game from 1950 opens in under five seconds, a colony of 1900 is under 100 MB on the disk, and the test above passes.

**What it opens up:** playing a long game at all, *What if* (two worlds from one edit are two copies of the state), and judging a change at 1900 without playing to it first. It also means that a save no longer depends on two machines working out the same history, so a difference between machines becomes a fault to look into and no longer a danger to somebody's game.

## Built

The first piece, on its own branch, December 2026.

- `state_file.rs` keeps every part of a game by the `keep!` macros. A struct is kept by naming its fields, so a field added and not named does not compile. Numbers are kept as their bits, so a game opened is the game that was left, to the byte. The tests in `tests/state_file.rs` save both starts on planet 7, open them, play five years and compare state, books and news with the game never closed: 1800 runs with the gate, 1751 and June 1800 wait behind `--ignored`.
- The file is a readable head, a small picture, and blocks. In place of a block for each closed year, the state is cut where its own bytes say (a rolling hash), so a block whose bytes did not change since the last save is copied and not packed again. It needs nothing to know which parts are closed. Each block carries its checksum, and a damaged save is refused with a sentence.
- Measured on planet 7, from landfall: in 1900, 1.1 million people, 1,060 MB of state packs to 130 MB in 2.4 s, and opens in 0.6 s. In 1950, 267 MB, written in 3.9 s, opened in 1.2 s. A year on, about half the blocks are copied.
- What a game is kept as is pinned: each kept struct describes its fields by name and type (`state_file::Shape`), their fingerprint stands beside `LAYOUT` as `SHAPE`, and a test fails, saying what to change, when a kept field is added, taken away, moved or retyped. A save's head carries the fingerprint, and one of another is refused in a sentence.
- Saving runs on a thread of its own from a copy of the game. One copy waits at the most: a save asked for while another is written takes the place of the one that waited. A save's head carries the mark of its list of edits, so that a game taken back and given another edit in the same month sets the first aside, as the list of edits did before.
- The viewer opens a save straight to its month, and takes the past years from the run's record, read from memory. Its board is the board of the game that was watched, to the bit, and the two viewer tests that hold it run with the gate: the viewer's own rows come from the years the state keeps, the trade between towns from the books, the news with the simulation's own weights. Mending them found one fault in the game watched: a works that closed before it was first told of was shown standing for ever.
- The works' ground is laid out as before, to the bit, but in seconds: the lots of a cell are kept in buckets by place, and the cells are laid out side by side. A game opened lays out every works there ever was at once: 1800 took 60 s and takes 2; 1900 took more than ten minutes and takes 10 (18 in 1950). The colony's capital has had ten thousand works on one square by 1900, all but fifty of them with no ground of their own, and it is the last to finish.
- **Not met: opening in five seconds.** Measured on 18 December, from the program's start to its first picture: 1900 in 30 s (the game and its board 5 s, the works' ground 10 s, the first scenery 4 s, the rest the window's own start), 1950 in 56 s (11, 18, 9). The next steps: build the board from the record without packing it into a file's bytes first; lay out the cells away from the window's thread and draw the works as their cells are done; or keep the works' ground in the save beside the state.
- **Not met: under 100 MB in 1900.** It is 129 MB, most of it the books (46 MB packed) and the record (25 MB). Deflate's ninth level gives 129 too, and shuffling the bytes of the numbers, or taking each from the one before, makes it larger (139, 155). What would help is to keep the closed years of the books and the record as differences from the year before, where most of a year is the year before, or to make the books' dense tables sparse in the game itself.

- **Layout 29, the books sparse (books-sparse, 21 December).** The books' two large tables are kept as their first year and what differs from it, and their flows and uses a column at a time ([memory](memory.md), "The books"). The save of the default game in 2000 went from 422 to 398 MB, 1900 from 209 to 195: the noughts had packed to nothing already. **A save of the layout before opens**: `state_file::LAYOUT_BEFORE` and its fingerprint `SHAPE_BEFORE` are read too, a part kept otherwise reading its old form by `Reader::layout` (`accounts::Hist`, and `Flow` and `Use` by rows); one two layouts back is refused as before. The next layout that changes a part moves `LAYOUT_BEFORE` and `SHAPE_BEFORE` to the layout it follows, and reads that part's old form where it differs. `tests/state_file.rs` writes a game in the layout before (`state_file::write_before`), opens it and plays both five years.
- **Not met: under 200 MB in 2000.** The books are 200 MB of it packed, numbers and not noughts: the flows between towns 82 MB, the goods 54, the uses 32, the methods 31; then the record 45 and the paths' costs 19.

## To finish

Done on 18 December 2026. `save::load`, `load_on_test_land`, `Loaded` with its "drifted" and refused orders, `Game::save`, the old JSON `Save` and its words are gone from the core, and a save is opened only by `open_file`. A test that played a game's orders again to see the same game opens a save instead (`tests/again.rs`, `opened`). The few that hold that the same orders on the same land make the same game give the orders again with `again::given`, which lives in the tests alone. The tests that only read old JSON saves went with them.
