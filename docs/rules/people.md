# People

Each town's people are kept by single years of age and die by how well they eat, what they know of medicine and how crowded they live.

Births are on [births.md](births.md); new towns and the people who go with a district that changes market are on [towns-founded.md](towns-founded.md).

## How it works

**The rows.** A town's people are one `Cohorts` (`ages/cohorts.rs`): 81 groups, ages 0 to 79 and 80 and over, each with its people and what they carry (`Carried`: mean years of school, and `raised`, the living they grew up in). Its fields are private, so every flow is a method on it. Readers see five-year groups through `AgesState::row`. `ages::write_pop` writes `st.pop` from the rows after every flow, and nothing else writes a town's people.

**At the start** (`ages::make`, called by `sim::init_before_firms` before the warm-up) every town's row is the stationary people of the hazards at `y_still` with no medicine and no crowding (`bare_shape`), so births equal deaths by construction. Those of fifteen and over carry the school a bare living buys and `y_still` as `raised`; at landfall, what a living abroad buys. The warm-up moves nobody. `ages::start` then sets each town's `ybar` to its warm-up income.

**Once a year**, town by town (`ages::year`, from `people::growth`), with `y` the town's baskets a head for the year:

1. `take_up` holds any row that is not its town's people to it, or gives an empty row the bare shape.
2. `ybar` moves a tenth of the way to `y`.
3. Those who took ship leave (`sail`), drawn `movers` times as heavily from 15 to 34. The settlers come at `immigration::AGES` ([immigration.md](immigration.md)).
4. Births are read from the women of 15 to 44 ([births.md](births.md)).
5. Deaths. Each broad group (children, 15 to 64, 65 and over) has the hazard `hazard_g × exp(−(food_g + Σ strength_g × know) × fed) + toll_g × crowd` (`ages::hazards`). `fed` is `ln(y / y_still) / ln(food_full)`, held to 0 to 1. `know` is what the town knows of each idea of medicine (`ages::medicine`). Each five-year group takes `PROFILE` times its broad group's hazard, at most 0.9, and each year of age dies at its group's.
6. Dearth. `people.dearth × depth × people` more die, twice as heavily under five and over 64. `depth` is the worst month's, from the five kitchens (`preview_meals`, `dearth_depth`): 0 where everyone ate their fill, 1 where they ate six tenths of it.
7. Everyone left is a year older (`aged`). Those turning fifteen take their schooling and carry `ybar` as `raised`. The births go in at nought.

**Crowding** (`peopling::crowding_term`) is `town_deaths × townsfolk share × townsfolk / (townsfolk + town_size)`. Drains and clean water (`peopling::drains`) take it away between 4 and 10 baskets a head.

**Medicine** is three ideas of the tree in `data/content.toml`, stage 6, each with a `medicine` line of three strengths. In the game the Matter world lays each on the ideas it waited on in history, its parents, and on no total of goods (`crates/isostate-matter/data/choices.toml`, `[[idea]]`, which the export writes into the world as `[[tech]]` entries, as it does every idea of the tree the game plays): it is found not before history's year (1865, 1935 and 1962), once every parent is known on the island, at the one chance, and it spreads as any idea does ([tree.md](tree.md), [designs/schedule.md](../designs/schedule.md)). A town gains medicine only as far as it is fed.

| idea | waits on, in the game | why (`choices.toml` gives the sources) | strengths: children, working ages, old |
|---|---|---|---|
| `germ_theory` | the gasworks, the sheet glass works (soda glass) | Koch's slides, dishes and coal-tar stains; Lister's carbolic, from coal tar | 0.74, 0.43, 0.15 |
| `antibiotics` | the germ theory, the central station | the sulfonamides, a dye works' find; penicillin from tanks stirred and aired by motors | 1.04, 0.34, 0.08 |
| `modern_medicine` | antibiotics, the vacuum tube works | the coronary care unit's monitors, the electrocardiograph, the X-ray set | 2.05, 1.01, 0.67 |

The tests' thirty goods keep the tree's own thresholds, each a total of one good: glass 1,000,000 units, chemicals 59,000,000, electricals 15,000,000.

**Emigration** (`peopling::growth`). In a dearth `emigration × depth` of a town take ship from the nearest coastal town it can reach. Their cash goes to that port's merchants as the passage.

**Migration** (`people::migration`). Each town sends `migration_rate × people × min(1, Σ weights)` a year, with weight `max(0, y_j / y_i − 1) × exp(−cost / migration_dist)` towards each town, the cost along freight's paths. After 1900 the pull is the wage and new jobs (`city::pull`, [ground.md](ground.md)). `peopling::limit_arrivals` scales the flows into a town down to `arrivals_max` of its people. `ages::migrate` draws the movers like emigrants and they carry their columns. Their cash a head goes with them. The record keeps each year's pairs of towns with the most movers (`record::MOVE_MOST` of them, of at least `record::MOVE_FLOOR`), all who moved, and the settlers by sea to each port (`record::year_moves`), for the map's Migration measure. `y` itself is shown as Real income: on a town's page and its wage card beside the region's (its towns' weighted by their people), as the map measure `income`, and in the Migration key at the two ends of the five largest arcs. After 1900 the key gives the wage instead; the works' new hands, the other part of that pull, are recorded nowhere by town.

Students of 18 go to the university's seat (`ages::students`, [state.md](state.md)).

**The year's figures** (`ages::close_year`), the series `ages_*`, only watch: `accounts::own_series` keeps them out of a run's fingerprint. The viewer's pyramid is `isostate-viewer/src/ages_chart.rs`.

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `ages.hazard` | 0.0349, 0.0222, 0.1095 | each broad group's hazard at a bare living | A. J. Coale and P. Demeny, *Regional Model Life Tables and Stable Populations* (1966), West, both sexes, life 32: England about 1681, a people that stood still (E. A. Wrigley, "Population growth: England, 1680-1820", *ReFRESH* 1, 1985) |
| `ages.food` | 0.77, 0.57, 0.32 | how far full food lowers each | log of that table over West at life 49, Farr's healthy districts of 1849 to 1853 |
| `PROFILE`, cap | 17 values, 0.9 | each group's hazard over its broad group's; the most it can be | picked by hand |
| `ages.food_full`, `people.y_still` | 6, 1.3 | food is full at 6 × the bare living, `y_still` | picked by hand (no life table carries an income); `y_still` tuned under an older rule |
| medicine's strengths | table above | each the log of a broad group's hazard in one table over the next | Farr's 49, then England and Wales 1930-32, 1950-52 and 2017-19: ONS, "Past and projected numbers surviving at exact age from the 2022-based England and Wales life tables" (2026), both sexes the mean |
| medicine's parents | table above | the ideas each waits on in the game | picked by hand from history, each with its source (`choices.toml`, `[[idea]]`) |
| medicine's thresholds, the tests' thirty goods only | above | units made since 1750 | read once so that the median 30-goods island found each near 1880, 1940, 1970 |
| `town_deaths`, `town_size`, `ages.toll` | 0.012, 10,000; 1.6, 0.7, 1.0 | crowding's deaths a head, the townsfolk at half of them, each group's part | picked by hand |
| `clean_from`, `clean_span` | 4, 6 | drains from 4 baskets, done 6 later | picked by hand |
| `dearth_from`, `dearth_full`, `dearth`, `ages.dearth`, `emigration` | 1.0, 0.6, 0.03, 2, 0.02 | dearth's start and end; its deaths, twice on the frail; who sail | picked by hand |
| `ages.movers`, `migration_rate`, `migration_dist`, `arrivals_max` | 3, 0.05, 60, 0.1 | weight on 15 to 34; movers a year; the cost scale; most arrivals | picked by hand |

## What must stay true

- A town's people are its rows' sum, to the bit, at every year's end (`tests/played.rs`). Write `st.pop` only through `write_pop`. Set `pop` any other way and `take_up` scales every age to it, losing who moved.
- The hazards read the town's food and knowledge, never the year (`tests/medicine.rs`). `R0` and the first rows are read with nothing known, or births would fall as medicine spreads.
- Life at birth is not written for a year in which any five-year group held nobody. No deaths among nobody is not a hazard of nought; read as nought, the open group of 80 and over lives for ever.
- Medicine's strengths must step a fed, uncrowded town's life near each table: 48.4, 59.3, 66.8 and 80.2 against 49.0, 60.3, 68.5 and 81.3. The short fall comes from `PROFILE`'s one shape within each broad group.
- Drains act on crowding's toll and nothing else. Farr's healthy districts were never crowded, so drains take nothing from the first idea.
- Emigrants' cash moves to a port's merchants. It may not leave the island: the money check fails.

## What is wrong with it

- The start dies like England of 1681, life about 32, where England in 1750 lived 37 to 40. A cause of deaths that is not food (the retreat of epidemics, inoculation) is missing.
- A year of age dies at its five-year group's hazard: a step every five years where a table is smooth.
- Medicine is three steps, each known whole within a generation, where life rose steadily: a settled island that finds the germ theory about 1880 lives 59 years in 1900, where England and Wales lived about 48 in 1900-02 and reached 60 only in 1930-32.
- The central station waits on the dynamo, the lamp and the high-pressure engine and on its year, 1879: 1890 to 1897 on planets 1 to 3, both starts (the schedule, 19 December 2026). Antibiotics follow from 1937 to 1943 (history 1935) and modern medicine from 1962 to 1968 (history 1962); the germ theory comes from 1878 to 1892 (history 1865). Medicine no longer answers to the region: a region poorer or richer than Europe finds it at Europe's time, and only its food decides what it gains.
- A town loses medicine it knows when its food falls.
- `y_still`, `food_full`, crowding, dearth and migration are picked by hand, and `y` is income a head of the whole town. **Incomes from work and property, one rule for every need** replaces them.
