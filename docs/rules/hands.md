# Hands

How many of a town's people work, and that a town cannot hire more. `who_works.rs` counts, `hands.rs` rations; one rule, since the count is the ceiling the ration holds every employer under.

## How it works

### Who works, by age

1. Each town's people are kept by single years of age ([people.md](people.md)). Its share in work is counted on them by `who_works::count`, by the same rule from the warm-up's first month to 2050: where the rows are made (`who_works::start`, from `sim::init_before_firms`), again as the first year opens, and at every year's end for the year to come (`who_works::close_year`, after `purse::close_year`).
2. Under ten nobody works. Of ten to fourteen, those not at school work at `child`. Of fifteen to 64, those not at school and not at the university work at `working`. Of 65 and over, those no pension reaches work at `old`, those it reaches at `pensioned`.
3. A child is at school from five (`purse::SCHOOL_FROM`) for the more of two: what its town's income buys (`ages::births::school_line` at the town's `ybar`) and what the treasury pays this year (`purse.school_level * purse.cut`, [state.md](state.md)). Eleven years take the fifteen-year-olds out too.
4. The university's students (`university::living`) come out of the fifteen to 24s, youngest first. A pension reaches those over its age, times `purse.cut`; set under 65 by hand it reaches the working ages too.
5. The share is read as `who_works::supply` (the month's labour supply in `econ::step_month`) and `who_works::hands` (townsfolk in `towns::update_urban`, the first city's pull, immigration). A town founded in the year takes the island's share. With no ages kept a town works as an old country (`who_works::old_country`: the stationary people at a bare living, counted the same way, about one in two).

### The hands a town has to spare

6. From the supply, in this order and each capped on what the ones before left: carters, sinkers, navvies, menders, the treasury's teachers (at most `purse::TEACHERS_MOST` of what is left), the university's staff (`university::HANDS_MOST`). The students are already out of the count.
7. The wage is sought between half and twice last month's, within `longrun::wage_bounds` (500 times its scale at the top). Land units move `labor_adjust_ex` of the way to what they want a month, works `labor_adjust_firm`.
8. `hands::short_towns`: a town whose demand at the top of its bracket is still above its hands to spare is short, and its wage is set at that top.
9. `hands::ration`: every employer in a short town, land unit and works alike, is cut by one share, hands to spare over hands asked. What each carries into next month (`st.ex_Lprev`, `st.f_labor`) is what it got. A town with nothing to spare hires nobody.
10. The land auction is held to the same ceiling: `land::sector_bids` lets a cell bid only for the work its town's supply could do there (`land::feasible_bid`); past it the cell bids its surplus on that work.

## Its numbers

| name | value | what it does | source |
|---|---|---|---|
| `who_works.child` | 0.25 | share at work of 10 to 14 not at school | census of England and Wales 1851 (Kirby, *Child Labour in Britain, 1750-1870*, 2003; from memory), by hand |
| `who_works.working` | 0.70 | share at work of 15 to 64 not at school or university | censuses of England and Wales 1891-1911, men and women together (from memory), by hand |
| `who_works.old` | 0.55 | share at work of 65 and over no pension reaches | Johnson, "The employment and retirement of older men in England and Wales, 1881-1981", *Economic History Review* 47, 1994 (from memory), women fewer; by hand |
| `who_works.pensioned` | 0.08 | share at work of those a pension reaches | UK Labour Force Survey about 2000 (from memory) |
| `labor_adjust_ex`, `labor_adjust_firm` | 0.15, 0.35 | a month's move toward the hands wanted | picked by hand |

The ration itself has no number.

## What must stay true

- Nobody is counted twice. Students are out of the count, so the university takes only its staff out of the supply; teachers and staff are at work (`purse::count_teachers`). The module's test adds school, university and pension back to the count with none of them and gets the whole.
- A short town's employers carry what they got, not what they asked for. That second half is the cure: next month's demand is at most the hands there are plus `labor_adjust_ex` of the gap, and a wage a few tenths higher clears. Cut the asked-for figure alone and the wage doubles every month to the bound.
- `short_towns` asks the demand at the top of the bracket with the same function the search uses; anything else lets a town look short when it is not.
- The takers' order in step 6 is part of the result.
- The first count of both starts is the old country's, to the bit (`tests/hands_by_age.rs`). The first hands of the land are 0.7 of it (`sim.rs`).
- Towns go short where a pit town is founded at its pit head: a pit wants hands as the third or fourth power of its net price over the wage.
- A rationed run conserves money and is the same run twice (`tests/hands.rs`).

## What is wrong with it

- The wage of a short town still doubles in the month; only the hands that do not exist are gone. Hands do not move between towns within the month.
- A works is cut by the town's share and then laid off further if short of materials, so the land may hold hands nobody hires that month.
- One rate for all the working ages and no rule of households, so the share in work falls as the people age, where in rich countries women's rising work held it near a half.
- A pension takes the old out of work whatever it pays, so the old's work falls within a generation where history took most of a century.
- The bid limit is loose: many cells may count the same hands. `child` is a reading of 1851 used from 1750.

"Incomes from work and property, one rule for every need" on the road ([ROADMAP.md](../ROADMAP.md)) replaces the fixed shares with households that choose work; "Prices that ration" replaces the doubling bracket.
