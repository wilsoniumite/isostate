# The people kept by town and age

Wherever the game's people are on (`people.enabled`, on in the game's rules),
each town's people are kept by single years of age, 0 to 79 and 80 and over,
from where the island's people are first set to the run's last year, and
every way people come, go, age and die runs on those rows. A town's people
are the rows' sum, written from them by one function after every flow
(`ages::write_pop`), and by nothing else. Code: `src/ages.rs` and
`src/ages/cohorts.rs`, with a line in each place the people move; births in
`src/ages/births.rs` ([births.md](births.md)). Tests: `tests/played.rs`,
`tests/births.rs`, `tests/medicine.rs`, `tests/hands_by_age.rs`, and
`tests/deleted_orders.rs` (a save that carries orders of the older rule's switches
loads, with each of them refused and counted).

Built as step 2 of the order of work toward a stable core (pieces S1a, S1b,
S2, S3 and S4b, each behind `people.played`, off) and made the game's on
4 December 2026 (S6), when the older rule went: a town's people moved once a
year by a net rate of increase, half of them hands, medicine by the calendar
and the transition's cut of births. Git's history keeps it.

## What it does

**At the start**, where the island's people are first set and before the
warm-up (`sim::init_before_firms`), each town's rows are made:

- on both starts, the stationary people at a bare living
  (`ages::bare_shape`): each year of age holds what the hazards of a people at
  `y_still`, with nothing known of medicine and no crowding, leave of one
  year's births, so that births equal deaths by construction;
- on the settled island those of fifteen and over carry the two years of
  school a bare living buys; at landfall the schooling a living abroad buys,
  since they came from abroad ([landfall.md](landfall.md)).

The warm-up moves nobody, so the rows stand as made until the first year.

**Once a year**, town by town (`ages::year`, called by `people::growth`):

1. **Those who took ship** leave, drawn three times as heavily from 15 to 34.
2. **The settlers** come, at their ages ([immigration.md](immigration.md)).
3. **Births**, read from the women of 15 to 44 and each cohort's schooling,
   how well the town lives and its free land ([births.md](births.md)).
4. **Deaths.** Each year of age dies at its five-year group's hazard: the
   hazards of a bare living (below), lowered as the town is fed, lowered again
   by what it knows of medicine ([medicine.md](medicine.md)), and raised by
   crowding on town ground, which drains and clean water take away as income
   rises (`people.clean_from`, `people.clean_span`), and by a hungry year,
   whose deaths fall twice as heavily under five and over 64.
5. **Everyone left is a year older**, and the year's births are put in at
   nought. Those turning fifteen take their schooling: the families' log line
   in income, or what the treasury paid for, and the university's, and never
   fewer years than their parents had ([births.md](births.md)).

**The other flows**, each on the rows and then the people written from them:

| flow | what moves on the rows |
|---|---|
| migrants (`people::migration`) | each town's movers drawn three times as heavily from 15 to 34, put into the towns they go to with their schooling |
| districts (`peopling::move_with_cells`) | a district that changes market goes whole, as it is; a new town's first people are drawn as movers |
| students (`university::close_year`) | one year's cohort, those of eighteen, to the university's seat |
| by hand (`edits`, People) | every age multiplied |

Money moves as it did: the migrants' and students' cash a head is read from
the people before they move.

**The hands** are counted by age on the rows from the first month of the
warm-up, by one rule in 1750 as in 2050 ([who-works.md](who-works.md)).

**The year's figures**, read off the rows: births and deaths a thousand, life
at birth, the shares under 15, 15 to 64 and over 64, the working ages' years
of school and children a woman, as the series `ages_g00` to `ages_g16`,
`ages_births_k`, `ages_deaths_k`, `ages_life`, `ages_under15`,
`ages_working`, `ages_over64`, `ages_school` and `ages_children`, and the facts
of [ages.md](ages.md).

**With the game's people off** (`people.enabled` false, as under every rule
off) no ages are kept: the people move by the older capped rate that the port
had, and a town's hands are an old country's share of its people
(`who_works::old_country`, about one in two). **Thrown on in a running
island**, the rows are taken up again at the year's turn (`ages::take_up`): a
town with no rows is given the stationary shape at a bare living, as at the
start, and one whose rows are not its people has every age scaled to them.
Where the people were kept throughout, every town's rows are its people to the
last digit and nothing moves.

## Its numbers

| name | value | what it is |
|---|---|---|
| `ages.hazard` | 0.0308, 0.0201, 0.1023 | the yearly hazard of children, the working ages and the old at a bare living with nothing known of medicine ("The bare living", below) |
| `ages.food` | 0.65, 0.47, 0.26 | how far full food lowers each, as `exp(-food x this)`: the log of the table at a bare living over the table at life 49 (Farr's healthy districts, 1849 to 1853) |
| `ages.food_full` | 6 | food is full at six times the bare living |
| `ages.toll`, `ages.movers`, `ages.dearth` | 1.6, 0.7, 1.0; 3; 2 | each broad group's part of crowding's deaths; how much more heavily movers are drawn from 15 to 34; how much more heavily a hungry year's deaths fall under five and over 64 |
| `people.clean_from`, `people.clean_span` | 4, 6 | drains and clean water begin at 4 baskets a head and are complete 6 baskets later; a crowded town's toll is what is left of it |
| `people.y_still`, `people.ease` | 1.3, 2.1 | the bare living, and how quickly births rise above it with income |
| `ages::INTAKE_AGE` | 18 | the age the university takes its students at |

**`food_full`** has no source, and cannot have one: no life table carries an
income. It is chosen by hand, and kept with that reason.

**`y_still` and `ease`** were tuned under the old net rate, on seeds 1 to 6,
`ease` with no record of how; they are kept, and not refitted. `y_still` is
the income at which a people neither grows nor shrinks, and the bare living's
hazards and births are read there.

### The bare living

The hazards of a bare living are re-read from a life table: Coale and
Demeny's model tables, West, both sexes, at life 35 (England in the 1740s),
read with people-1's group arithmetic (the deaths of each broad group in the
table's stationary people kept, `PROFILE`'s shape within it), against Farr's
healthy districts at life 49. That is people-1's reading of 3 December 2026.

| | children | working ages | the old | life at birth, single years | `R0` |
|---|---|---|---|---|---|
| bare living, `ages.hazard` | 0.0308 | 0.0201 | 0.1023 | 34.7 | 3.82 |
| full food (Farr's 49) | 0.0161 | 0.0125 | 0.0792 | 48.4 | |
| `ages.food`, the log of the two | 0.65 | 0.47 | 0.26 | | |

**Why the 1740s and not a people that stood still.** On 4 December 2026 the
piece "the hazards read again" read the bare living again at England about
1681 (life 32, `R0` 4.15), a people whose births equalled its deaths, which is
what `y_still` means; with it went a larger rise of births with income
(`births::RISE` 0.40 for 0.25). Played, the island grew by its births alone
far past its bands after 1816 and grew poor, because nothing yet makes births
answer to the falling real wage of the early nineteenth century; its builder
asked that the game not take it until births have such a cause. The game keeps
the 1740s' reading, whose own fault is known and milder: England in the 1740s
was a people growing 0.3 to 0.5 per cent a year, whose births stood 6 to 13 per
cent above the `R0` its deaths give, so the first century grows a little slow.
The still people's reading is kept on [births.md](births.md), "The still
people", waiting for births' answer to the real wage. Mend 1 of that piece,
medicine's chain of life tables ([medicine.md](medicine.md)), stays: it reads
from the fed table, the same under both.

**What it costs, named.** England in the 1740s was not at a bare living in
money (several of the game's baskets a head by people-1's reading of
Maddison): the mismatch of units people-1 named, not a thing to fit. The bare
table holds London's and the towns' crowding, which the game adds again in
its towns, so it is if anything a little high.

## What eight islands show

Islands 1 to 8, both starts, to 2050, six families, the game's rules of
4 December 2026, against `main` the day before (the people moved by the
yearly net rate, hands half the people to 1900, medicine by the calendar):

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall \
    --end-year 2050 --standing --out runs/s6
```

16 runs a side, none failed. The mean of the islands, with the least and greatest:

| people, thousands | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 | the peak |
|---|---|---|---|---|---|---|---|---|
| settled, before | 135 | 200 | 359 | 672 (641-728) | 1,019 | 1,154 | 1,270 (1,094-1,407) | in 2050, still rising |
| settled | 135 | 171 | 286 | 579 (523-648) | 1,090 | 1,142 | 901 (710-997) | 1,176 in 1980 (1972-1994) |
| Landfall, before | 5 | 56 | 218 | 555 | 1,064 | 1,569 | 1,801 | in 2050, still rising |
| Landfall | 5 | 55 | 213 | 605 (504-749) | 1,775 | 2,798 | 2,440 | 2,837 in 2009 (2002-2019) |

Life at birth and children a woman, the year's own, the mean of the islands
(before, children a woman were not counted):

| | 1750 | 1800 | 1850 | 1880 | 1900 | 1920 | 1950 | 1980 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|---|---|---|
| life, settled, before | 35.7 | 40.9 | 42.7 | 50.8 | 56.6 | 60.8 | 68.2 | 72.2 | 75.5 | 77.2 |
| life, settled | 35.0 | 40.1 | 41.0 | 49.1 | 56.9 | 60.1 | 64.4 | 71.5 | 77.8 | 80.5 |
| children a woman, settled | 4.0 | 4.6 | 4.7 | 4.4 | 3.9 | 3.5 | 2.1 | 1.7 | 1.7 | 1.7 |
| life, Landfall, before | 42.0 | 43.7 | 41.9 | 48.5 | 57.0 | 60.7 | 68.1 | 72.2 | 75.5 | 79.0 |
| life, Landfall | 40.6 | 41.3 | 40.0 | 44.3 | 56.3 | 60.0 | 66.0 | 75.5 | 79.5 | 79.7 |
| children a woman, Landfall | 6.4 | 5.9 | 5.1 | 4.9 | 4.4 | 3.7 | 2.3 | 1.8 | 1.7 | 1.7 |

- **The first century grows slowly** on the settled island: 1.27 times 1750 in
  1800, 2.12 in 1850 and 4.29 in 1900, below England's censuses (1.35 to 1.60,
  2.50 to 3.10, 4.50 to 5.50) on every island. Children a woman rise only from
  4.0 to 4.7, England's level about 1750, not its peak ("Why the 1740s",
  above).
- **The people turn.** Children a woman fall from the 1860s as the young women
  pass three years of school, to 2.1 by 1950 and 1.7 from 1960. The settled
  island peaks about 1980, as its deaths pass its births
  (`ages_deaths_pass_births`, 1980, 1972 to 1994 across the islands); by 2050
  it has 901,000 people, 1.55 times 1900. The colony's deaths pass its births
  in 2004 (1996 to 2011), and it peaks about 2009.
- **The far hands** (`far_hands_share_Y`, [far-cost.md](far-cost.md)) are 2.5
  per cent of the land's hands in 1750 on the settled island and 30 per cent
  at Landfall, under half a per cent by 1800 on the one and 3.5 per cent on
  the other, and none anywhere from 1900: the towns come to the land. A square
  that lay 20 path units out in 2050 would pay 0.78 of the basket's cost in
  town for its distance on the settled island and 0.87 at Landfall
  (`far_cost_20_2050`), the most of it services, building, care and the
  re-mix.
- **The colony is many more people** from 1900: 1.8 times `main`'s in 2000 and
  2.7 times the settled island in 2050, where the colony's check asks at most
  one and a half. Its births fall with schooling alone, which comes to it late.
- **Life at birth** follows the three ideas of medicine
  ([medicine.md](medicine.md)): under `main`'s calendar in the first half of the
  twentieth century, over it from about 1990, and 80 in 2050.
- **The written check** (`--standing`), as a ruler: settled 16 of 29 against
  `main`'s 19 (the people of 1800, 1850 and 1900 out of their bands, and 0.1
  years of hunger an island from 1770 to 1900; grain's spread between towns
  comes into its band); Landfall 12 of 25, as `main`. **The colony's check**,
  like for like, 14 of its 24 rows as `main`'s 14: births less deaths of 1751
  to 1800 (2.28 per cent a year, the band 2.30 to 3.00) and the colony's people
  in 2050 over the settled island's fall out of their bands; growth once the
  land is full (0.32 per cent a year) and the share in towns of 1850 come in.
- **The time a year** is about `main`'s. Island 7, both starts to 2050, the two
  programs side by side under one load, one run at a time each: settled 0.39 s
  a year against `main`'s 0.44, landfall 0.30 against 0.28 (its people are
  larger by 2000). The rows are 81 numbers a town, and the far cost a few
  milliseconds a year.

## What worries me

- **The first shape is a bare living's** on the settled island, where the
  island of 1750 stands at about 1.5 baskets a head, a little above it; the
  warm-up does not age the rows, so the first year begins from a people a
  little older than its income would keep.
- **Births have no answer to the real wage** of the early nineteenth century
  ("Why the 1740s", above): the reason the bare living is not the still
  people's.
- **A people thrown on in a running island** starts from the stationary shape,
  whatever ages the port's rule would have given it.
