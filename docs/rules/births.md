# Births by cohort

Switches: `people.enabled` ([played.md](played.md)), on in the game's rules,
and beneath it `people.school_cut`, on. Code: `src/ages/births.rs`, called from
`ages::year`. Test: `tests/births.rs`, and the unit tests in the module. Built
4 December 2026 as piece S1b of step 2 of the order of work toward a stable
core (people kept by town and age), the game's since S6 the same day, and since
the evening of that day comparing the young's living with the living they grew
up in: the rule the study of what births compare a wage to chose
([docs/designs/births-compare.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/births-compare.md)).

## What it is for

With the people kept by single years of age ([played.md](played.md)), the
births are read from the people themselves: from the women of 15 to 44, how
well they live against how they grew up, whether there is free land, and how
long each of their cohorts was at school.

## What it does

Once a year, in each town, from its rows as the year begins (after those who
took ship have gone and the settlers have come):

```
births = sum over ages 15 to 44 of  half the age's people x tfr_a / 30
tfr_a  = max(0, [ (1 - k_a) x R0 x lift  +  k_a x TFR_LOW ] x (1 + RISE x (1 - raised_a / y)))
k_a    = ramp(school_a, 3, 9)
lift   = 1 + 0.4 x the town's share of free land
```

In words: if the young live as they grew up, a woman has `R0` children in the
old way and `TFR_LOW` in the schooled way. If they live better, both rise, by
at most `RISE`. If they live worse, both fall.

- **`tfr_a`** is the children a woman of that age would have over her thirty
  years of having them at this year's rates. A half of each age are women.
- **`R0`** is the children a woman that replace a people at a bare living with
  nothing known of medicine. It is not written in: it is computed from the
  hazards ([played.md](played.md), "The bare living") at `y_still`, as
  `60 / sum over 15 to 44 of l_a`, where `l_a` is the share of one year's births
  alive at age `a`. On the hazards of a people that stood still (England about
  1681, life 32) it is 4.15, inside England's own 4.10 to 4.31 then.
- **`y`** is the town's baskets a head this year, after house rent and the
  rate on pay: the living the young have now. Rent is inside it, so a dear
  home lowers births with no channel of its own.
- **`raised_a`** is the living the women of that age grew up in: the town's
  `ybar` (the one each cohort's school is bought with) in the year their
  cohort turned fifteen, carried for life (`Carried::raised`). Movers,
  districts and students carry it by weighted means, as they carry their
  schooling. So over the ages 15 to 44 births compare this year's living with
  that of about a generation before.
- **`ybar`** is not a mean of ten years. Each year it moves a tenth of the way
  from last year's figure to this year's `y`, so this year weighs 0.1, the year
  before 0.09, and the year `k` back 0.1 x 0.9^k: its weight lies on average 9
  years back, and half of it in the last seven. A cohort turning fifteen so
  carries mostly the living of its childhood, centred on about age six, with
  about a fifth of the weight from before its women were born, and less than
  half (47 per cent) from the ages of 10 to 15.
- **The ten and the fifteen are borrowed.** The tenth is `ages::SCHOOL_YEARS_BACK`
  (10), the years over which a town's income is averaged for its children's
  school, and the fifteen is `SCHOOLED_AT`, the age at which a cohort takes its
  schooling and where the window of births opens. Births use both as schooling
  set them; neither has a source of its own, for schooling or for births.
- **`RISE`** is how far living better than one grew up lifts births, through
  earlier and more marriage, and `1 + RISE` the most it can.
- **`lift`** is the frontier's, read from the town's share of free land,
  weighed by how far the town lives off its land (`frontier.farmers`)
  ([frontier.md](frontier.md)). It acts only where the frontier's rule is on,
  that is from landfall.
- **`k_a`** is how far the women of that age, by their own years of school,
  have gone from the old way of having children to the new: nothing below 3
  years, all of it at 9 and above, in a straight line between. Each age's women
  carry their own cohort's schooling, so the fall follows the cohorts through
  the ages, the young first. With `people.school_cut` off, `k_a` is nought.
- However poor the town against its upbringing, nobody has fewer than no
  children (the `max`).

**Where `raised` comes from at first.** Each is set where the cohort's
schooling is set, at the living that schooling was bought with:

| who | `raised` | which way it pushes |
|---|---|---|
| the first rows, settled island | `y_still`, 1.3 baskets (the first people are made as a people at a bare living, `ages::make`) | the island of 1750 lives at about 1.46, so its first women live at 1.12 times what they grew up in, and births stand about 4 per cent high until about 1780 |
| the first rows, landfall | the living abroad in 1750 (`immigration::abroad`) | the colony lives at about 3.2 baskets, so its first women live at 2.1 times what they grew up in, and births stand about a fifth high in its first years (6.8 children a woman in the 1750s against 6.4 under the older rule) |
| rows taken up in a running island (`people.enabled` thrown on) | `y_still`, and the town's `ybar` begins there and climbs a tenth of the gap a year | the town lives far above a bare living by then, so births stand near the ceiling: a third high at 10 baskets a head (1 + 0.4 x (1 - 1.3 / 10) = 1.35), until the cohorts that turned fifteen in the first decade or so after it pass 44 |
| settlers | the living abroad in the year they come | as their schooling |
| a new town | its donor's `ybar`, copied at its founding (`peopling::open_town`) | none: a founding already copies the donor's wage, prices and knowledge. Before 4 December 2026 a new town's `ybar` climbed from nought a tenth of the gap a year, so its first young were schooled as if poor |

Each of these is a judgement, named here.

**The families' schooling** is no longer capped at five years. A cohort turning
fifteen takes the years of school its families give at the town's income
(`ybar`, as before) on a line in the log of income: 2 years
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

### What the form does, and what it does not

**What it does.**

- **A standard that moves.** Nothing pulls a growing island toward a fixed bare
  living. Under the older rule, which compared income with `y_still`, the still
  people's reading ran away: 7.8 times 1750 by 1900 and poor after. Under this
  one it does not: 3.6 times 1750 in 1900, at most 4.1 on any island.
- **No floor.** `TFR_LOW` is the level a schooled people has while it lives as
  it grew up. Births move round it: 1.67 to 1.81 children a woman, the decade
  means of eight islands after 1960, where the older rule lay on 1.70 to the
  third place.
- **No number of its own.** The lag comes from the ages and from schooling's
  running mean of income, whose ten years and fifteen it borrows (above).
  `people.ease`, tuned with no record, went.
- **Rent inside `y`.** A dearer home lowers births as soon as the ground can
  make one dear. Today rent is pegged to the wage before 1901 and the game's
  home presses hardest about 1970 to 2000, so it is a cause the game carries,
  not yet one that bites.
- **A check where nothing grows.** An island above its bare living with no new
  methods grows, its living falls under what it grew up with, and births fall
  under `R0`.

**What it does not explain.** The record gives these to other causes, which the
game does not hold yet (each source is listed in full on the study page,
[births-compare.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/births-compare.md), "Sources"):

- **the rise to 1816**: mostly a shift of marriage at the same wage (Crafts and
  Mills 2020), with wage work for life, which let the young marry without
  waiting for land, among the causes put forward (Goldstone 1986);
- **the fall after 1816**: relief cut back (Boyer 1989: births 17 to 25 per cent
  higher in parishes that paid for a child; disputed by Wrigley and Smith 2020
  and by Clark and Page 2019) and a home growing dear against the wage (Boyer's
  -0.28 to crowding; Clark 2002). The fall the island shows, 4.65 children a
  woman in 1800 to 4.32 in the 1830s, is the end of its own farm surge, which
  England did not have, not England's fall;
- **the boom and the bust** after 1945: much of it the timing of births, which
  births spread over 15 to 44 cannot carry. England's yearly rate swung from
  2.93 in 1964 to 1.66 in 1977 while the completed families of women born 1920
  to 1979 stayed between 1.89 and 2.42 (ONS 2023; ONS 2024a; Stripe 2019);
- **most of the fall after 2010**: from 2010 to 2020 England's children a woman
  fell from 1.94 to 1.58 (ONS 2013; ONS 2021), 0.36, and the island's from 1.71
  to 1.68 (the means of the five years round each), 0.03: about a twelfth of
  England's fall.

## Its numbers

Not all were come by the same way. `TFR_LOW`, `RAMP`, `LINE` and
`frontier.births` were read from their sources by piece people-1 (3 December
2026), before any island was played under births. The still people's hazards,
which give `R0`, and `RISE` 0.40 were read by the piece "the hazards read
again" (4 December 2026, [played.md](played.md)) and played under the older
rule before the study took them. The source of `raised` and the form of the
rule are the study's, whose page was committed (27114c0) before the code that
played it (5393be8). `people.y_still` was tuned on islands; `y` and
`frontier.farmers` are judgements; the ten years and the fifteen behind
`raised` are borrowed from schooling (above). The comparison with the young's
upbringing and the still people's reading were chosen together after both
readings had been played under three rules, for the rule's form, not for a
band.

| name | value | source |
|---|---|---|
| `R0` | 4.15, computed | the stationary people of the hazards at a bare living: Coale and Demeny's West at life 32, England about 1681, a people that stood still (Wrigley, "Population growth: England, 1680-1820", *ReFRESH* 1, 1985); not written in ([played.md](played.md), "The bare living") |
| `births::RISE` | 0.40 | England's gross reproduction rate rose from a little over 2.0 to almost 3.0 from 1681 to the 1810s, nearly all of it marriage: 0.9 x 0.44 (Wrigley 1985). The words allow 0.40 to 0.45; 0.40 is the low end. The source measures a shift of marriage over 130 years, much of it not an answer to the wage (Crafts and Mills 2020); here it is the slope where the young live as they grew up, and the ceiling. A check, not a source: the short-run answers of English births to the wage are 0.12 (Lee and Anderson 2002), 0.21 to 0.32 (Møller and Sharp 2014), 0.23 to 0.51 (Kelly and Ó Gráda 2012), and 0.44 across parishes (Boyer 1989) |
| `raised` | the town's `ybar` when the cohort turned fifteen | after Easterlin's yardstick, the parents' income when the young were in their teens (R. A. Easterlin, *Birth and Fortune*, 1987, as quoted in D. J. Macunovich 2011). `ybar` reads mostly the childhood years, not the teens (above): its ten (`SCHOOL_YEARS_BACK`) and fifteen (`SCHOOLED_AT`) are schooling's, borrowed, with no source of their own. It adds no number to the game |
| `y` | baskets a head, after rent and the rate on pay | the game's, which births have always read; a judgement named before any island ([births-compare.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/births-compare.md), `relative`) |
| `births::TFR_LOW` | 1.7 | the middle of the rich countries' children a woman from 1975 to 2020, 1.5 to 1.9 (OECD; the World Bank's high-income group; from memory). A period rate: the year's births to women of each age, summed over the ages, which falls below what women end with while they have their children later |
| `births::RAMP` | 3 to 9 years | children a woman against women's mean years of school across countries about 2010 (the UN's births, Barro and Lee's schooling; from memory): below about 3 years nearly every country has 5.5 to 7.5; from 3 to 9 they fall steeply; above about 9 every country has 1.3 to 2.0 |
| `frontier.births` | 0.4 | about seven children a woman in the colonies against about five in an old country (Franklin 1751; Yasuba 1962; Easterlin 1976; [frontier.md](frontier.md); from memory) |
| `frontier.farmers` | 0.5 | a judgement: the share of a colony's hands on its land at which a town counts as living wholly off its land ([frontier.md](frontier.md)) |
| `births::LINE` | 2 years at 3 baskets, 5 at 8 | Morrisson and Murtin's long run of years of school against Maddison's income a head, 1870 to 1913, which gives its two points: about 2 years at $1,200 and 5 at $3,200 of 1990 (from memory); their run to 2010 and Barro and Lee's cross-section bear the line out above them. A basket a head is about $400 of 1990 |
| `people.y_still` | 1.3 | tuned under the old net rate on seeds 1 to 6, kept, not refitted ([people.md](people.md)). Births no longer compare income with it: it is food's nought in the hazards, where `R0` is read, the shape of the first rows, and the first rows' `raised` |
| `people.school_cut` | on | the switch for the cut by schooling, which may be thrown in a running island |

The constants (`RISE`, `TFR_LOW`, `RAMP`, `LINE`) stay constants of
`ages/births.rs`: each is one reading with its source, and none is a dial.
The gauge of elegance went from 724 to 723 with this rule: `people.ease`
went, and `RISE` is one item with a new value.

**Until 4 December 2026** births compared a town's income with the fixed bare
living, `inc = 1 - (y_still / y)^ease`, with `RISE` 0.25 on England's hazards of
the 1740s (life 35, `R0` 3.82). The curve was nearly flat from 1800, so after
1800 only schooling moved births, and every island lay on 1.70 from about
1960. On the still people's reading that rule ran away (7.8 times 1750 by
1900), so the game had kept the 1740s, a growing people read as a still one.
Git's history keeps the rule; the study page keeps its numbers.

## Watchers

Read by nothing, for the tests by place that the study could not read
(Boyer's richer parishes, Aksoy's dearer homes):

- the series `births_y_raised`: the island's women of 15 to 44, their mean
  `y / raised`, the year's figure in its twelve months; it only watches, so
  like the ages' series it is left out of a run's fingerprint
  (`accounts::own_series`) and a live game is sent it with the year's figures;
- in the record (`run.bin`), a number a town a year: `town_births`, the year's
  births; `town_rent`, house rent a head in baskets, the year's mean of the
  month's rent bill over the town's people and the cost of the basket a head
  there (townsfolk pay it and country folk do not, so it is a head of the whole
  town); and `town_y_raised`, the women's mean `y / raised`. A record made
  before 4 December 2026 has none of the three. Where the people are thrown off
  in a running island, each year after holds no births and no number.

## What sixteen islands show

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall \
    --end-year 2050 --standing --out runs/births
```

On 4 December 2026, 16 runs a side, none failed, against `main` the same day
(the older rule on the 1740s' reading). The mean of islands 1 to 8, with the
least and greatest:

| settled | `main` | this rule | England or band |
|---|---|---|---|
| people over 1750, 1800 | 1.27 | 1.25 (1.20-1.32) | 1.46-1.50; band 1.35-1.60 |
| 1850 | 2.12 | 1.89 (1.81-2.00) | 2.83-2.90; band 2.5-3.1 |
| 1900 | 4.29 | 3.58 (3.32-4.10) | 5.14-5.28; band 4.5-5.5 |
| 2000 | 8.46 | 6.59 (5.50-7.99) | |
| the peak, over 1750 (year) | 8.71 (1980) | 6.83 (1982) | |
| children a woman, 1750 / 1800 / 1830 / 1850 | 4.03 / 4.62 / 4.65 / 4.68 | 4.32 / 4.65 / 4.32 / 4.47 | 4.73 / 4.97 / 4.83 / 4.85 |
| children a woman, decade means 1960 to 2050 | 1.70 to 1.71 | 1.67 to 1.81 | 1.56 to 2.71 |
| births a thousand, 1750 | 29.9 | 32.2 | 33.0 |
| deaths a thousand, 1750 | 28.8 | 31.2 | 24.6 |
| life at birth, 1750 / 1900 / 2000 | 35.0 / 56.8 / 77.7 | 32.4 / 55.9 / 73.9 | 37-40 / / 77.8 |
| income a head, 2000, baskets | 17.1 | 18.8 | |
| the real wage, linked, 2000 (1750 = 1) | 19.78 | 20.65 | 15.4 (Clark's labourers) |
| the lorry, tractor and combine, mean year | 1940 / 1937 / 1949 | 1952 / 1950 / 1962 | |
| germ theory, antibiotics, modern medicine | 1878 / 1937 / 1981 | 1882 / 1942 / 1988 | |
| years with hunger 1901-2050, a run | 0.25 | 0.75 | none |
| written check, rows met of 29 | 17 | 15 | |

| landfall | `main` | this rule |
|---|---|---|
| people over 1750, 1900 / 2000 | 121 / 559 | 102 / 493 |
| children a woman, 1750 / 1850 / 1900 | 6.36 / 5.09 / 4.39 | 6.80 / 4.73 / 4.54 |
| children a woman, decade means 1960 to 2050 | 1.70 to 1.97 | 1.61 to 2.09 |
| life at birth, 1750 / 2000 | 40.0 / 79.4 | 38.5 / 79.5 |
| the lorry, the combine, modern medicine | 1916 / 1938 / 1967 | 1916 / 1938 / 1967 |
| years with hunger 1901-2050, a run | 0 | 0.12 |
| written check, of 25; the colony's check, of 24 | 12; 14 | 11; 13 |

- **The runaway is gone,** by the rule's form, with its number set before any
  island. The rule's own three tests, set before any island, hold on all eight
  islands: none past 6 times 1750 in 1900 (3.32 to 4.10); income a head in
  2000 above half of `main`'s on every island (it is higher on six); and after
  1960 at least 0.1 between the highest and lowest decade of children a woman
  on every island (0.11 to 0.23).
- **The first century is slower than `main`'s,** and further under England's:
  from 1800 to 1850 the gap is about four fifths births (32.6 a thousand
  against England's 37.4), the rule's own fall riding the island's early wage
  (above, "What it does not explain").
- **Births at rest move.** They rise above 1.7 after 1960 while the young live
  better than they grew up, and fall under it after 2000 as the women's `y /
  raised` falls from 1.10 to 0.99 (settled) and 0.94 to 0.91 (landfall).
- **The two rows of the written check lost** are the first railway (1839
  against a band of 1820 to 1835) and railway in 1900 (4.02 km a thousand
  people against at most 4.0): both a smaller island. A third sits on its edge:
  people in 2050 over 1900, 1.51 against a band from 1.50.
- **Landfall** loses one row of each check, the same one: years with hunger
  after 1901 (one year on one island).

### The price, until step 4

The rule is taken before step 4 (knowledge and the clock) on purpose: the
choice rests on its form, which step 4 does not change, and step 4 should read
its own numbers on the births rule the game keeps. The price, paid knowingly:

- **Life at birth in 2000 is 73.9, not 77.7** (England 77.8), and industry
  comes about 12 years later on the mean: the lorry 1952 against 1940, modern
  medicine 1988 against 1981. Both are one path through the tree: its ideas are
  found on plain units made since 1750, and their thresholds were read on the
  game's own islands, so a smaller island learns later. The game's 77.7 met
  England's because the thresholds were read on its islands; a band met by a
  number read on islands is not a finding. Step 4 is to decide how an island
  comes by an idea.
- **The start dies like England of 1681**: life at birth 32.4 in 1750 and 31.2
  deaths a thousand, where England in 1750 had 37 to 40 and 24.6. A fault of
  the start, its own piece: deaths of 1750 that are England's, by a cause that
  is not food.
- **Years with hunger after 1901** are 0.75 a run against 0.25. Every one is
  the same turn the game has too: a new working takes a third of a rich
  hamlet's hands at the year's turn, the farms empty, and the hamlet's grain,
  a quarter of its city's price, may climb only 12 per cent a month, so nothing
  is carted in. A fault of shared code, traced by the probe
  `examples/births_faults.rs` (8590323) and not yet mended; this rule makes
  more such hamlets, not a new cause.

## What waits

- **The young's pay, or income a head.** `y` counts children and the old as
  heads, so a town's living falls as it ages; that is about a third of the fall
  after 2000. Easterlin measured the young man's own earnings. An arm for after
  step 4's early wage, with a ten-year mean of the young's pay by town.
- **Every age answering, or each cohort once.** In the rule every age from 15
  to 44 answers every year; in the record the margin was marriage, so the young
  answered. A cohort answering at the age it marries and carrying its answer
  would put the answer on the young and shorten the lag. The same arm, after
  step 4.
- **`TFR_LOW` and the ceiling.** `1 + RISE` caps schooled births at 2.38,
  whatever the island does. England's 2.93 in 1964 needed 1.72; much of the
  boom was timing. Whether `TFR_LOW` should be held against completed
  families (1.89 to 2.42 for women born 1920 to 1979 in England and Wales), or
  be replacement at the town's own deaths, is open.
- **The schools acts' dates** still bring every island to `TFR_LOW`'s level at
  rest about 1960. The floor is gone in form; the level still arrives by date,
  until step 4 makes the book's dates causes.

## What worries me

- **The first century answers the island's early wage.** Improved husbandry
  gives its whole lift within 15 to 37 years, and the island's real wage nearly
  doubles by 1800 against England's flat one. The young of 1810 to 1840 grew up
  in that surge, so they live only a little better than they grew up, and
  births fall. When step 4 spreads husbandry over a century, `y / raised` will
  sit near 1 before 1800 and the first century will slow further. Births'
  rulers are to be read again then, and nothing in births changed to meet
  them.
- **The colony's first women** read their upbringing at the living abroad,
  which is far under the colony's: births stand about a fifth over the frontier's
  own lift in the colony's first years. A judgement, named above.
- **The parents' cohort is an age band**, those aged 30 to 59, not the
  mothers themselves: a town that took many movers of those ages hands their
  schooling on as if they were its own parents.
