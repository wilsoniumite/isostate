# What births compare a wage to: two rules, played beside today's

A study page, written on 4 December 2026 before any island was played under either rule.
It was a study's prototype: the two rules sat behind one study setting, `births.compare`,
whose default (`today`) was the game as it stood, to the bit.

**What became of it.** The study chose `relative` on the still people's reading, for its
form: a standard that moves, no floor, no number of its own. The same day it became the
game's rule ([births.md](../rules/births.md)), and `today`, `needs`, the setting
`births.compare`, `births.rise`, `people.ease`, the 1740s' reading and the file
`still.toml` named below all went; the study's code is in git's history (5393be8). The page
is kept as it was written, with five corrections the study's skeptics found and two the
review before landing found, each marked "corrected" where it stands, and a last section,
"What the islands showed", added after. Where it points to a section of births.md, that is
births.md as it stood when the page was written, in git's history (27114c0).

The study of the same day ("what births compare a wage to") had four readers (the code,
England before 1870, England after 1945, the rulers) and three designers, each drawing a
rule from one angle: relative income, what a wage buys of a family's needs, and the real
wage read with a lag. Two of the three are one rule, and are built once, as `relative`
(below). The third is `needs`. Every number on this page has its source beside it, read
before any island was played; a number no source can give is named a judgement.

## Why the rule is asked again

Today births compare a town's income with a fixed bare living, `people.y_still` (1.3
baskets a head), through `inc = 1 - (y_still / y)^ease` ([births.md](../rules/births.md)).
The curve is nearly flat from 1800 (`inc` above 0.85), so after 1800 nothing but schooling
moves births. Schooling then gives a floor of 1.7 children a woman (`TFR_LOW`), which every
island reaches about 1960, through the dates of the treasury's schools acts. On the still
people's reading of the bare living (England about 1681, below) the island runs to 8.1
times 1750 by 1900 and grows poor, because nothing pulls births down when the living stalls
([births.md](../rules/births.md), "On the still people's base"). So the game kept the
1740s' reading, whose first century is slow: 1.27, 2.12 and 4.29 times 1750 in 1800, 1850
and 1900, against bands of 1.35 to 1.60, 2.5 to 3.1 and 4.5 to 5.5.

The question here is narrower than England's first century. Which comparison removes the
pull toward a bare living, and the floor, by a cause; and what each does to the island.

## The setting

`births.compare` takes three values:

- `today`: the game's rule, unchanged. Every run is `main`'s to the bit.
- `relative`: births compare how the town lives this year with how each age's women lived
  as they grew up.
- `needs`: births compare what a child costs, in wages, with what it cost at a bare living.

`births.rise` is today's `RISE`, made readable for this study (default 0.25), so that
`today` can be played on the still people's reading too. `relative` keeps its own 0.40 on
both readings.

## The two readings of the bare living

| reading | `ages.hazard` | `ages.food` | `RISE` under `today` | `R0` | source |
|---|---|---|---|---|---|
| the 1740s (the game's) | 0.0308, 0.0201, 0.1023 | 0.65, 0.47, 0.26 | 0.25 | 3.82, computed | Coale and Demeny's West tables, both sexes, at life 35, England in the 1740s ([births.md](../rules/births.md), [played.md](../rules/played.md)) |
| the still people's | 0.0349, 0.0222, 0.1095 | 0.77, 0.57, 0.32 | 0.40 | 4.15, computed | the West tables at life 32, England about 1681, a people that stood still (E. A. Wrigley, "Population growth: England, 1680-1820", *ReFRESH* 1, 1985); `RISE` from the rise of the gross reproduction rate (GRR, the daughters a woman would bear at the year's rates) of 2.05 to 2.95 from 1681 to the 1810s, nine tenths of it marriage: 0.9 x 0.44 ([births.md](../rules/births.md), "The still people"; *corrected* under `relative` below: the source's words are "a little over 2.0" and "almost 3.0") |

The still people's reading is a parameters file, `still.toml`, laid over the game's rules
(`--params still.toml`): the two `ages` settings and `births.rise` 0.40. `R0` is not written
in: it is computed from the hazards at a bare living, 4.15 under `still.toml` and 3.82
without it. Its test: 4.15 lies in England's own 4.10 to 4.31 about 1681 (Wrigley 1985,
the GRR "slightly over 2.0" at 105 boys to 100 girls).

## `relative`

```
tfr_a = max(0, [ (1 - k_a) x R0 x lift + k_a x TFR_LOW ] x (1 + RISE_R x (1 - raised_a / y)))
```

In words: if the young live as they grew up, a woman has `R0` children in the old way and
`TFR_LOW` in the new. If they live better than they grew up, both rise, by at most
`RISE_R`; if worse, both fall. There is no fixed bare living in it, no floor and no year.
The lag comes from the ages: a woman of age `a` carries the town's ten-year mean income of
`a - 15` years ago, so over the ages 15 to 44 births compare this year's living with that
of about a generation before. (*Corrected:* `ybar` is not a mean of ten years but a running
mean that moves a tenth of the way to each year's income, so its weight lies on average nine
years back, and a cohort of fifteen carries mostly its childhood's living; the ten and the
fifteen are schooling's, borrowed, with no source of their own: [births.md](../rules/births.md).)

| name | value | source |
|---|---|---|
| `RISE_R` | 0.40 on both readings | the whole range England's marriage moved, 1681 to the 1810s: GRR 2.05 to 2.95, nine tenths of it marriage (Wrigley 1985). With this shape it is also the elasticity of births to the young's living where they live as they grew up. A check, not a source: the published elasticities of English births to the real wage are 0.12 (Lee and Anderson 2002), 0.21 to 0.32 (Møller and Sharp 2014), 0.23 to 0.51 (Kelly and Ó Gráda 2012), 0.54 for 1761 to 1850 (Crafts and Mills 2020) and 0.44 across parishes in 1826-30 (Boyer 1989). *Corrected:* the source measures a shift of marriage over 130 years, much of it not an answer to the wage (Crafts and Mills 2020), and its words ("a little over 2.0" to "almost 3.0", 0.9 x 0.44) allow 0.40 to 0.45; 0.40 is read at their low end. Here it serves as a slope and as the ceiling of the factor, 1.4 |
| `y` | this year's baskets a head, after house rent and the rate on pay | the game's `y`, which births read today |
| `raised_a` | the town's `ybar` in the year the cohort turned fifteen, carried for life | Easterlin's yardstick, the parents' income when the young were in their teens (R. A. Easterlin, *Birth and Fortune*, 2nd edition 1987, as quoted in D. J. Macunovich, 2011). `ybar` is the game's ten-year mean, the one each cohort's school is bought with |
| the first rows | `y_still` on the settled start; the living abroad (`immigration::abroad`) at landfall | set where their schooling is set today: the first people are made at a bare living, at landfall from abroad |
| rows taken up | `y_still` | as their schooling |
| settlers | the living abroad in the year they come | as their schooling (`ages::came`) |
| a new town | its `ybar` copied from its donor | a founding already copies the donor's wage, prices and knowledge (`peopling::open_town`); today a new town's `ybar` climbs from nought, a tenth of the gap a year, which under this rule would give its young births at their most for years |
| `TFR_LOW`, `RAMP`, `LINE`, `frontier.births` | 1.7; 3 to 9 years; 2 years at 3 baskets and 5 at 8; 0.4 | as today ([births.md](../rules/births.md), "Its numbers") |

**Two designs, one rule.** The study's third design, the real wage read with a lag, found
that the literal rule (births answer the wage of some decades ago against a fixed bare
living) only delays the runaway, and moved its lag into the anchor: births answer the wage
against a standard that follows it about 16 years late (M. L. Olney, "Fertility and the
standard of living in early modern England", *Journal of Economic History* 43, 1983). Its
designer called that relative income's twin at the scale of the town. The evidence for both
is the same: Easterlin's; Olney's lag; and the finding that the preventive check fades once
England's wage starts to rise, read as an anchor that moves. *Corrected:* that fading is
Nicolini's (2007: -0.07 for 1741 to 1840). Crafts and Mills (2020) find the reverse: a
level answer that lasted (0.54 for 1761 to 1850, their Table 3), plus a shift of the
schedule. Reading either as a standard that moves is ours, not theirs. The cohort's form
adds no number, since its lag comes from the ages. The town's form adds two: an answer to
the wage picked from a range of 0.21 to 0.80, and Olney's 16 years read into another form.
So the two are built once, in the cohort's form.

**Judgements, named.** The young's living is `y`, baskets a head, and not `y` a hand nor
the wage: it is the one measure of living every people's rule reads, and rent and the rate
on pay are already inside it; its cost is that it counts children and the old as heads, so a
town's living falls as it ages. Every age reads its own comparison against what its own
cohort carries.

**What it would delete if taken:** `people.ease`; `y_still` from births (it stays in the
hazards and the start); the floor reached about 1960; the 1740s' reading. **Adds:** one
column a cohort carries, and no number. The gauge of elegance would go from 724 to 723.

## `needs`

```
tfr_a = [ (1 - k_a) x R0 x (C_still / C)^e  +  k_a x TFR_LOW x (C_ref / C)^e ] x lift
C     = (p + r) / w  +  tau
```

In words: a child costs its basket at the town's prices, its room at the town's rent, and a
share of its mother's working time, all counted in the town's wage. Births answer that cost
against what it was at a bare living. A woman has the children her way of life gives at the
cost it was read at, more as a child grows cheaper against the wage, fewer as it grows
dearer. Because the mother's time is priced at the wage, a child grows no cheaper than
`tau` however high the wage, so births stop rising with it, with no fixed bare living.

| name | value | source |
|---|---|---|
| `p` | the subsistence bundle a head at the town's prices, the year's mean of `subcost` | the game's own count: food 1, warmth 0.25, shelter 0.06, clothing 0.03 and implements 0.002 a month (`data/content.toml`) |
| `r` | house rent a head: the town's rent bill over its people, the year's mean | the game's; townsfolk pay it, country folk do not; pegged to the wage before 1901 and clearing the room after ([ground.md](../rules/ground.md)) |
| `w` | the town's wage, `wbar`, after the rate on pay | the game's |
| `tau` | 0.2 | the child penalty: in the United Kingdom mothers' earnings fall 44 per cent against fathers' after a first child, the mean of years 5 to 10 after it, and the estimate includes the effects of later children (H. Kleven, C. Landais, J. Posch, A. Steinhauer and J. Zweimüller, "Child penalties across countries: evidence and explanations", *AEA Papers and Proceedings* 109, 2019, pp. 122-126; read in its working paper, NBER w25524, February 2019, Figure 2 and section 3). Over about two children (completed families of 1.89 to 1.95 for women born 1958 to 1979, ONS) that is 0.22 a child, read as a fifth. Checked in the source on 4 December 2026, before any island: it gives 44 per cent |
| `e` | 0.5 | the elasticity of births to the real wage collected in Crafts and Mills 2020, Table 1: 0.03 to 0.54 over 1646 to 1850 (*corrected:* their Table 1 collects earlier estimates from -0.07 to 0.51, over 1539 to 1870); Boyer 1989's cross-section of parishes, 0.44 (G. R. Boyer, "Malthus was right after all", *Journal of Political Economy* 97, 1989). Near a bare living the rule answers the wage at `e` times bread's share of a child's cost, about two thirds, so 0.5 gives 0.33 there. The half is a judgement inside the range |
| `C_ref` | 0.30 | a child's cost in the rich countries of 1975 to 2020, where `TFR_LOW` was read, from the rule's own three parts. Bread about 0.02 (a basket a head about $400 of 1990 a year, against a British wage of about $20,000 of 1990: a judgement to two figures). Home about 0.07: housing took 0.12 to 0.18 of British families' income (A. Corlett and L. Judge, *Home affront*, Resolution Foundation, 2017), times income a head over a wage, about a half. Time 0.2. The sum is 0.29 to 0.31 |
| `C_still` | computed: `1 / x_still + tau`, with `x_still` = `y_still` over the old country's hands a head (`who_works::old_country`) | a child's cost at the bare living, where `R0` is read: no towns, so no rent. About 0.583 on the 1740s' hazards; computed again from the still people's |
| `TFR_LOW`, `RAMP`, `LINE`, `frontier.births` | as today | [births.md](../rules/births.md) |

**What its designer saw before choosing.** The designer of `needs` computed an open loop on
the game's islands for `e` at 0.5 and at 1 before choosing 0.5, and says so: at 1 the rule
gives 6.4 children a woman in 1800 and 7.5 in 1870, past England's peak of 6.0. The reason
given for a half is the table of elasticities, but the open loop alone would have been
reason enough, and the reader should know it was seen.

**Not built.** The payment per child (`a` in the design, `C = (p + r - a) / w + tau`) is
nought until an act of the treasury pays it, and no act is in this piece. A rate of women's
work is not built either: its tie to births changed sign between the two halves of the
period, and the rows have no sex. `needs` carries women's work as a price, the mother's time.

**What it would delete if taken:** `RISE`, `people.ease`, the 1740s' reading and the floor
in form. **Adds:** three numbers (`tau`, `e`, `C_ref`) and two yearly means by town (the
bundle's cost and house rent a head). The gauge would go from 724 to 725.

## Where the two rules part

The evidence is split. Before 1870 the record leans to `needs`: Boyer's parishes of 1826 to
1830 show births at 0.44 to income, -0.28 to crowding, and 17 to 25 per cent higher where a
child was paid for; on England's own wage, `needs` gives the level of 1830 to 1875 within
0.35 of England's 4.85. On England's day wage relative income gives the wrong sign after
1816. After 1945 the record leans to relative income with rent inside it (Easterlin; a
dearer home lowering renters' births, C. G. Aksoy, 2016, on England's counties, 1996 to 2014). On
the game's own wage, which runs twice England's by 1800 and then stalls, `relative` should
give a fall after the stall and `needs` none. The played islands are to show which rule
stands on its own cause and which only rides the game's front-loaded wage.

Neither design predicts England's first century on the still people's base, and this page
does not ask it to. About half of the start's gap is deaths (life 32 in 1750 against
England's 37 to 40), and the rise to 1816 was mostly a shift of marriage at the same wage
(Crafts and Mills 2020).

## What each design predicted, before any island

Set by the designers in the study, before this build, for islands 1 to 8, the settled start,
on the still people's reading. Read against the played islands below.

**`relative`**, its predictions: people over 1750 of 1.12 to 1.32 in 1800, 1.7 to 2.3 in
1850 and 3.3 to 4.8 in 1900; children a woman peaking at 4.5 to 5.0 between 1790 and 1820,
then falling 8 to 18 per cent to a low between 1825 and 1850; no year after 1945 above 2.1;
the mean from 1970 to 2024 between 1.6 and 1.9; the people's peak between 1955 and 1990. Its
tests: births and the women's `y / raised` move the same way from decade to decade, 1760 to
1900, on at least six of eight islands (*corrected:* this cannot fail if the code is right,
since the formula makes births follow `y / raised`; it tests the plumbing, not the idea); no island above 6 times 1750 in 1900, and income a
head in 2000 above half of today's on every island; after 1960 children a woman differ by at
least 0.1 between their highest and lowest decade on every island; where `y` falls five
years or more after 1950, children a woman fall over the same years.

**`needs`**, its predictions and tests: played on the still people's base, children a woman
within 0.3 of its open loop (5.14 in 1800, 5.37 in 1850, 5.48 in 1870) on most islands, and
within 1.6 to 1.8 every year after 1965; the 1800 and 1850 bands missed (about 1.24 and 2.3;
1900 about 6.0); no fall after 1816; births across towns after 1970 answering a dearer home
within -0.05 to -0.25 a unit of log.

**The lagged wage**, its tests, read against `relative`'s islands: children a woman falling
at least 4 per cent over the twenty years after the island's wage stops growing, and not
before; the island not past 4 times 1750 by 1900, and its real wage in 2000 above its wage of
1900; children a woman not sitting within 0.02 of 1.70 from 1960 to 2050. (*Corrected:* the
study's build printed the first as met on 8 of 8 islands; scored with both its clauses it
held on 6 of 8, and on 4 of 8 with the stall where its design put it, about 1805.)

## What the islands showed

Added after the study, 4 December 2026. 48 runs a reading, both starts, to 2050, none
failed. The study set each rule against `today` on its own reading; set against the game
(`today` on the 1740s' reading), the mean of the settled islands 1 to 8:

| | the game | `relative`, still | `needs`, still | `today`, still |
|---|---|---|---|---|
| people over 1750, 1850 / 1900 / 2000 | 2.12 / 4.29 / 8.46 | 1.89 / 3.58 / 6.59 | 2.31 / 5.70 / 16.52 | 2.92 / 7.83 / 22.21 |
| the peak, over 1750 | 8.71 | 6.83 | 16.70 | 22.85 |
| children a woman, decade means from 1960 | 1.70 to 1.71 | 1.67 to 1.81 | 1.60 to 1.67 | 1.70 to 1.71 |
| life at birth, 1750 / 2000 | 35.0 / 77.7 | 32.4 / 73.9 | 32.4 / 79.2 | 32.4 / 74.7 |
| income a head in 2000, baskets | 17.1 | 18.8 | 12.7 | 9.2 |
| written check, rows met of 29 | 17 | 15 | 15 | 15 |

- **The runaway on the still base is gone under `relative`, by its form,** and not under
  `needs`. `relative`'s own three tests (no island past 6 times 1750 in 1900; income a head
  in 2000 above half of the game's on every island; at least 0.1 between the highest and
  lowest decade after 1960 on every island) held.
- **The fall `relative` gives after 1800** (4.65 children a woman in 1800 to 4.32 in the
  1830s) is the end of the island's own farm surge, three quarters of it before 1816, while
  England's births were rising. On England's own wages the same rule gets the fall after
  1816 wrong, misses it, or gives a fifth of it. It gives no baby boom or bust, and about a
  twelfth of England's fall after 2010: 0.03 children a woman from 2010 to 2020 (1.71 to
  1.68, the means of the five years round each) against England's 0.36 (1.94 to 1.58).
- **Against the game it is worse on most rulers**: fewer people from 1850, two rows fewer
  on the written check, life at birth 73.9 in 2000, and industry about 12 years later, most
  of it one path through the tree, whose ideas are found on the island's total output.
- `relative` on the 1740s' reading was worse than on the still reading on nearly every row,
  so the rule and the reading were taken together. The game took them the same evening
  ([births.md](../rules/births.md), with its sixteen islands against `main`).

## Sources

Published sources only; each named where it is used above or on
[births.md](../rules/births.md).

- Aksoy, C. G. (2016), "Short-term effects of house prices on birth rates", EBRD Working
  Paper 192.
- Boyer, G. R. (1989), "Malthus was right after all: poor relief and birth rates in
  southeastern England", *Journal of Political Economy* 97(1), 93-114.
- Clark, G. (2002), "Shelter from the storm: housing and the industrial revolution,
  1550-1909", *Journal of Economic History* 62(2), 489-511.
- Clark, G. and M. E. Page (2019), "Welfare reform, 1834: did the New Poor Law in England
  produce significant economic gains?", *Cliometrica* 13(2), 221-244.
- Corlett, A. and L. Judge (2017), *Home affront: housing across the generations*,
  Resolution Foundation.
- Crafts, N. F. R. and T. C. Mills (2020), "The race between population and technology: real
  wages in the first industrial revolution", Warwick Economics Research Paper 1298 (CAGE
  Working Paper 502): Table 1 (earlier estimates of the preventive check collected, -0.07 to
  0.51, 1539 to 1870) and Table 3 (0.54 for 1761 to 1850).
- Easterlin, R. A. (1987), *Birth and Fortune*, 2nd edition, University of Chicago Press;
  read as quoted in Macunovich (2011).
- Goldstone, J. A. (1986), "The demographic revolution in England: a re-examination",
  *Population Studies* 40(1), 5-33.
- Kelly, M. and C. Ó Gráda (2012), "The preventive check in medieval and preindustrial
  England", *Journal of Economic History* 72(4), 1015-1035.
- Kleven, H., C. Landais, J. Posch, A. Steinhauer and J. Zweimüller (2019), "Child penalties
  across countries: evidence and explanations", *AEA Papers and Proceedings* 109,
  pp. 122-126; NBER Working Paper 25524.
- Lee, R. and M. Anderson (2002), "Malthus in state space: macro economic-demographic
  relations in English history, 1540 to 1870", *Journal of Population Economics* 15,
  195-220.
- Macunovich, D. J. (2011), "Re-visiting the Easterlin hypothesis: U.S. fertility
  1968-2010", IZA Discussion Paper 5885.
- Møller, N. F. and P. Sharp (2014), "Malthus in cointegration space", *Journal of Economic
  Growth* 19; read in its working paper, University of Copenhagen Discussion Paper 08-16
  (2008).
- Nicolini, E. A. (2007), "Was Malthus right? A VAR analysis of economic and demographic
  interactions in pre-industrial England", *European Review of Economic History* 11(1),
  99-121.
- Office for National Statistics (2013), *Births in England and Wales: 2012*; (2021),
  *Births in England and Wales: 2020*; (2023), *Childbearing for women born in different
  years, England and Wales: 2021 and 2022*; (2024a), *How is the fertility rate changing in
  England and Wales?*, 28 October 2024.
- Olney, M. L. (1983), "Fertility and the standard of living in early modern England: in
  consideration of Wrigley and Schofield", *Journal of Economic History* 43(1), 71-77.
- Stripe, N. (2019), "Whatever happened to 2 point 4 children?", Office for National
  Statistics blog, 2 August 2019.
- Wrigley, E. A. (1985), "Population growth: England, 1680-1820", *ReFRESH* 1, Economic
  History Society.
- Wrigley, E. A. and R. S. Schofield (1981), *The Population History of England,
  1541-1871*.
- Wrigley, E. A. and R. Smith (2020), "Malthus and the poor law", *Historical Journal*
  63(1), 33-62.
