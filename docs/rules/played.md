# The people kept by town and age

Switch: `people.played`, off in `default_params()`, fixed at the start of a run
(`edits::FIXED_AT_START`); it acts only with the game's people on
(`people.enabled`). Code: `src/ages.rs` (`make`, `year_played`, `write_pop`,
`by_hand`) and `src/ages/cohorts.rs`, with a line in each place the people
move. Test: `tests/played.rs`. Built 4 December 2026 as piece S1a of step 2 of
the order of work toward a stable core (people kept by town and age).

## What it is for

A town's people are one number in the game, moved once a year by a rate
(births less deaths from income, the town's crowding and a hungry year;
[people.md](people.md)), and the ages are fitted under that number and
watched ([ages.md](ages.md)). With this switch on it is the other way round:
each town's people are held by single years of age, 0 to 79 and 80 and over,
and every way people come, go, age and die runs on those rows. The town's
people are the rows' sum, written from them by one function after every flow,
and by nothing else.

It is the first of three pieces that turn on together later: births reckoned
from the women of each age and their schooling (S1b), and hands counted by age
(S2), build on it. Until then the island's people follow today's path as
closely as the rows allow, so that what S1b changes can be read against it.

## What it does

**At the start**, where the island's people are first set and before the
warm-up (`sim::init_before_firms`), each town's rows are made:

- on both starts, the stationary people at a bare living
  (`ages::bare_shape`): each year of age holds what the hazards of a people at
  `y_still`, with nothing known of medicine and no crowding, leave of one
  year's births, so that births equal deaths by construction and no rate of
  growth is solved;
- on the settled island those of fifteen and over carry the two years of
  school a bare living buys; at landfall the schooling a living abroad buys
  (two years in 1750), since they came from abroad. Until 4 December 2026
  landfall's founders were laid at the settlers' ages (`immigration::AGES`);
  [landfall.md](landfall.md), "Their ages, with the people played", says why
  that went.

The warm-up moves nobody, so the rows stand as made until the first year.

**Once a year**, where the played rate used to meet the town's people
(`people::growth`), town by town:

1. **Those who took ship** leave, drawn three times as heavily from 15 to 34.
2. **The settlers** come, at their ages.
3. **Deaths.** Each year of age dies at its five-year group's hazard. The
   hazards are re-read from a life table (Coale and Demeny's model tables,
   West, both sexes): at a bare living with nothing known of medicine those of
   England about 1681, a people that stood still, life at birth 32 years;
   fully fed, those of Farr's healthy districts of 1849 to 1853, life at birth
   49 years (`ages::READ_HAZARD`, 0.0349, 0.0222 and 0.1095 for children, the
   working ages and the old; `ages::READ_FOOD`, 0.77, 0.57 and 0.32; "The bare
   living", below). Food is full at
   six times the resting income, as for the watcher; medicine is what the
   town knows of three ideas of the tree, since piece S3
   ([medicine.md](medicine.md), `people.medicine`; off, the calendar's,
   `ages::MEDICINE`, under which the tables below were taken); crowding's toll is
   the played rule's, shared by `ages.toll`; a dearth's deaths are the played
   rule's, twice as heavy under five and over 64.
4. **Everyone left is a year older.** Those turning fifteen take their
   schooling: since S1b the families' log line in income, or the treasury's,
   and the university's, and never fewer years than their parents had
   ([births.md](births.md)).
5. **Births**, at nought, read from the women of 15 to 44 and each cohort's
   schooling, how well the town lives and its free land
   ([births.md](births.md), since piece S1b). Before S1b they were what
   today's rule implied: the town's births less deaths a head by the played
   rule times its people, plus the rows' own deaths, so that the island
   followed today's path; the measurements below are of that first form.

**The other flows**, each on the rows and then the people written from them:

| flow | what moves on the rows |
|---|---|
| migrants (`people::migration`) | each town's movers drawn three times as heavily from 15 to 34, put into the towns they go to with their schooling |
| districts (`peopling::move_with_cells`) | a district that changes market goes whole, as it is; a new town's first people are drawn as movers |
| students (`university::close_year`) | one year's cohort, those of eighteen: the intake is a share of that year's people, and they go to the university's seat |
| by hand (`edits`, People) | every age multiplied |

Money moves as it did: the migrants' and students' cash a head is read from
the people before they move, and each flow writes the people only once it has
finished reading them.

**The hands** are counted by age on the rows from the first month of the
warm-up, by the one rule of who works, and are no longer half the people to
1900 ([who-works.md](who-works.md), "From 1750, with the people played";
`who_works.keep_seam` keeps the half). The month reads the rows only through
that count. **What does not change.** The watcher's figures (births and
deaths a thousand, life at birth, the three shares, the years of school, the
series `ages_g00` to `ages_g16`) are kept as before, read off the played rows.
With the switch off, nothing here runs: the watcher's rows are made after the
warm-up in fifths, as before, and both of the game's golden files hold.

## Its numbers

| name | value | what it is |
|---|---|---|
| `people.played` | off | the switch |
| `ages::READ_HAZARD` | 0.0349, 0.0222, 0.1095 | the yearly hazard of children, the working ages and the old at a bare living with no medicine (West, both sexes, at life 32: England about 1681) |
| `ages::READ_FOOD` | 0.77, 0.57, 0.32 | how far full food lowers each, as `exp(-food x this)` (the log of the table at life 32 over the table at life 49) |
| `ages::INTAKE_AGE` | 18 | the age the university takes its students at |

The two arrays are constants and not settings: when the rows are the game's
(S6) they become the watcher's own numbers (`ages.hazard`, `ages.food`) and the
constants go. `ages.food_full` (6) is the one number of the hazards with no
source; it is kept, chosen by hand with its reason: no life table carries an
income.

### The bare living

`y_still` is the income at which a people neither grows nor shrinks, so the
hazards of a bare living are read at a people whose births equalled its
deaths, by that test alone. Piece people-1 read them at England in the 1740s
(life 35), a people growing 0.3 to 0.5 per cent a year whose own births stood
6 to 13 per cent above the `R0` its deaths give; piece "the hazards read
again" (4 December 2026) read them again at a people that stood still.

**The people:** England about 1681, the fifteen years centred on 1681. The
source is E. A. Wrigley, "Population growth: England, 1680-1820", ReFRESH 1
(the Economic History Society, autumn 1985), the reconstruction's first author
summarising Wrigley and Schofield's *The Population History of England
1541-1871* (1981) and Wrigley (1983, Past and Present 98). In the early
decades of 1680 to 1820 England's people were "almost stationary": in 1731
they were only 7 per cent more than in 1681, births only 1.3 a thousand a year
above deaths over the fifty years, and until about 1710 the gap between the
two rates was "minor". In the fifteen years centred on 1681 life at birth was
about 32 years and the GRR slightly over 2.0. (The 1981 book's own tables were
not to hand; its first author's summary of them is the source used.)

**The reading:** Coale and Demeny's West, both sexes, at life 32 (level 6.16),
read with people-1's group arithmetic (the deaths of each broad group in the
table's stationary people kept, `PROFILE`'s shape within it), against Farr's
healthy districts at life 49 (level 13.19), as before.

| | children | working ages | the old | life at birth, single years | `R0` |
|---|---|---|---|---|---|
| bare living, `READ_HAZARD` | 0.0349 | 0.0222 | 0.1095 | 31.8 | 4.15 |
| full food (Farr's 49) | 0.0161 | 0.0125 | 0.0792 | 48.3 | |
| `READ_FOOD`, the log of the two | 0.77 | 0.57 | 0.32 | | |

**The test:** `R0`, computed from `READ_HAZARD`, must lie within the still
people's own children a woman: a GRR of 2.0 to 2.1 is 4.10 to 4.31 children at
105 boys born to 100 girls. It is 4.15 ([births.md](births.md)).

**What it costs, named.** Food now carries 17 years of life at birth (32 to
49), where it carried 14: a hungry town dies more, a fed one as before (the fed
table is the same). England of 1681 was not at a bare living in money (several
of the game's baskets a head, as the 1740s were about four by people-1's
reading of Maddison): the mismatch of units people-1 named, not a thing to
fit. The bare table, like the 1740s', holds London's and the towns' crowding,
which the game adds again in its towns, so it is if anything a little high.

**What it did, played** (4 December 2026, after the above was committed; the
tables are in [births.md](births.md), "On the still people's base", and
[medicine.md](medicine.md), "Under the chain"): life at birth on the settled
island is 32.6 in 1750 and 38.0 in 1800 (before, 35.2 and 40.0), people over
1750 come into their bands in 1800 and 1850, and
1900 is far past its band (8.1 against 4.5 to 5.5), the island growing poor
after. That is `RISE`'s more than the bare living's; it is a ruler, and nothing
here was changed after it.

## What eight islands show

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 \
    --set people.played=false,true --out runs/played
```

On 4 December 2026, 32 runs, none failed. In every played run each town's
people equalled its rows' sum to the last digit at every year's end
(`ages_drift` is nought, where the watcher's is about 9e-16), and no town ever
asked for births below nothing (`ages_short_town_years` 0). The island's
people, the mean of islands 1 to 8 in thousands, with the lowest and highest:

| | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|
| settled, off | 200 (191-213) | 359 (342-384) | 672 (641-728) | 1,019 (919-1,092) | 1,154 (1,012-1,261) | 1,270 (1,094-1,407) |
| settled, played | 200 (191-212) | 359 (347-379) | 672 (634-720) | 1,003 (891-1,101) | 1,134 (1,023-1,295) | 1,250 (1,111-1,468) |
| landfall, off | 56 (47-65) | 218 (194-247) | 555 (488-641) | 1,064 (802-1,288) | 1,569 (1,102-2,031) | 1,801 (1,315-2,376) |
| landfall, played | 56 (47-63) | 216 (195-238) | 556 (494-626) | 1,050 (852-1,303) | 1,541 (1,266-1,956) | 1,747 (1,468-2,319) |

The people still grow in 2050 on every island, played or not, so the peak
year is the run's last. Life at birth (the mean of the nine years round each
year, of the islands):

| | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|
| settled, off | 40.9 | 42.8 | 56.5 | 68.1 | 75.4 | 77.5 |
| settled, played | 40.0 | 42.1 | 56.2 | 68.6 | 76.9 | 80.5 |
| landfall, off | 43.8 | 41.7 | 57.0 | 68.1 | 75.5 | 79.0 |
| landfall, played | 42.7 | 40.8 | 56.5 | 68.5 | 77.0 | 80.9 |

**Why the paths part at all.** The year's flows make today's total to
rounding, so the island's mean stays within two per cent of today's path to
1950 and within three per cent to 2050; island by island the people of 2050
stand from 17 per cent below to 12 per cent above (landfall's island 5, 28 per
cent below). That is the island's way with a difference in the last digit,
not the rows' doing: the start's people are the sum of 81 rows and differ
from today's in their last few binary digits (about one part in a thousand
million million), the first
year's foundings and districts part on it (island 7's new town of 1750 has
1.3 per cent more people in 1751), and two runs of the island that differ in
their first year wander apart as any two do. Later the readers of the ages
(the purse's pupils and pensioners, who works from 1901, care) read a
different shape and widen it.

**The shape is not the watcher's.** The re-read hazards let the old live
longer when fed (food lowers their hazard by `exp(-0.26)` against
`exp(-0.05)`), so life at birth is a year and a half to three years longer
after 1950, and the over-64s are a fifth more of the people in 2000 (19 to 20
per cent of them against 16 to 17). Before 1850 life is about a year shorter:
the settled start is a bare living's stationary people (35 years at birth
then, 32 since the bare living was read again),
older and dying more than the watcher's start, a growing people's shape at
the island's income. Island 7, settled, side by side
(`isostate-core run --seed 7 --families 6 --end-year 2050`, with and without
`people = { played = true }`, the series `ages_g00` to `ages_g16`):

| | under 15, watched | under 15, played | over 64, watched | over 64, played |
|---|---|---|---|---|
| 1800 | 35% | 37% | 5.3% | 4.7% |
| 1900 | 30% | 31% | 6.0% | 6.1% |
| 2000 | 20% | 19% | 16.8% | 19.5% |

With the switch off both sweeps of the gate are `main`'s: none of the 1,261
facts of the settled sweep and none of the 1,243 of Landfall's differ. With it
on, the colony's check meets 14 of its 24 rows, as `main` does; the settled
island's written check meets 18 of 29 against 19, the one row lost being the
first railway, whose mean year moves from 1833 to 1836 across the band's edge
of 1835 (its islands range over thirty years either way).

## What the next pieces need from it

- **Births by cohort (S1b)** read the women of 15 to 44 and each cohort's
  schooling through `Cohorts::each` (each group's first age, its years, its
  people and what it carries), and `R0` from the hazards' stationary shape
  (`ages::stationary`). What it must take away: the births' one line in
  `year_played` and the `natural` it reads (kept by `peopling::growth`, which
  folds the income term, the frontier's lift, the transition's share, crowding
  and dearth into one rate); crowding's and a dearth's deaths are already the
  rows' own. The frontier's lift has to be read apart from the income term,
  which nothing yet does. "A generation schools its children at least as long
  as it was schooled" needs the parents' schooling as a cohort turns fifteen:
  `school_of` over the parents' ages gives it.
- **Hands by age (S2)**, built on 4 December 2026: counted on the rows from the
  first month of the warm-up, with `ybar` set where the rows are made
  ([who-works.md](who-works.md), "From 1750, with the people played").

## What worries me

- **Births were today's rule in disguise** until S1b, which reads them from
  the rows ([births.md](births.md)).
- **The poorest towns kept more people** than today's rule, before S1b,
  where it would ask for births below nothing: their deaths are their
  hazards'. Since S1b births are never below nothing and nothing is short.
- **The first shape is a bare living's** on the settled island, where the
  island of 1750 stands at about 1.5 baskets a head, a little above it; the
  warm-up does not age the rows, so the first year begins from a people a
  little older than its income would keep.
