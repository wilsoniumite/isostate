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

## The fall after 2000

Known to be wrong, traced on 22 December 2026 and not mended. Three half starts played on the market's branch, planets 7, 1 and 8, read by `examples/people_account.rs`.

Planet 7 goes from 4.41 million people in 2000 to 3.02 million in 2050. **It is births.** Nobody leaves but in a dearth (44,000 of them), a dearth kills 66,000, and life at birth stands at 79 to 80 throughout.

| 2001 to 2050 | planet 7 | planet 1 | planet 8 |
|---|---|---|---|
| People at the start | 4,406,000 | 7,111,000 | 5,356,000 |
| Born | 1,562,000 | 7,766,000 | 3,710,000 |
| Died (of them of a dearth) | 2,904,000 (66,000) | 3,991,000 (104,000) | 3,406,000 (260,000) |
| Took ship | 44,000 | 69,000 | 173,000 |
| People at the end | 3,020,000 | 10,817,000 | 5,486,000 |
| Children a woman, by decade | 1.64 to 1.32 | 2.81 to 2.45 | 2.30 to 2.12 |
| Years of school, 15 to 64, 2041 to 2050 | 11.7 | 6.7 | 7.3 |

About 2.05 children a woman hold a people at those deaths. Planet 7 has been under what holds it since the 1940s; medicine took life from 59 to 80 between 1950 and 2000 and hid it. Taking the ages of 2000 on with other births (`forward`, arithmetic and not a history; it gives the history's own end to within 2,000 people) shares out the 1.39 million lost:

- 0.55 million are the ages the low births before 2000 left: they would go with 2.05 children a woman.
- 0.54 million are the schooled way, 1.70 in place of 2.05.
- 0.30 million are living worse than they grew up, 1.32 to 1.64 in place of 1.70.

**The cause is the price of bread.** Every year of school here is bought by the families' line. No schools act is ever met, for the towns hold 12 to 21 in a hundred of the people and the act waits for 30. The line reads `y`, a head's budget over the bare living bought the cheapest way, and nearly all of that bare living is food and cloth, the food mostly grain. In 2000 the wage is 5.7 on planet 7 and 5.3 on planet 1; a month's food is 0.14 and 0.56. So `y` is 75 against 13, the mothers' school 10.9 years against 6.5, and planet 7 is all but down the ramp (which ends at 9 years, about 30 baskets) by 1950.

- **A cheap loaf is read as riches.** The linked real wage says planet 7's hand buys 0.70 of what 1750's did in 2000, and planet 1's 0.51. On the region's means a head has about 6.1 a month after rent and the bare living costs 0.22, under 4 in a hundred of it: halve its price and a family has 2 in a hundred more to spend, but `y` doubles and its children get two more years of school. `LINE` was read off income a head over all goods.
- **A food nobody can buy sets the living of a quarter of the people.** From 1980, 18 to 29 in a hundred of planet 7's people live in towns whose cheapest food is a fish that is neither landed nor sold there. Its last price stands, for `prices::priced` gives every town a price for whatever the land gives anywhere in the region. The largest town reads 217 baskets in 2000 on fish at 0.025 a month where grain is 0.137. Without those towns the mean is 52, still past the ramp's end, so this is not why the people fall. It is wrong all the same.
- **It feeds itself** (a reading, not a run): fewer people leave more land to a hand, grain is cheaper, the children are schooled longer, and fewer are born. Planets 7 and 1 had 3.3 and 2.9 million people in 1900, and a land's hand made 55 and 45 of grain; in 2000 it is 83 and 42. Why planet 7's grain was the cheaper in 1900 is not traced.

**Against history.** Given its births, the fall is true: Japan's institute of population projects 126 million in 2020 to 87 million in 2070, 31% less, at about 1.36 children a woman and with some incomers (IPSS, 2023 revision, as nippon.com gives it). Planet 7 loses 31% with nobody coming in. What decides the births is not true. The game's bread price sorts regions into Japan's births and a poor country's, where the linked wages stand 0.70 to 0.51. Planets 1 and 8 are as wrong the other way: 6.7 and 7.3 years of school in 2050 with modern medicine known.

**A mend, on paper.** Read school and births on what a head's budget buys of all it buys: each town's own linked cost of living in place of the cheapest bare living, joined to `y` where the run begins. Cheaper grain then counts by its share of the spending. That is a cause and not a cap: what a family can give a school is what it has left, and a teacher is paid a wage, not a loaf. It cannot land alone. The linked measure stands under 1750's in 2000, so the line would buy fewer years on every planet and births would run far up; the state's schools must come too, on a condition a region of farms can meet. The rulers: planets 7, 1 and 8 within a year or two of each other's schooling where their linked wages are alike; 2.55 years in 1900, 6.5 in 1950 and 12.5 in 2010 (Lee and Lee, the United Kingdom); people falling where births are under two, on all three planets and not on the one with cheap grain. Deaths read the same `y` for food (`ages::hazards`), and there bread is the right measure.

## What is wrong with it

- `y` is income a head, children and the old counted, so a town's living falls as it ages. Easterlin measured the young man's own earnings.
- Every age from 15 to 44 answers every year; in the record the young answered, through marriage, once.
- `1 + RISE` caps schooled births at 1.4 times `low`.
- `TFR_LOW` was read off rich countries whose living grew about 2% a year, so their young lived better than they grew up; read at `y = raised` it would be lower, about 1.5. It is left at 1.7.
- The rise of births after 1945 (England and Wales from about 1.7 in the 1930s to 2.9 in 1964, Gapminder's children a woman) comes only through `RISE`, and only where the living grows.
- The schools acts bring every island to `TFR_LOW` by date, where they come. On the half starts played on 21 December 2026 they never do (above).
- The ten years and the fifteen behind `raised` have no source of their own.
- The colony's first women read their upbringing at the living abroad, far under the colony's, so their births stand high.
- Births answer to the year's living against the yardstick, never to the kitchens' hunger. Where a market runs short of food in some months but the year's living holds, births do not move: planet 2's colony kept 18 births a thousand from 2000 to 2050 through 37 to 89 hungry months a decade and a dearth's deaths of 3 to 10 a thousand (devlog, 20 December 2026, "Why planet 2's colony explodes"). In history a famine cuts conceptions within months and they come back at once when it lifts: the Dutch famine of 1944-45, below a threshold of rations (Z. Stein and M. Susser, "Fertility, fecundity, famine", *Human Biology* 47, 1975; the abstract read); China's official birth rate fell from 29 a thousand in 1958 to 21 in 1960 as the harvest of 1960 came to about 70% of 1958's, some 33 million births lost or postponed (B. Ashton, K. Hill, A. Piazza and R. Zeitz, "Famine in China, 1958-61", *Population and Development Review* 10, 1984, as Wikipedia gives it). A cut read from the months of hunger, not the worst month's depth, would need the kitchens to keep a year's sum of them.

**Incomes from work and property, one rule for every need** gives the young's own pay; **No dates left in the rules** takes the schools acts' dates.
