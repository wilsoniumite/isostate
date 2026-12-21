# The butterfly: how far the smallest change moves a region

Not a rule: a ruler in the core's examples (`examples/butterfly.rs`), which
changes nothing in the game. It turns "is the market stable?" into a number,
and says whether two histories of one region, one edited and one left alone,
can be compared at all ([designs/twin.md](../designs/twin.md), piece 1).

## How it works

```bash
cargo run --profile work -p isostate-core --example butterfly -- 7 half 1800 1900
cargo run --profile work -p isostate-core --example butterfly -- 2 half density=9.08 1800 1900
```

1. A game of the planet and start is played to January of FROM (with the
   island's settings given, `density=9.08` the thin half start).
2. From that moment copies go on to TO beside the untouched game, two at a
   time on threads of their own (`at-once=N`):
   - **the controls**: a clone of the game (`Game::clone`, a copy in memory),
     and the game written as a save and opened again (`save::write_file`,
     `open_file`). Each must stay the untouched game to the byte, read as
     its save's bytes (`state_file`) at every year's end, with the seconds its
     measures took on the clock set to nothing (the books' `seconds`, the
     road courses' and the railways' `secs`: two copies played alike differ
     in them, as `tests/threads.rs` found);
   - **the butterfly** (`coin`): the households' purse of the largest town
     multiplied by 1 + 2⁻⁵², the smallest factor that changes a purse at all
     (one unit in the last place). The edits by hand cannot move a coin from
     one purse to another; `Edit::Money` multiplies a purse;
   - **two real changes, for scale**: the rent dividend at a quarter by head
     (`law`, the Laws tab's `rent_by_head`), and the largest town's people
     up by a hundredth (`people`).
3. Each month of the first three years (`watch=`), each part of the state is
   fingerprinted, so the run says in which month each part first differs
   from the untouched game's.
4. By decade, for each copy against the untouched game: the relative
   difference in the people, the wage, what the wage buys (the chart's real
   wage, `observer::wage_series`), grain's price, the works standing and the
   largest town's people; the share of (town, good) prices that differ by
   more than 5% and by more than 20% (a price standing in one and not the
   other counts as both); the share of works, a method on a square, that
   stand in one and not the other; and the towns.
5. One line at the end, the ruler's reading: at 10, 25, 50 and 100 years,
   the butterfly's difference in people and in what the wage buys, beside
   the law's.

It prints too what a region weighs (in memory, as its save's bytes stand,
and packed on disk) and how long a clone, a save and an open take.

## What it showed

(Filled in below with the numbers of 21 December 2026.)
