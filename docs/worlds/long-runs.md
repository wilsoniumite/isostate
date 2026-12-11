# A thousand years

8 December 2026. Stella's ask: force the time out, a thousand years, as a test
of long-term stability. Every run here is 1750 to 2750 under the game's rules
with six families, on the worlds' build of 8 December (on main from 10
December); `crates/isostate-core/tools/long_run.py` reads them by the century,
and since 10 December the works' table from the sweep's facts.json (the places
taken, `works_slots_used`, of `F_max` in the run's own parameters).

## The game and the steam world

Regions 7 and 22, each under the game's rules and as the steam world
(`data/worlds/steampunk`), two at a time.

**The code holds.** No run fails. A thousand years take 290 to 345 s on the
clock, two at a time, less than four times a run to 2050, since the people
thin. The works' table never comes near its 60,000 (`F_max`): 7,100 to 13,900
slots are used, since fewer people found fewer works. The books balance, but
their worst month's error grows twentyfold with the sums (goods 4.1e-9 in the
game's runs, against 2.2e-10 in the runs to 2050), as money grows its 1.75 per
cent a year to 1.2e14 and the money wage to between 1e10 and 4e14. Nothing
reads a byte of the calendar in a sweep; the record's year a square joined its
town (`BUILT_YEAR0`, a byte from 1645) was not tried, since a sweep writes no
record.

**The people empty the region.** From about 2050 they fall by 0.58 to 0.62 per
cent a year, every century, on all four runs: from a peak of 0.82 to 1.07
million to 10 to 12 thousand in 2750, below a tenth of the peak from about 2390.
The rates have come to rest and the numbers have not. Region 7 under the game:

| year | people | children a woman | births a thousand | deaths a thousand | life at birth | years of school | real wage | in towns |
|---|---|---|---|---|---|---|---|---|
| 1750 | 135,000 | 4.16 | 31.1 | 32.4 | 31.3 | 2.0 | 1.02 | 0.32 |
| 1850 | 250,000 | 4.77 | 33.7 | 20.4 | 44.0 | 2.6 | 3.22 | 0.48 |
| 1950 | 853,000 | 2.16 | 16.4 | 10.8 | 67.1 | 7.7 | 6.71 | 0.57 |
| 2050 | 708,000 | 1.72 | 9.3 | 16.1 | 80.5 | 12.4 | 7.02 | 0.64 |
| 2250 | 216,000 | 1.76 | 9.8 | 15.4 | 80.5 | 12.5 | 14.7 | 0.67 |
| 2450 | 66,900 | 1.75 | 9.8 | 15.4 | 80.5 | 12.5 | 18.4 | 0.68 |
| 2750 | 11,700 | 1.73 | 9.7 | 15.4 | 80.5 | 12.6 | 24.8 | 0.63 |

Children a woman, schooling and life at birth stand still for seven centuries.
Nothing the region becomes moves births: not the real wage, which goes on
rising slowly as the land per head grows, nor the empty land, nor the cheap
food. A people kept by age with births that answer to relative income
(Easterlin) and to schooling, and a schooling that never falls a generation,
has no restoring force once it is below replacement. In three hundred years
that is the people's peak and a quarter lost; in a thousand it is the whole
history. The share in towns stays above a half while the people fall
sixtyfold: the emptying is of the whole region, not of the country first.

## The still world

`data/worlds/still` ([still.md](still.md)): no idea found, no act passed, no
money grown, no rule begun by the calendar but one. Regions 7, 22, 6 and 11,
four at a time, 193 s in all.

**The people hold.** They grow by 0.05 to 0.16 per cent a year in the first
century and by 0.00 to 0.02 in the last, every century slower than the one
before, from 135 thousand to between 158 and 230 thousand in 2750. Region 7:

| year | people | children a woman | births a thousand | deaths a thousand | life at birth | years of school | real wage | food's share of spending | in towns | towns |
|---|---|---|---|---|---|---|---|---|---|---|
| 1750 | 135,000 | 4.11 | 30.7 | 32.5 | 31.2 | 2.0 | 0.99 | 0.49 | 0.31 | 6 |
| 1850 | 142,000 | 4.22 | 31.4 | 30.3 | 33.2 | 2.0 | 1.27 | 0.49 | 0.31 | 9 |
| 2050 | 153,900 | 4.18 | 31.0 | 30.4 | 33.2 | 2.0 | 1.24 | 0.50 | 0.31 | 13 |
| 2450 | 172,300 | 4.26 | 31.8 | 30.0 | 33.5 | 2.0 | 1.26 | 0.49 | 0.30 | 15 |
| 2750 | 179,900 | 4.16 | 31.1 | 30.7 | 32.9 | 2.0 | 1.19 | 0.52 | 0.30 | 18 |

On all four, from 1800 on: children a woman 3.9 to 4.3, births 29 to 32 a
thousand and deaths 29 to 34, life at birth 31 to 34, two years of school, the
real wage 1.0 to 1.3 times 1750's, food 0.42 to 0.61 of what is spent, and a share
in towns of 0.26 to 0.32 throughout. The towns grow in number, 6 to between 13
and 24, as the people fill the land. Where the people grow most (region 11),
the real wage falls as they grow, 1.16 in 1850 to 1.04 in 2750, as a check of
the old kind would have it; I have not moved the people to see whether it is
that check that slows them. The money wage holds (region 6) or falls by up to
a half (region 11), as more people share money that does not grow. It is the
stationary agrarian state, and a base the agrarian world can stand on. None of
the 32 works of the new methods (the coke furnace to the care homes) is built
in any of the four.

**It binds on the works' table.** The still world uses more of the table than
the game, not less: 12,400 to 23,200 of the 60,000 places in a thousand years,
where the game used 7,100 to 13,900. Its people do not thin, and its 175 to 510
works die and are founded again for ever, each founding taking a place
that is never given back. The rate is about even: region 7 took 1,232 places in
its first century and 14,618 in ten. At region 11's rate, 23 a year, the table
is full about 2,600 years from the start (`works_table_full`), and from then no
works is founded. A world played for its three thousand years of history will
run into it; `F_max` can be raised by parameter in the meantime, and the
inventory's fifth generalisation (dead works' places used again) removes it.

**The books are better than the game's**: the worst month's error is 3e-15 to
2e-12 in goods, since nothing grows the sums.

## What the thousand years say

- Nothing crashes, under any rules tried, and nothing turns to not-a-number.
- A people past the transition has no way back up; one that never begins it is
  stationary. The first is a question for the core (for-the-core.md, 2); the
  second is the base for the agrarian world.
- The limit a long world meets first is the works' table, and it is met by the
  still world, not the growing one.
- Money's growth is the only quantity that runs away, and a world can stop it.
