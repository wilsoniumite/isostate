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
5. With several coins (`edit=coin1,coin2,...`, the K-th largest town's
   households' purse each), the band: least, median and most of the
   coins' differences by decade, the spread of one history's real wage, and
   how many histories a 10% difference needs; and for the coin that parted
   most, the first year its wage differs by 2%, the towns that differ most
   that year and the news of that year and the two before in one history
   and not the other.
6. One line at the end, the ruler's reading: at 10, 25, 50 and 100 years,
   the butterfly's difference in people and in what the wage buys, beside
   the law's.

It prints too what a region weighs (in memory, as its save's bytes stand,
and packed on disk) and how long a clone, a save and an open take.

## What it showed

Played on 21 December 2026, the half start from 1800 to 1900: planets 7 and 2
at the full default (England's density) and planet 2 thin (`density=9.08`),
two histories at a time on a machine shared with many other builds.

**The controls are nothing.** On planet 7 a clone and a saved and opened
copy were the untouched game to the byte at every year's end to 1900, read
unclocked. Read with the clock's seconds, both differ from the first month,
in the books' `seconds` alone. Opened again from its save, the ruler's planet
7 plays every figure of its first run again.

**The butterfly.** The largest town's households' purse times 1 + 2⁻⁵²: about
a billionth of a pound, 3 × 10⁻¹⁷ of the money in the three purses of every
town. It reaches the books and the debts in the first month, the works' cash
in the third, the prices, the works' output and the merchants' and landlords'
purses in the eighth (32 parts of 253), the land, the roads and the ages at
the year's end, the wage in the eighteenth month and the people in the
twenty-fourth: everything creeps, through money to prices to works to land.

The relative difference against the untouched game, a year's reading (and
the difference of the ten years' means ending there):

| Years from 1800 | | 10 | 25 | 50 | 100 |
|---|---|---|---|---|---|
| Planet 7, full | butterfly, people | 0.00% | +0.53% | +0.33% | −0.39% |
| | law, people | +0.65% | +1.85% | +1.10% | +2.23% |
| | butterfly, what the wage buys | +0.01% | +11.2% (+2.3%) | −0.05% (−0.5%) | +17.5% (+18.0%) |
| | law, what the wage buys | +2.7% | +2.9% (−0.1%) | −3.9% (−3.5%) | +15.3% (+10.6%) |
| Planet 2, full | butterfly, people | +0.20% | +0.86% | −0.20% | +1.10% |
| | law, people | +0.87% | +2.06% | +4.76% | +7.05% |
| | butterfly, what the wage buys | −1.0% | −1.0% (+0.8%) | −0.7% (0.0%) | +14.2% (+15.1%) |
| | law, what the wage buys | −0.8% | −2.5% (+0.3%) | −4.4% (−3.0%) | +2.4% (−1.5%) |
| Planet 2, thin | butterfly, people | +0.12% | −0.31% | −1.47% | −2.34% |
| | law, people | +0.98% | +1.86% | −0.34% | −0.69% |
| | butterfly, what the wage buys | +1.9% | −0.7% (−0.4%) | +4.9% (+1.5%) | −1.4% (+0.5%) |
| | law, what the wage buys | +1.3% | −2.5% (−0.9%) | +4.6% (+2.3%) | −8.0% (−7.5%) |

What it says:

- **The people hold.** The butterfly moves them by 0.0% to 0.5% on planet 7
  and up to 1.1% on planet 2 in a century; the law by 1% to 2% on planet 7
  and 5% to 7% on planet 2. At the full default a law's effect on the people
  stands out of the weather; on the thin start (butterfly −2.3%, law −0.7%
  at 100 years) it does not.
- **What the wage buys holds for about fifty years, then not.** The ten
  years' means stay within 2.3% for the butterfly to 1850, where the law
  moves them 3.0% to 3.5%; a single year's reading swings with the region's
  own year to year (a median of 2.9% a year, a tenth of years over 6.6%, on
  planet 7), so a year's reading at 25 years is the swing's phase. By 1900
  the butterfly's ten years' mean is 15% to 18% apart on both planets at the
  full default, as large as the law's or larger.
- **The map does not hold.** By 1900 77% of the works (a method on a square)
  stand in one history and not in the other, 35% to 40% of the (town, good)
  prices differ by more than a fifth, in the butterfly as in the law; the
  butterfly's largest town is 36% to 103% apart in 1900 (planet 7's 125% in
  1889). The works standing differ by 2% to
  5%: as many works, on other squares.

So a twin's line can carry a law's effect on the people, and on the wage for
a few decades; past about fifty years, and on any map of where, one twin is
weather, and the honest picture is a band of several (designs/twin.md, "What
I weighed and left"). Why the wage parts late was not traced: the largest
town's swing (planet 7's +125% in 1889) says one city grows in one history
and not the other, likely a decision that flips and is kept.

**What a copy costs** (planet 7 in 1800, 1.38 million people): 403 MB more
in memory for a clone, 583 MB as its save's bytes stand, 65 MB packed on
disk. A clone takes 0.10 to 0.18 s, a save 1.3 to 2.2 s and an open 0.3 to
0.6 s by the clock on a busy machine (planet 2: 413 MB, 73 MB on disk, a
save up to 10 s and an open up to 3.6 s when the machine was most crowded).
A history's year cost 5 to 6 processor seconds with the ruler's own reading
(each part's bytes each month of the first years, and each year's whole game
for the controls).

## The band: seven coins

Played on 21 December 2026 on main as it stood at d27d1e04 (the metals'
routes; the region's 1800 differs from the table's above: 1,405,354 people
in 13 towns): planet 7, the half start at the full default, from 1800 to
1900, the untouched game, a coin moved in each of the seven largest towns'
households' purses (`edit=coin1,...,coin7`) and the rent dividend at a
quarter by head. Each coin against the untouched game, least / median /
most of the relative difference:

| Year | People | What the wage buys | Goods made |
|---|---|---|---|
| 1809 | −0.03% / +0.02% / +0.08% | −2.0% / +0.4% / +1.3% | 0 / 0 / 0 |
| 1829 | −0.56% / −0.51% / −0.13% | −6.1% / −4.3% / −1.8% | −1 / 0 / 0 |
| 1849 | −0.10% / +0.81% / +1.42% | −3.0% / +0.8% / +5.8% | 0 / +1 / +1 |
| 1869 | +0.03% / +1.09% / +2.46% | −2.6% / +1.1% / +6.5% | −2 / −1 / 0 |
| 1889 | −0.07% / +1.58% / +3.01% | −15.1% / −4.8% / +22.8% | −3 / 0 / +2 |
| 1900 | +0.27% / +1.88% / +2.78% | −15.2% / −5.3% / +8.7% | −4 / +1 / +2 |
| The law, 1900 | +4.58% | −5.9% | |

(The share of the people in towns of 10,000 or more was read too, and is
no measure at the full default: every town of planet 7 is over 10,000 from
1800, in every history.)

**How to read it.** The untouched game is one draw of the weather like any
coin: here the seven coins stand +1.9% in people at the median against it
in 1900, so the band's middle is not nothing. An edit is told from the
weather only where it stands outside the band: the law's +4.6% in people
does, by 1.8 points; its −5.9% in what the wage buys stands inside a band
of −15% to +9%. Over the last ten years' means, one history's real wage
lies 10.2% from the eight histories' mean (their standard deviation), so a
difference of 10% between two groups of histories stands two standard
errors clear only with **nine histories on each side**; one history beside
one other tells a 10% difference at a hundred years from nothing at all
only by luck.

## Where the wage parts

The coin that parted most (the fifth largest town's, +16.4% in the ten
years' mean of 1891 to 1900) first differs by more than 2% in what the wage
buys in 1819, and parts for good from 1847. In 1817 the untouched game
founds a town, Ormbourne, and the coin's history does not (its district
held 109,580 people at its founding, counted in its market area without
anybody moving; 11,335 moved in during its first year:
[designs/who-moves.md](../designs/who-moves.md)), the
railways promoted in 1819 run to Stratborough in the one and to Salby in
the other, and a canal opens from Melness in one alone. By 1847 the towns
have traded places: Marheath 161,000 in the coin's history and 65,000 in
the untouched game, Kelthorpe 49,000 and 128,000. In six of the seven coins
the count of towns first differs before the wage parts by 2% (in 1806 or
1817; the seventh in 1825, after it): the lump is a town founded in one
history and not the other, and the ways and works that follow it. That is
a finding about the market, filed in the backlog.

## How long it takes

The region played to 1800 costs 90 to 130 processor seconds (two to ten
minutes by the clock); a history of a hundred years, 4.4 to 6 processor
seconds a year with the ruler's own readings, which is 7 to 17 minutes by
the clock on a quiet machine and 25 to 50 on a crowded one. Each history
holds about 400 MB, and the ruler holds the game at FROM besides, so nine
histories two at a time need about 2 GB; `reuse=yes` opens the save of an
earlier run at FROM in place of playing to it. The band above, nine
histories two at a time: 4,025 processor seconds, about 45 minutes.
