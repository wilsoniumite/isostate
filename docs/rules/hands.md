# Hands

How many of a town's people work, and that a town cannot hire more. `who_works.rs` counts, `hands.rs` rations; one rule, since the count is the ceiling the ration holds every employer under.

**A hand is a man's year of work.** Men, women and children work at history's rates by age and sex, and each counts as much of a hand as their pay is of a man's: a woman working the year through at half a man's pay is half a hand, and a wife working one day a week a twelfth of one. So the hands of a town are its work in men's years, the town's one wage is a man's, and its wage bill is what its men, women and children earned. Built on 18 December 2026 ([designs/hours.md](../designs/hours.md), most of piece 4); until then 0.70 of everyone aged fifteen to 64 worked a full year at a man's wage.

## How it works

### Who works, by age

1. Each town's people are kept by single years of age ([people.md](people.md)). Its share in work is counted on them by `who_works::count`, by the same rule from the warm-up's first month to 2050: where the rows are made (`who_works::start`, from `sim::init_before_firms`), again as the first year opens, and at every year's end for the year to come (`who_works::close_year`, after `purse::close_year`).
2. Each five-year group is half men and half women (`WhoWorksParams::rate`). Under ten nobody works. Of ten to fourteen not at school, `boys` of the boys and `girls` of the girls work, each at `child_pay`. Of fifteen to 64 not at school or the university, the men work `men` of a year, and the women the share of a year their stage of life gives: `women[0]` from fifteen to 24, before marriage; `women[1]` from 25 to 44, while the children are young; `women[2]` from 45 to 64. A woman's year counts `women_pay` of a hand. Of 65 and over, those no pension reaches work `old_men` and `old_women` of a year; of those it reaches, `pensioned` of the men and of the women work on.
3. A child is at school from five (`purse::SCHOOL_FROM`) for the more of two: what its town's income buys (`ages::births::school_line` at the town's `ybar`) and what the treasury pays this year (`purse.school_level * purse.cut`, [state.md](state.md)). Eleven years take the fifteen-year-olds out too.
4. The university's students (`university::living`) come out of the fifteen to 24s, youngest first. A pension reaches those over its age, times `purse.cut`; set under 65 by hand it reaches the working ages too.
5. The share is read as `who_works::supply` (the month's labour supply in `econ::step_month`) and `who_works::hands` (townsfolk in `towns::update_urban`, the first city's pull, immigration). A town founded in the year takes the island's share. With no ages kept a town works as an old country (`who_works::old_country`: the stationary people at a bare living, counted the same way, about 0.4 hands a head).

### The hands a town has to spare

6. From the supply, in this order and each capped on what the ones before left: carters, sinkers, navvies, menders, the treasury's teachers (at most `purse::TEACHERS_MOST` of what is left), the university's staff (`university::HANDS_MOST`). The students are already out of the count.
7. The wage is sought between half and twice last month's, within `longrun::wage_bounds` (500 times its scale at the top). Land units move `labor_adjust_ex` of the way to what they want a month, works `labor_adjust_firm`.
8. `hands::short_towns`: a town whose demand at the top of its bracket is still above its hands to spare is short, and its wage is set at that top.
9. `hands::ration`: every employer in a short town, land unit and works alike, is cut by one share, hands to spare over hands asked. What each carries into next month (`st.ex_Lprev`, `st.f_labor`) is what it got. A town with nothing to spare hires nobody.
10. The land auction is held to the same ceiling: `land::sector_bids` lets a cell bid only for the work its town's supply could do there (`land::feasible_bid`); past it the cell bids its surplus on that work.

## Its numbers

| name | value | what it does | source |
|---|---|---|---|
| `who_works.women_pay` | 0.5 | a woman's pay over a man's: the share of a hand her year is | Humphries and Weisdorf 2016 (Oxford discussion paper 147, Figure 7): about 1800 men were paid "twice as much (or more) as women" for a year's work; read |
| `who_works.child_pay` | 0.25 | a child's pay over a man's | Horrell and Humphries 2018 (Oxford discussion paper 163, "Children's work and wages, 1270-1860"): for long centuries children "struggled to earn much above the cost of a half an Allen basket", where an unskilled man's year bought about 2.3 respectable baskets about 1750 (Humphries and Weisdorf 2016, Table A1); read, and the quarter is Claude's reading of the two, the figures themselves not opened |
| `who_works.boys`, `girls` | 0.42, 0.24 | share at work of boys and girls of 10 to 14 not at school | the census of 1851, England and Wales less London: 41.6% of boys and 24.2% of girls of 10 to 14 with an occupation (Kirby 2003, "A short statistical sketch of the child labour market in mid-nineteenth century London", *Revue Française de Civilisation Britannique* XII-3, Table 1); read |
| `who_works.men` | 1 | the share of a year a man of 15 to 64 works | Horrell, Humphries and Weisdorf 2020 (LSE working paper 310, "Life-cycle living standards of intact and disrupted English working families, 1260-1850"): the husband works full time to 65, reckoned at the annual wage; read |
| `who_works.women` | 1, 1/6, 1/3 | the share of a year a woman works at 15 to 24, 25 to 44 and 45 to 64 | the same: full time in youth, then one day a week for 50 weeks while the children are young and two once they are older, married about 25 (from their evidence of women's days, Burnette 1999 and others); read. Their life cycle is a family's; the game lays it over the ages as if every woman of 25 were married |
| `who_works.old_men`, `old_women` | 0.5, 1/6 | the share of a year the old work, no pension reaching them | the same, for 65 to 75: the husband at half time, the wife one day a week; read. Their couple stops at 75; here the old work so at any age |
| `who_works.pensioned` | 0.08 | share at work of those a pension reaches | UK Labour Force Survey about 2000 (from memory) |

What the women's and children's rates leave out: work for the household itself (fetching, minding, the garden), which earned no wage, and the census's own count of women at work, 43 per cent in 1851 by the Cambridge Group's reading and too low by its own account (Erickson, Campop blog, 8 August 2024; read). Population listings of 1787 to 1801 give 58 to 83 per cent of adult women with an occupation (Erickson 2010, Campop occupations paper 24, the table; read): having an occupation, not working the year through.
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
- The rates are history's of about 1750 to 1850 and hold to 2050. Women's work does not rise and children's does not end but by school, until households choose their hours ([designs/hours.md](../designs/hours.md), piece 2). No household is counted: a widow does not go to work full time, as Horrell, Humphries and Weisdorf have her do.
- Each group of age is half men and half women; women outlive men, so the old are counted a little too much as men.
- A pension takes the old out of work whatever it pays, so the old's work falls within a generation where history took most of a century.
- The bid limit is loose: many cells may count the same hands. `boys` and `girls` are readings of 1851 used from 1750.

"Incomes from work and property, one rule for every need" on the road ([ROADMAP.md](../ROADMAP.md)) replaces the fixed shares with households that choose work; "Prices that ration" replaces the doubling bracket.
