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
  `a`. On the re-read hazards it is 3.82. So at a bare living, with no free land
  and little school, births equal deaths, and `y_still` keeps its meaning by
  construction.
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
before any island was played under the rule, and none has been moved since.
They are constants in `ages/births.rs` and not settings while the rows are not
the game's: a setting would change the game's parameters file with the switch
off. When the rows are the game's (S6) they become settings.

| name | value | source |
|---|---|---|
| `R0` | 3.82, computed | the stationary people of the re-read hazards at a bare living (played.md) |
| `births::RISE` | 0.25 | England's children a woman rose about a third from the 1740s to the 1810s as the age at first marriage fell from about 26 to 23 and fewer stayed single; marriage carried about three quarters of the rise (Wrigley and Schofield 1981; Wrigley, Davies, Oeppen and Schofield 1997; from memory) |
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

(Filled in below from the sweeps of 4 December 2026.)

## What worries me

- **The book's acts still finish the fall.** At the islands' incomes the
  families' line takes the women's schooling to 6 to 8 years, two thirds of
  the way down the ramp; the treasury's schools acts, which are dated
  (from 1900, a generation apart), take it the rest. They are a named
  stand-in until the political mode enacts them.
- **From 1900 deaths read only the calendar's medicine** (`ages::MEDICINE`),
  so life at birth is nearly the same on every island; S3 brings medicine as
  ideas.
- **The parents' cohort is an age band**, those aged 30 to 59, not the
  mothers themselves: a town that took many movers of those ages hands their
  schooling on as if they were its own parents.
- **Hands are not counted by these ages yet** (S2), and the children at school
  are still counted by the old capped line (`who_works`), so a cohort may
  carry more years of school than the month kept it out of work for.
