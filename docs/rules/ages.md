# The people's ages: the rows and what is read off them

Each town's people are kept by single years of age, and played on them
([played.md](played.md)). This page is about the rows as a value, what the
rest of the game reads of them, and the figures kept of them: births and
deaths a thousand, life at birth, the shares by age, the years of school and
children a woman. Code: `src/ages.rs` and `src/ages/cohorts.rs`.

Added on 20 November 2026 as a watcher that only reckoned ages beneath the
people the island played; since 4 December 2026 (S6) the rows are the people,
and the watcher, its five-year rows fitted under the played totals, its
births as the remainder and its calendar of medicine have gone. Git's history
keeps them.

## The cohorts as one value

A town's row is one value, a `Cohorts` (`src/ages/cohorts.rs`), and nothing
outside it touches its numbers: its fields are private to its file. It holds:

- **a width of group**: 1, single years of age, 0 to 79 and 80 and over (81
  groups); the type also takes 5, which its own tests use;
- **the people in each group**;
- **what each group carries** (`Carried`), as a mean over its people. Today
  that is one named column, mean years of school. A second column later
  (wealth, say, or a pension right) is one more field of `Carried`, and every
  flow below carries it with no further change.

Every way people come, go, age and die is a method on it, so no flow carries
school by hand:

| method | what it does |
|---|---|
| `draw`, `draw_ages` | movers drawn by age, heavier from the ages asked (15 to 34 for movers, the frail for a dearth); they carry their groups' columns |
| `sail` | those who took ship, drawn as movers and taken out |
| `remove` | people who went, taken out; no group below nothing |
| `put` | people who came, put in; each group's column becomes the weighted mean of what it had and what they bring |
| `settle` | settlers from abroad, spread over the ages; those of fifteen and over bring their schooling |
| `deaths`, `more_deaths` | the year's deaths at the hazards of the fifths, and a dearth's on top |
| `aged` | a year on: everyone a year older; those turning fifteen take their schooling |
| `born` | births into the first year, which carries nothing yet |
| `times`, `held_to` | the same people scaled, by a factor or to a number |
| `row` | the people in fifths, whatever the width: the one way a reader sees them |

The purse (its pupils and pensioners), the university (its intake), care (the
old) and who works read a town's ages only through `st.ages.row(t)`, in
fifths, or one year's cohort through `group_at`.

## What the rest of the game reads

- `ages::town(&st, t)`: town `t`'s people under 15, aged 15 to 64 and over 64,
  and the working ages' mean years of school, as the last year's end left
  them (None for an empty town or with the game's people off).
- `st.ages.row(t)`: the seventeen five-year groups of town `t`.
- `st.ages.group_at(t, age)`: one year of age, as its people and its years
  (the university's intake reads it); `st.ages.people(t)`, the rows' sum;
  `st.ages.cohorts(t)`, the rows themselves, read group by group with
  `Cohorts::each` (each group's first age, its years, its people and what they
  carry). Births read the women of 15 to 44 through it
  ([births.md](births.md)).
- `st.ages.years`: the island's year by year (`AgesYear`: people, the groups,
  births and deaths a thousand, life at birth, the three shares, the years of
  school, children a woman).
- The series, the books' own, a year's figure in its twelve months:
  `ages_g00` to `ages_g16`, `ages_births_k`, `ages_deaths_k`, `ages_life`,
  `ages_under15`, `ages_working`, `ages_over64`, `ages_school` and
  `ages_children` (`ages::N_SERIES`, 25). A live game's year carries all 25 to
  the viewer.

## The facts

Under "People and towns", at 1800, 1850, 1900, 1950 and 2000 inside the run
and its last year: `ages_births_k_Y`, `ages_deaths_k_Y`, `ages_life_Y` and
`ages_children_Y`, each the mean of the nine years round Y, and that year's
`ages_under15_Y`, `ages_over64_Y` and `ages_school_Y`. And once a run:
`ages_deaths_pass_births`, the first year from 1900 in which the island's
deaths are more than its births, which marks the turn of the people more
surely than the year of their peak, whose two humps can lie decades apart on
islands alike in all else. That peak is kept too, whatever the rules
(`facts.rs`): `people_peak`, the most people the island had in a year (the
year's mean), and `people_peak_year`, its year (the run's last where the people
never fell).

## Life at birth

The year's life at birth (`AgesYear::life`, the series `ages_life`, the facts
`ages_life_Y`) is the life table of the year's hazards: each group's deaths
over the people it held as the year began, five-year groups, the last open. A
group that held nobody has no hazard to read: no deaths among nobody is not a
death rate of nought, and read as nought the open group of 80 and over would
let everyone who reached it live for ever. So **life at birth is not written
for a year in which any group held nobody** (not a number, as for a year with
no people at all), and the facts' nine-year means read the years that have
one. Both starts' people hold every age from the first year. The groups are
the island's, summed over its towns, so a group goes unread only when no town
holds anybody of that age.

## Its numbers

The numbers the rows die and move by (`ages.hazard`, `ages.food`,
`ages.food_full`, `ages.toll`, `ages.movers`, `ages.dearth`) are on
[played.md](played.md), "Its numbers", with their sources. The two constants
here: `ages::SCHOOL_YEARS_BACK` (10), the years over which a town's income is
averaged for its children's school, and `ages::INTAKE_AGE` (18), the age the
university takes its students at.

## In the viewer

At the foot of the island half of the Markets panel: the pyramid of the
island's people by age in the year on the clock, the shares under 15 and over
64 year by year, and beneath them who works
(`crates/isostate-viewer/src/ages_chart.rs`); `print` on that half adds a line
of each.

## What worries me

- **A year of age dies at its fifth's hazard**, a step every five years where
  a life table rises smoothly. The shares and the life it gives are the
  table's to within a year; a single year's own hazard would be truer.
- **The parents' schooling is an age band**, those aged 30 to 59, not the
  mothers themselves ([births.md](births.md)).
