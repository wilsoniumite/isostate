# Births by cohort

Switches: `people.played` ([played.md](played.md)), off in `default_params()`;
beneath it `people.school_cut`, on, which acts only while the people are
played. Code: `src/ages/births.rs`, called from `ages::year_played`; a few lines
in `peopling::growth`. Test: `tests/births.rs`. Built 4 December 2026 as piece
S1b of step 2 of the order of work toward a stable core (people kept by town
and age).

## What it is for

With the people kept by single years of age ([played.md](played.md)), the
deaths were already the rows' own, but the births were still today's net rate
under another name: whatever number of births made the town's people come out
where the old rule of births less deaths put them. Here the births are read
from the people themselves: from the women of 15 to 44, how well they live,
whether there is free land, and how long each of their cohorts was at school.
Stella agreed "a rate that falls with income and schooling".

## What it does

Once a year, in each town, from its rows as the year begins (after those who
took ship have gone and the settlers have come):

```
births = sum over ages 15 to 44 of  half the age's people x tfr_a / 30
tfr_a  = max(0, (1 - k_a) x R0 x (1 + rise x inc) x lift  +  k_a x tfr_low)
inc    = 1 - (y_still / y)^ease
k_a    = ramp(school_a, 3, 9)
lift   = 1 + 0.4 x the town's share of free land
```

- **`tfr_a`** is the children a woman of that age would have over her thirty
  years of having them at this year's rates. A half of each age are women.
- **`R0`** is the children a woman that replace a people at a bare living with
  nothing known of medicine. It is not written in: it is computed from the
  hazards ([played.md](played.md), "Deaths") at `y_still`, as `60 / sum over 15
  to 44 of l_a`, where `l_a` is the share of one year's births alive at age
  `a`. On the hazards of a bare living (England about 1681, life at birth 32;
  [played.md](played.md)) it is 4.15. So at a bare living, with no free land
  and little school, births equal deaths, and `y_still` keeps its meaning by
  construction. **The stationarity test:** the people the bare living is read
  at stood still, so its own births must be what `R0` says. England about
  1681 bore a GRR "slightly over 2.0" (Wrigley 1985, below), read as 2.0 to 2.1
  girls a woman, so 4.10 to 4.31 children at 105 boys to 100 girls; the
  computed 4.15 lies inside. (Until piece "the hazards read again" the bare
  living was England in the 1740s, life 35, `R0` 3.82, a people whose own
  births stood 6 to 13 per cent above that: two sources describing one people
  two ways.)
- **`inc`** is how well the town lives, from nought at a bare living
  (`people.y_still`, 1.3 baskets a head) toward one at plenty, at the people
  rule's own pace (`people.ease`, 2.1). Below a bare living it is below
  nought: fewer marry in hard years, the preventive check. However poor the
  town, nobody has fewer than no children (the `max`).
- **`rise`** is how far plenty raises births, through earlier and more
  marriage.
- **`lift`** is the frontier's, read from the same share of free land, weighed
  by how far the town lives off its land, that lifts the old rule's rate
  ([frontier.md](frontier.md)). It acts only where the frontier's rule is on,
  that is from landfall.
- **`k_a`** is how far the women of that age, by their own years of school,
  have gone from the old way of having children to the new: nothing below 3
  years, all of it at 9 and above, in a straight line between. Each age's women
  carry their own cohort's schooling, so the fall follows the cohorts through
  the ages, the young first. With `people.school_cut` off, `k_a` is nought:
  births then rise with income and free land and never fall with schooling,
  and children a woman never fall below `R0` while the town lives above a bare
  living.

**The families' schooling** is no longer capped at five years. A cohort turning
fifteen takes the years of school its families give at the town's income
(about the last ten years', as before) on a line in the log of income: 2 years
at 3 baskets a head and 5 at 8, so about 2.1 years more each time income
doubles (7.8 years at 20 baskets, 10.6 at 50), and 2 years below 3 baskets.
Or what the treasury paid for, if that is more (the schools acts,
[state.md](state.md)), and the university's years on top. **And never fewer
than its parents had**: the mean years of school of those aged 30 to 59, who
were 15 to 44, the ages births are read from, when the cohort was born. That
is one rule with no number of its own. Settlers bring the line's years at the
living abroad.

**What is no longer reckoned** while the people are played: the net rate
(`peopling::growth` reckons no births less deaths for a town; the sailings
still go, at `people.emigration` of a town in a complete dearth, at most a
half), the transition's slow measure of how well townsfolk live (`zbar`:
[transition.md](transition.md) is not called, and its facts are empty), and
the remainder of S1a (births are never below nothing, so nothing is short and
the four `ages_short_*` facts are not written but `ages_drift`). Crowding's and
a dearth's deaths were already the rows' own. Each town's rate of increase
(`pp_growth`, which the sweep's rates read) is written from the rows: its
people at the year's end over its people as the year began.

**What it adds:** children a woman for the island each year (births over the
women of 15 to 44, times thirty: the women-weighted mean of `tfr_a`), as the
series `ages_children` and the facts `ages_children_Y` at 1800, 1850, 1900,
1950, 2000 and the run's last year (each the mean of the nine years round it).
Only while played, so that the watcher's series and facts are as they were.

## Its numbers

Each was read once from its source by piece people-1 (3 December 2026),
before any island was played under the rule. `RISE` was read again by piece
"the hazards read again" (4 December 2026), with the bare living it rises
from, before any island was played under the two; nothing else has moved.
They are constants in `ages/births.rs` and not settings while the rows are not
the game's: a setting would change the game's parameters file with the switch
off. When the rows are the game's (S6) they become settings.

| name | value | source |
|---|---|---|
| `R0` | 4.15, computed | the stationary people of the hazards at a bare living, England about 1681 (played.md); the stationarity test above |
| `births::RISE` | 0.40 | from the people that stood still to the 1810s: England's GRR rose "by almost 50 per cent from slightly over 2.0 to almost 3.0" over the long eighteenth century, 1680 to 1820, read as 2.05 to 2.95, a rise of 0.44; women's age at first marriage fell from about 26.5 to 23.5 and those never married from perhaps 15 to 7 per cent, with marital fertility unchanged, which "would have sufficed to raise the GRR by almost the full amount", births out of wedlock the small rest: read as nine tenths. 0.9 x 0.44 = 0.40 (Wrigley, "Population growth: England, 1680-1820", ReFRESH 1, 1985, summarising Wrigley and Schofield 1981 and Wrigley 1983) |
| `births::TFR_LOW` | 1.7 | the middle of the rich countries' children a woman from 1975 to 2020, 1.5 to 1.9 (OECD; the World Bank's high-income group; from memory) |
| `births::RAMP` | 3 to 9 years | children a woman against women's mean years of school across countries about 2010 (the UN's births, Barro and Lee's schooling; from memory): below about 3 years nearly every country has 5.5 to 7.5; from 3 to 9 they fall steeply; above about 9 every country has 1.3 to 2.0. Read as a share of the way from one plateau to the other, since western Europe's old plateau (`R0`) was below the cross-section's |
| `births::FRONTIER` | 0.4 | about seven children a woman in the colonies against about five in an old country (Franklin 1751; Yasuba 1962; Easterlin 1976; colonial births of 45 to 55 a thousand; [frontier.md](frontier.md); from memory) |
| `births::LINE` | 2 years at 3 baskets, 5 at 8 | Morrisson and Murtin's long run of years of school, 1870 to 2010, and Barro and Lee's cross-section, against income a head in Maddison's 1990 dollars (from memory): about 2 years more each time income doubles from about $1,000 to $30,000, never flat below 12 to 13 years; about 2 years at $1,200 and 5 at $3,200 in 1870 to 1913. A basket a head is about $400 of 1990, the source's bare living (Maddison; Milanovic, Lindert and Williamson 2011). The line is the schooling a people at that income had, state and families together: the source cannot tell who paid, and does not need to |
| `people.y_still`, `people.ease` | 1.3, 2.1 | the people rule's own ([people.md](people.md)) |
| `people.school_cut` | on | the switch for the cut by schooling |

Why `school_cut` is on by default, when every new rule is born off: it is part
of the births that `people.played` reads, not a rule of its own; it acts only
beneath `played`, which is off, so the game's golden files cannot move; and
the switch is there to take the cut out (the ablation of piece S5), not to put
it in. It is written into a run's parameters only when off.

Why the frontier's lift on births is a number of its own, and not the old
rule's `frontier::lift`: that one multiplies a net rate (up to 2.1 times the
income term, 0.016 a year raised to 0.034), and on births it would give eight
children a woman at a bare living. The share of free land it reads is the
same.

## What sixteen islands show

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050     --params played.toml --set people.school_cut=true,false --out runs/births
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050     --params played.toml --set state.school_years=0 --out runs/births-no-book
```

with `played.toml` saying `people = { played = true }`. These were taken
before the bare living was read again (`R0` 3.82, `RISE` 0.25, the 1740s'
table). On 4 December 2026, 48 runs, none failed. Children a woman (`ages_children`, the mean of the nine
years round each year) and people, the mean of islands 1 to 8 with the
lowest and highest; "open loop" is piece people-1's projection of the same
rule on `main`'s incomes, the island as one district, with no crowding, dearth
or sailings and no parents' rule:

| settled | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| children a woman, played | 4.08 | 4.64 | 4.67 | 3.86 (3.61-4.37) | 2.06 | 1.70 | 1.70 |
| the open loop | 4.09 | 4.63 | 4.69 | 3.74 | 2.10 | 1.70 | 1.70 |
| played, no schools act | 4.08 | 4.64 | 4.67 | 3.86 | 3.11 | 2.67 (2.35-2.90) | 2.43 (2.12-2.67) |
| the open loop, no schools act | 4.09 | 4.63 | 4.69 | 3.74 | 3.11 | 2.67 | 2.97 |
| played, no cut | 4.08 | 4.64 | 4.68 | 4.76 | 4.76 | 4.68 | 4.10 |
| people, played, thousands | 135 | 175 | 297 | 607 | 1,160 | 1,275 | 1,017 |
| the open loop | 136 | 188 | 357 | 773 | 1,424 | 1,533 | 1,230 |
| `main` as played (people-1's sweep) | 135 | 202 | 364 | 680 | 1,003 | 1,121 | 1,226 |

| landfall | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| children a woman, played | 6.24 | 5.83 | 5.01 | 4.18 | 2.32 | 1.70 | 1.70 |
| played, no schools act | 6.24 | 5.83 | 5.01 | 4.18 | 3.26 | 2.88 | 2.76 |
| people, played, thousands | 5 | 58 | 218 | 636 | 1,814 | 2,789 | 2,440 |
| `main` as played (people-1's sweep) | 5 | 57 | 217 | 544 | 973 | 1,379 | 1,553 |

- **Births rise with income in the first century and fall with schooling
  after, on all eight settled islands**: from 4.1 children a woman in the
  1750s to 4.6 to 4.7 by 1810 to 1850, as income lifts marriage, and down
  from the 1860s as the young women pass three years of school, to 1.7 by
  1960 where the schools acts take every cohort past nine years. The people
  peak in 1984 or 1985 on all eight (people-1's open loop: 1982 or 1983) at
  1.18 to 1.40 million, and stand at 0.93 to 1.09 million in 2050.
- **At landfall births do not rise first**: free land lifts them to 6.2
  children a woman in the colony's first years (the frontier's 0.4), and they
  fall as the land fills, as they did in the colonies, to 5.0 by 1850 and 4.2
  by 1900; then with schooling as on the settled island. The colony's people
  are 17 per cent over `main`'s in 1900 and nearly twice them in 1950 to 2000
  (`main`'s transition cut its births from the 1850s, on its townsfolk's
  income); they peak between 2001 and 2017 at 2.3 to 3.6 million, where
  `main`'s colony is 1.4 to 1.8 million in 2050 and still growing. On
  islands 3 and 5 life at birth dips to 71 and 76 in 2000 as income a head
  falls under the numbers.
- **The rise after 2000 is gone.** With no schools act, people-1 found births
  rising again after 2000 on all sixteen islands, since each new cohort's
  schooling followed a falling income down. With the parents' rule, children
  a woman fall on every one of the sixteen from 2000 to 2050 (settled 2.67 to
  2.43, landfall 2.88 to 2.76), and the working ages' schooling never falls.
- **Families alone do not finish the fall.** With no schools act the women's
  schooling reaches 6 to 7.5 years and children a woman 2.1 to 2.9: every
  island keeps growing to 2050 (settled 2.6 to 3.9 million, landfall 4.9 to
  7.2), life at birth falls from 2000 to 2046 on five settled islands and all
  eight from landfall as income a head falls under the numbers (to 56 to 67
  years from landfall), and the schools acts are what bring the peak.
- **Without the cut**, children a woman stay at 4.7 to 4.8 from 1880 and the
  island grows to 14 to 18 million by 2050, life at birth falling back to
  about 40 as income comes down to a bare living: the old check, as it should
  be with the cut taken out.
- **Life at birth** with the cut is the calendar's medicine's, 68.5 in 1950,
  77 in 2000 and 81 in 2050 on every settled island; before 1900 it is a year
  or two under the open loop's, which has no crowding.

The tables in full, island by island, the commands and a chart of island 7
are in the notes of the piece (not in the repository).

## On the still people's base

On 4 December 2026, after `R0` 4.15 and `RISE` 0.40 were written and
committed, the islands were played with `people.played` and `people.far_cost`
on, under the old base and the new, each with the medicine of the chain and
without (the command and the four builds are in [medicine.md](medicine.md),
"Under the chain"). 64 runs, none failed. Settled, the mean of islands 1 to 8:

| | over 1750, 1800 | 1850 | 1900 | children a woman 1800 / 1850 / 1900 | income a head 1900 / 1950 / 2000 |
|---|---|---|---|---|---|
| band | 1.35 to 1.60 | 2.5 to 3.1 | 4.5 to 5.5 | | |
| the 1740s' base, the chain | 1.27 | 2.10 | 4.37 | 4.62 / 4.68 / 3.91 | 10.4 / 13.7 / 15.6 |
| the still people, the chain (this build) | 1.43 | 2.93 | 8.06 | 5.50 / 5.62 / 4.98 | 8.2 / 8.9 / 3.4 |

- **1800 and 1850 come into their bands, on all eight islands and six of
  eight.** The first century now grows as England's censuses did.
- **1900 is far past its band**: 8.1 times 1750 against 4.5 to 5.5. Children
  a woman stay at 5.5 to 5.7 until the 1860s, where England's fell from near
  six about 1816 to under five by the 1840s (Wrigley and Schofield 1981, from
  memory and rounded). The rule has no such fall: its rise
  rides income, which keeps rising, and its only fall is schooling, from the
  1860s. `RISE` read over 1681 to the 1810s puts all of England's peak into
  income's rise, and the island holds the peak for fifty years that England
  held for ten.
- **The island grows poor.** The people peak at 2.7 to 3.6 million in 1976 to
  1995 (1.0 to 1.4 million on the old base), and income a head in 2000 is
  about a fifth of the old base's (the real wage 1.0 against 5.6), a year of
  dearth comes back to two islands before 1900, and
  life at birth in 2000 is 74 where England's was 78, as the ideas of medicine
  act only as far as a town is fed.
- **As a ruler, not mended here.** With `RISE` at the old 0.25 and all else as
  this build (played once, for information, nothing taken from it), people
  over 1750 are 1.32, 2.38 and 5.47 in 1800, 1850 and 1900, and income a head
  in 2000 is 12.0: the excess is mostly `RISE`'s. What the island lacks is
  England's fall in births from 1816 to the 1840s, a fall with a cause (later
  and fewer marriages, by Wrigley and Schofield's reading), not a smaller
  number.

## What worries me

- **The book's acts still finish the fall.** At the islands' incomes the
  families' line takes the women's schooling to 6 to 8 years, two thirds of
  the way down the ramp; the treasury's schools acts, which are dated
  (from 1900, a generation apart), take it the rest. They are a named
  stand-in until the political mode enacts them.
- **From 1900 deaths read only the calendar's medicine** (`ages::MEDICINE`),
  so life at birth is nearly the same on every island. Since piece S3 they
  read three ideas of medicine the island finds ([medicine.md](medicine.md),
  `people.medicine`); this page's tables were taken before, under the
  calendar.
- **The settled island's first century grew too slowly** against England's
  censuses on the 1740s' base: people over 1750 were 1.29 in 1800, 2.20 in 1850
  and 4.49 in 1900 (the bands 1.35 to 1.60, 2.50 to 3.10 and 4.50 to 5.50; with
  S1a alone, 1.48, 2.66 and 4.98). At most `R0 x (1 + rise)` was 4.8 children a
  woman, England's level about 1750 and not its peak. On the still people's
  base it is 4.15 x 1.40 = 5.8, the 1810s' level. Either way a ruler, not
  mended by a number.
- **`RISE` is read over a long span** (1681 to the 1810s) as all of it the
  answer to living well. England's marriage answered to the real wage with a
  lag of decades, and the island's rise in births rides its own income, which
  doubles in its first fifty years (the backlog's early wage). When step 4
  spreads husbandry over a century, the island's rise will come later.
- **Food carries more since the bare living was read again**: 17 years of life
  at birth from a bare living to full (32 to 49), where it carried 14 (35 to
  49), so the hungry die more and the fed as before.
- **The colony is twice as many people** from 1950 as `main`'s: its births
  fall only with schooling, where `main`'s fell with its townsfolk's income
  from the 1850s, and the colony's schooling passes three years late. S5 reads
  it with hands counted by age and medicine as ideas.
- **The parents' cohort is an age band**, those aged 30 to 59, not the
  mothers themselves: a town that took many movers of those ages hands their
  schooling on as if they were its own parents.
- **Hands are not counted by these ages yet** (S2), and the children at school
  are still counted by the old capped line (`who_works`), so a cohort may
  carry more years of school than the month kept it out of work for.
