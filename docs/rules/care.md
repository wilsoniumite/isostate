# Care

Nursing, doctoring and minding the old and the sick: work done by being there, whose output a head hardly rises, so its price rises with the wage, and which richer and older towns buy more of. Teaching is not in it; the treasury's schools hire the teachers ([state.md](state.md)).

## How it works

The content holds most of it (`data/content.toml`, stage 6; the Matter world sets its price):

1. A ninth need, `care`, served by one good, `care`, made by one method, `care_homes` (hospitals and homes of care). The need has a share of nought in every set the content gives, so nothing moves before it is wanted.
2. The good is not carried between towns and not kept (`traded = false`, `stock_months = 0`): what December makes waits for January's buyers and is lost at the month's end if unbought. It begins with its method (`begins`).
3. Every hour of the method is presence (`data/tasks.toml`, `data/matter/tasks.toml`), a class no machine of the tasks' rule takes. It has no learning by doing.
4. Its hands a unit are the recipe's at any size of works and in any town (`econ::unit_factors`): every other method takes more below its usual size and fewer in a large town.

`care.rs` holds what the content cannot say:

5. The idea is sought only while `care.enabled` is on, with draws of its own (`care::is_idea`, `care::sought`, `rng::idea_stream` in `tech::discovery`), so every other idea is found when it was.
6. The want (`care::town_rich`, called from `econ::step_month`): a town's households give care a share `w` of the Engel rule's richer set, `w = know * (base + per_old * old_need)` held to `cap`, where `know` is what the town knows of care and `old_need` is (people over 64 + `over80` * people of 80 and over) / all people (`care::old_need`). The other needs give room in proportion (`care::with_care`), so the set still adds up. A town below the Engel rule's reference income buys none; a town that has not heard of care buys none.
7. Households alone pay. Landlords and families keep their own shares, which have none on care.
8. A watcher (`care::record_month`, `care::end_year`) keeps care's hands, its share of households' spending, its price over the wage and its price over goods' from its tenth year bought (`BASE_AFTER`). It moves nothing.

## Its numbers

| name | value | what it does | source |
|---|---|---|---|
| `care.enabled` | on | care is sought, wanted, made and bought | |
| `care.base` | 0 | share of the richer set on care where nobody is old | picked by hand |
| `care.per_old` | 0.65 | what each share of old adds to it | picked by hand, against the line of health and social work over all in work in Britain and Scandinavia, two or three in 100 in 1911 to fifteen to twenty-two in 2050 (from memory, to the first figure) |
| `care.over80` | 3 | one of 80 and over counts as four of 65 to 79 | picked by hand, about what the age-cost curves of health and long-term care say |
| `care.cap` | 0.5 | the most of the richer set care may take | picked by hand |
| `BASE_AFTER` | 10 years | base year of the watched price against goods | picked by hand; watched only |
| `care_homes` | labour 0.8 a unit; chemicals 0.04; heat 0.3; plant 5 building, 0.1 steel, 0.04 machinery; `K0` 400 | at base prices seven eighths of its cost is hands | picked by hand (`data/content.toml`) |
| the good `care` | weight 0.5, `opens_dear` | | picked by hand; price from the Matter world's cards |

History's year for the method is 1911, when insurance against sickness paid the panel doctor and the district nurse.

## What must stay true

- A town with no want keeps the richer set as it is, to the bit (`with_care` at nought; `tests/care.rs`, `the_want_makes_room_in_proportion`). Before care is found every series is what it would be without the rule.
- The want and the other needs add up to what the richer set did and none falls below nothing, so the Engel budget is still spent exactly.
- The idea's own stream: drawing care from the tree's stream would move every later invention.
- Flat hands a unit is one line in `econ::unit_factors`. Without it care's hands a unit fell by two fifths as its works grew, and its price fell against goods', which is the wrong way round.
- A need of its own, not a good under comfort: within a need goods are split by a logit on price, and a care growing dear with the wage would lose its share to the offices' services.
- A works of care, founded after a task machine is found, still means to hold its town's target in every class of task (`tasks::opened`); it holds none and orders none, but the number is there.
- Care's series exist wherever the content has care, the rule on or off, so two runs compare series for series.

## What is wrong with it

- The want is a fixed share of a budget set by the town's age. Real income decides little: above the reference income the richer set governs the whole budget.
- It leans on the ages, a reckoning beneath the played people ([people.md](people.md)), and care does not lower the old's deaths.
- The owners buy none, so as more income goes to rent and profit care's share of all spending falls behind households'.
- Nobody but households pays. Care out of the rate (the treasury buying each town's care for its old, as it hires teachers) is not built; its place is the book of acts in `purse.rs`.
- In its first decade much of what is made is lost at the month's end, made before households know it well.
- History's line is from memory.

"Incomes from work and property, one rule for every need" on the road ([ROADMAP.md](../ROADMAP.md)) replaces the fixed want; a state that pays for care waits for politics, after 1.0.
