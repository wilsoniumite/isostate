# Births by cohort

Births are read from each town's women of 15 to 44: how well they live now against the living they grew up in, how long they were at school, how their town dies, and whether there is free land.

## How it works

Once a year in each town (`ages::year`, after those who took ship have left and the settlers have come; [people.md](people.md)), `ages/births.rs`:

```
births = sum over ages 15 to 44 of  half the age's people × tfr_a / 30
tfr_a  = max(0, [(1 − k_a) × R0 × lift + k_a × low] × (1 + RISE × (1 − raised_a / y)))
low    = TFR_LOW × r0(the town's hazards) / r0(a rich country's hazards)
k_a    = ramp(school_a, 3, 9)
lift   = 1 + frontier.births × the town's lifted share of free land
```

A woman who lives as she grew up has `R0` children in the old way and `low` in the schooled way. Living better raises both, by at most `RISE`; living worse lowers both.

- `R0` (`births::r0`) is computed: the children a woman that replace a people at the bare living's hazards with nothing known of medicine, `60 / Σ l_a` over 15 to 44, `l_a` the survivors of one birth. The old way does not answer to deaths: medicine and plenty raise its people, as they raised Europe's before births fell.
- `low` (`births::low`) is the schooled way's children a woman at the town's hazards this year (`ages::town_hazards`: food, the medicine it knows, crowding; not a dearth's). A schooled family plans the children it raises, not its births, so where more of them die it has more: `TFR_LOW` was read where people die as a rich country does (`ages::rich_hazards`: fed full, uncrowded, every idea of medicine known whole, life about 80), and `low` keeps as many living to bear their own as `TFR_LOW` kept there, about 0.82 of what replaces a people wherever the town is. Where the town dies as a rich country does, `low` is `TFR_LOW`; at life 49 with nothing known of medicine it is about 2.2.
- `y` is the town's baskets a head this year, after house rent and the rate on pay. A dear home lowers births through it.
- `raised_a` is the women's `Carried::raised`: the town's `ybar` in the year their cohort turned fifteen, carried for life. `ybar` moves a tenth of the way to each year's `y` (`ages::SCHOOL_YEARS_BACK`), so it holds mostly the childhood years. Movers, districts and students carry it by weighted means.
- `k_a` (`births::ramp`) is how far the women of that age have gone from the old way to the new, by their own years of school.
- `lift` acts only where the start turns the frontier on, that is at landfall ([frontier.md](frontier.md)).

**Schooling.** A cohort turning fifteen (`SCHOOLED_AT`) takes the years its families give at `ybar` on a line in the log of income (`births::school_line`): 2 years at 3 baskets, 5 at 8, about 2.1 more each time income doubles, no cap, 2 below 3 baskets. Or what the treasury paid for (`purse::cohort_years`), if more; plus the university's (`university::cohort_years`). And never fewer than the mean of those aged 30 to 59 (`births::parents`).

**Where `raised` starts.**

| who | `raised` |
|---|---|
| first rows, settled start | `y_still`, 1.3 (`ages::make`) |
| first rows, landfall | the living abroad (`immigration::abroad`) |
| settlers | the living abroad in the year they come |
| a new town | its donor's `ybar`, copied (`peopling::open_town`) |
| an empty row taken up | `y_still` |

**Watchers**, read by nothing: the series `births_y_raised`, the island's women's mean `y / raised`; and in the record (`run.bin`), by town, `town_births`, `town_rent` (house rent a head in baskets) and `town_y_raised`. The series `ages_children` is births over the women of 15 to 44, times thirty.

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `R0` | 4.15, computed | children a woman that replace a bare living | the hazards of A. J. Coale and P. Demeny's West tables at life 32, England about 1681, a people that stood still; inside England's own 4.10 to 4.31 then (E. A. Wrigley, "Population growth: England, 1680-1820", *ReFRESH* 1, 1985) |
| `RISE` | 0.40 | the slope of living better, and `1 + RISE` the ceiling | England's gross reproduction rate rose from a little over 2.0 to almost 3.0 from 1681 to the 1810s, nearly all marriage, 0.9 × 0.44 (Wrigley 1985), read at the low end |
| `TFR_LOW` | 1.7 | children a woman of a schooled people living as it grew up, where it dies as a rich country does | the middle of the rich countries' 1.5 to 1.9, 1975 to 2020 (OECD; the World Bank's high-income group; from memory) |
| `low` | `TFR_LOW` × r0 at the town's hazards over r0 at a rich country's, computed | the schooled way where the town dies sooner | that schooled families plan the children who live: across the demographic transition deaths fell first and births after (R. Lee, "The demographic transition: three centuries of fundamental change", *Journal of Economic Perspectives* 17(4), 2003; from memory); a rich country's hazards are the game's own, every idea of medicine known whole (people.md) |
| `RAMP` | 3 to 9 years | where schooling moves births from the old way to the new | children a woman against women's years of school across countries about 2010 (the UN's births, Barro and Lee's schooling; from memory) |
| `LINE` | 2 years at 3 baskets, 5 at 8 | the families' schooling | C. Morrisson and F. Murtin's years of school against Maddison's income a head, 1870 to 1913: 2 years at $1,200, 5 at $3,200 of 1990, a basket about $400 (from memory) |
| `raised` | `ybar` at fifteen | the yardstick | after R. A. Easterlin, *Birth and Fortune* (1987): the parents' income in the young's teens |
| `SCHOOL_YEARS_BACK`, `SCHOOLED_AT` | 10, 15 | `ybar`'s pace; the age a cohort is schooled | picked by hand, borrowed from schooling |
| `frontier.births` | 0.4 | free land's lift | about seven children a woman in the colonies against five in an old country (Franklin 1751; Yasuba 1962; Easterlin 1976; from memory) |

## What must stay true

- A still people at a bare living, every woman living as she grew up, has births equal to its deaths at any income (`births.rs` tests). `R0` computes to 4.15 (`tests/births.rs`).
- `R0` is read with nothing known of medicine, whatever the island knows. Read with medicine, the old way's births would fall as it spreads (`tests/medicine.rs`). The schooled way's do, a little, as far as the women are schooled: that is `low`.
- `low` is `TFR_LOW` where the town dies as a rich country does, and keeps the same share of what replaces a people at any hazards (`births.rs` tests).
- Births are the formula in every town of a landfall year (`tests/births.rs`). The formula lives in `Fertility::children` and nowhere else.
- `TFR_LOW` is no floor. Births move round it as the young live better or worse.
- A new town copies its donor's `ybar`. From nought, its young were schooled as if poor and had births at their most.
- A cohort that carries no `raised` reads as living as it grew up.
- The watchers stay out of a run's fingerprint (`accounts::own_series`).

## What is wrong with it

- `y` is income a head, children and the old counted, so a town's living falls as it ages. Easterlin measured the young man's own earnings.
- Every age from 15 to 44 answers every year; in the record the young answered, through marriage, once.
- `1 + RISE` caps schooled births at 1.4 times `low`.
- `TFR_LOW` was read off rich countries whose living grew about 2% a year, so their young lived better than they grew up; read at `y = raised` it would be lower, about 1.5. It is left at 1.7.
- The rise of births after 1945 (England and Wales from about 1.7 in the 1930s to 2.9 in 1964, Gapminder's children a woman) comes only through `RISE`, and only where the living grows.
- The schools acts bring every island to `TFR_LOW` by date.
- The ten years and the fifteen behind `raised` have no source of their own.
- The colony's first women read their upbringing at the living abroad, far under the colony's, so their births stand high.
- Births answer to the year's living against the yardstick, never to the kitchens' hunger. Where a market runs short of food in some months but the year's living holds, births do not move: planet 2's colony kept 18 births a thousand from 2000 to 2050 through 37 to 89 hungry months a decade and a dearth's deaths of 3 to 10 a thousand (devlog, 20 December 2026, "Why planet 2's colony explodes"). In history a famine cuts conceptions within months and they come back at once when it lifts: the Dutch famine of 1944-45, below a threshold of rations (Z. Stein and M. Susser, "Fertility, fecundity, famine", *Human Biology* 47, 1975; the abstract read); China's official birth rate fell from 29 a thousand in 1958 to 21 in 1960 as the harvest of 1960 came to about 70% of 1958's, some 33 million births lost or postponed (B. Ashton, K. Hill, A. Piazza and R. Zeitz, "Famine in China, 1958-61", *Population and Development Review* 10, 1984, as Wikipedia gives it). A cut read from the months of hunger, not the worst month's depth, would need the kitchens to keep a year's sum of them.

**Incomes from work and property, one rule for every need** gives the young's own pay; **No dates left in the rules** takes the schools acts' dates.
