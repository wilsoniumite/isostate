# Fewer children as towns live better (retired)

This rule went on 4 December 2026, when the game's people came to be kept by
town and age ([played.md](played.md)). Git's history keeps its code
(`src/transition.rs`) and this page as it stood.

It cut each town's yearly rate of increase as its townsfolk came to live well,
a generation behind (`transition.enabled`, with `lag_years`, `z_half`,
`z_power` and `floor`), and carried each town's memory of that living with
its migrants, its districts and its new towns. Since the people are kept by
age there is no yearly rate to cut: births are read from the women of 15 to
44 and their own schooling, which falls as each cohort is schooled longer
([births.md](births.md)), and the time it takes is the time the schooled
cohorts take to come of age.

## What it kept, and where it went

Its one part that stays is **the drains**: crowding on town ground costs
fewer lives as drains and clean water come with income. With `y` a town's
baskets a head,

    S = (y - clean_from) / clean_span, held between 0 and 1

is how far they have come, and a crowded town's toll is `1 - S` of what it
was. The two numbers are now the people's (`people.clean_from`, 4 baskets a
head; `people.clean_span`, 6) and the toll is read on every town's rows
([played.md](played.md), "What it does").
