# Births by cohort

Switches: `people.enabled` ([played.md](played.md)), on in the game's rules,
and beneath it `people.school_cut`, on. Code: `src/ages/births.rs`, called from
`ages::year`. Test: `tests/births.rs`. Built 4 December 2026 as piece S1b of
step 2 of the order of work toward a stable core (people kept by town and
age), and the game's since S6 the same day.

## What it is for

With the people kept by single years of age ([played.md](played.md)), the
births are read from the people themselves: from the women of 15 to 44, how
well they live, whether there is free land, and how long each of their
cohorts was at school: the agreed design, "a rate that falls with income
and schooling".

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
  hazards ([played.md](played.md), "The bare living") at `y_still`, as
  `60 / sum over 15 to 44 of l_a`, where `l_a` is the share of one year's births
  alive at age `a`. On the hazards of a bare living (England in the 1740s, life
  at birth 35) it is 3.82. So at a bare living, with no free land and little
  school, births equal deaths, and `y_still` keeps its meaning by
  construction. England in the 1740s was growing slowly, its births 6 to 13 per
  cent above the `R0` its deaths give: the table is of a people a little above
  a bare living, read as one at it ("The still people", below).
- **`inc`** is how well the town lives, from nought at a bare living
  (`people.y_still`, 1.3 baskets a head) toward one at plenty, at the people
  rule's own pace (`people.ease`, 2.1). Below a bare living it is below
  nought: fewer marry in hard years, the preventive check. However poor the
  town, nobody has fewer than no children (the `max`).
- **`rise`** is how far plenty raises births, through earlier and more
  marriage.
- **`lift`** is the frontier's, read from the town's share of free land,
  weighed by how far the town lives off its land (`frontier.farmers`)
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

Each town's rate of increase (`pp_growth`, which the sweep's rates read) is
written from the rows: its people at the year's end over its people as the
year began.

**What it adds:** children a woman for the island each year (births over the
women of 15 to 44, times thirty: the women-weighted mean of `tfr_a`), as the
series `ages_children` and the facts `ages_children_Y` at 1800, 1850, 1900,
1950, 2000 and the run's last year (each the mean of the nine years round it).

## Its numbers

Each was read once from its source by piece people-1 (3 December 2026),
before any island was played under the rule. The bare living (`R0` 3.82 and
the hazards) and `RISE` 0.25 were then played: in people-1's sweep and others
on 3 and 4 December, and as "the chain" of [medicine.md](medicine.md), "Under
the chain". On 4 December 2026 the piece "the hazards read again" read both
again at England about 1681 ("The still people", below), and that reading was
played too. The game's move (S6) took the 1740s' reading for the game after
both had been played, because under the still people's reading births had no
answer to the real wage and the island grew far past its bands after 1816
([played.md](played.md), "Why the 1740s and not a people that stood still").
So the reading is a source's, not fitted to a band; the choice between the two
readings was made after seeing both played.

| name | value | source |
|---|---|---|
| `R0` | 3.82, computed | the stationary people of the hazards at a bare living, England in the 1740s ([played.md](played.md), "The bare living"); not written in |
| `births::RISE` | 0.25 | England's children a woman rose about a third from the 1740s to the 1810s as the age at marriage fell, and marriage carried about three quarters of the rise: 0.75 x 0.33, read as a quarter (Wrigley and Schofield 1981; Wrigley, Davies, Oeppen and Schofield 1997; from memory). Read over the same span as the bare living it rises from |
| `births::TFR_LOW` | 1.7 | the middle of the rich countries' children a woman from 1975 to 2020, 1.5 to 1.9 (OECD; the World Bank's high-income group; from memory) |
| `births::RAMP` | 3 to 9 years | children a woman against women's mean years of school across countries about 2010 (the UN's births, Barro and Lee's schooling; from memory): below about 3 years nearly every country has 5.5 to 7.5; from 3 to 9 they fall steeply; above about 9 every country has 1.3 to 2.0. Read as a share of the way from one plateau to the other, since western Europe's old plateau (`R0`) was below the cross-section's |
| `frontier.births` | 0.4 | about seven children a woman in the colonies against about five in an old country (Franklin 1751; Yasuba 1962; Easterlin 1976; colonial births of 45 to 55 a thousand; [frontier.md](frontier.md); from memory) |
| `frontier.farmers` | 0.5 | a judgement, not a measurement: the share of a colony's hands on its land at which a town counts as living wholly off its land ([frontier.md](frontier.md)) |
| `births::LINE` | 2 years at 3 baskets, 5 at 8 | Morrisson and Murtin's long run of years of school, 1870 to 2010, and Barro and Lee's cross-section, against income a head in Maddison's 1990 dollars (from memory): about 2 years more each time income doubles from about $1,000 to $30,000, never flat below 12 to 13 years; about 2 years at $1,200 and 5 at $3,200 in 1870 to 1913. A basket a head is about $400 of 1990, the source's bare living (Maddison; Milanovic, Lindert and Williamson 2011). The line is the schooling a people at that income had, state and families together: the source cannot tell who paid, and does not need to |
| `people.y_still`, `people.ease` | 1.3, 2.1 | tuned under the old net rate on seeds 1 to 6 (`ease` with no record of how), kept, not refitted ([people.md](people.md)) |
| `people.school_cut` | on | the switch for the cut by schooling, which may be thrown in a running island |

The constants (`RISE`, `TFR_LOW`, `RAMP`, `LINE`) stay constants of
`ages/births.rs`: each is one reading with its source, and none is a dial.

### The still people

The piece "the hazards read again" (4 December 2026) read the bare living at
England about 1681, a people that stood still (life 32, `R0` 4.15, inside its
own children a woman of 4.10 to 4.31), and `RISE` over 1681 to the 1810s, from
a GRR of 2.05 to 2.95, nine tenths of it marriage: 0.9 x 0.44 = 0.40 (Wrigley,
"Population growth: England, 1680-1820", ReFRESH 1, 1985). It is the better
reading of what `y_still` means, and the game does not take it yet: played,
births held at 5.5 to 5.7 children a woman until the 1860s, where England's
fell from near six about 1816 to under five by the 1840s, and the island grew
to 8.1 times 1750 by 1900 and poor after ("On the still people's base",
below). It waits for births to answer to the real wage of the early nineteenth
century, a fall with a cause, not a smaller number.

## What sixteen islands show

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050     --params played.toml --set people.school_cut=true,false --out runs/births
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050     --params played.toml --set state.school_years=0 --out runs/births-no-book
```

with `played.toml` saying `people = { played = true }`, when the people kept by
age were a switch beside the older rule. These were taken on the 1740s' bare
living the game has (`R0` 3.82, `RISE` 0.25), but under the calendar's
medicine and with the hands counted the older way; what the game does now is on
[played.md](played.md), "What eight islands show". On 4 December 2026, 48 runs,
none failed. Children a woman (`ages_children`, the mean of the nine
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

The reading the game did not take ("The still people", above). On 4 December
2026, after `R0` 4.15 and `RISE` 0.40 were written and committed, the islands
were played with `people.played` and `people.far_cost`
on, under the old base and the new, each with the medicine of the chain and
without (the command and the four builds are in [medicine.md](medicine.md),
"Under the chain"). 64 runs, none failed. Settled, the mean of islands 1 to 8:

| | over 1750, 1800 | 1850 | 1900 | children a woman 1800 / 1850 / 1900 | income a head 1900 / 1950 / 2000 |
|---|---|---|---|---|---|
| band | 1.35 to 1.60 | 2.5 to 3.1 | 4.5 to 5.5 | | |
| the 1740s' base, the chain | 1.27 | 2.10 | 4.37 | 4.62 / 4.68 / 3.91 | 10.4 / 13.7 / 15.6 |
| the still people, the chain (the piece's build, not taken) | 1.43 | 2.93 | 8.06 | 5.50 / 5.62 / 4.98 | 8.2 / 8.9 / 3.4 |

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
- **As a ruler, not mended here.** With `RISE` at 0.25 (the game's) and all else as
  the still people's build (played once, for information, nothing taken from it), people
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
- **The settled island's first century grows too slowly** against England's
  censuses: people over 1750 are 1.27 in 1800, 2.12 in 1850 and 4.29 in 1900
  (the bands 1.35 to 1.60, 2.50 to 3.10 and 4.50 to 5.50). At most
  `R0 x (1 + rise)` is 4.8 children a woman, England's level about 1750 and not
  its peak. The still people's reading reaches the peak but holds it fifty
  years. A ruler, not mended by a number: what is missing is births' answer to
  the real wage.
- **`RISE` is read as all of it the answer to living well.** England's
  marriage answered to the real wage with a lag of decades, and the island's
  rise in births rides its own income, which doubles in its first fifty years
  (the backlog's early wage). When step 4 spreads husbandry over a century, the
  island's rise will come later.
- **The colony is more people than `main`'s was** from 1900: 1.8 times in 2000
  (2.8 million against 1.6), and 2.7 times the settled island in 2050, where
  the colony's check asks at most one and a half. Its births fall only with
  schooling, and the colony's schooling passes three years late.
- **The parents' cohort is an age band**, those aged 30 to 59, not the
  mothers themselves: a town that took many movers of those ages hands their
  schooling on as if they were its own parents.
