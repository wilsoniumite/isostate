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

### The hours at home

Built on 20 December 2026 (supply, piece 3, round two). Until then the hands at home made goods in the hours nobody hired, which in a cleared market are none, while the month's line priced those goods as if their hours had no end: they were bought and never came, and the settled starts starved.

11. **Whose hours.** The hands at home work the hours the market does not buy: of each group of age, the share of a year not at work for pay, and of women and of girls of ten to fourteen less the house's work as well (`who_works::home`, counted with the rest by `count`). Children under ten make nothing. Each hour counts at its maker's pay, as the market's do, so a month at home is a woman's, a child's or an old man's month and is paid as theirs. Men of fifteen to 64 sell their whole year and make nothing at home: the core has no farm calendar to leave them slack months (the land's season is goods.md, piece 4), and the hand spinners of the eighteenth century were women and children whose husbands and fathers worked in other trades (Humphries and Schneider 2018).
12. **The house's work.** `house` is the share of a year a woman gives to her own household's work, taken out of her hours at home: London women's 1,086 hours a year of unpaid work in 1748 to 1761 (Sheng 2023, Table 13, all cases) over the game's working year of 2,496 hours (26 days of eight a month, matter's `HOURS_A_MONTH`), 0.435. It is a reading of one city in one decade, held to 2050.
13. **Their price.** The month's line ([prices.md](prices.md)) costs a good made at home at its hours at a month at home's price, and its goods and heat at the town's prices. The price is never under what the hours are paid at the town's wage (`home_floor`: the wage times the hands at home over their months), and it moves once a month toward where the hours asked fit the hours there are: by `sweep::HOME_STEP`, 0.15, of the log of the hours asked over the hours there are, never over `HOME_REACH`, a thousand times the floor ([prices.md](prices.md), "A month at home's price moves once"). Until 21 December 2026 it was sought within the month by passes whose steps halved at each turn; the month is played once since, and a month that asks more hours than there are is cut (item 14). The goods the hands' making takes are asked of their makers when those goods' own lines are found, later in the same sweep.
14. **The month.** `line::take_hands`: the hands at home make what the line asked of them, cut alike to the hours there are where it asked more than they have; their inputs are bought as `Buyer::Hands`, and they are paid what they make (the books' `pay_hand`).

On planet 1's half start in 1750 the hours at home are about 22,600 working months a month among 168,000 people, a seventh of the people the year through. Humphries and Schneider put more than half a million full-time spinners behind Britain's fibre in 1750, and spinning was one trade of several at home.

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
| `who_works.house` | 0.435 | the share of a year a woman, or a girl of ten to fourteen, gives to her household's own work, out of her hours at home | Sheng 2023 ("Did women have an industrious revolution? Women's time and work in London, 1750-1830", *Continuity and Change* 38, Table 13): 1,086 hours a year of unpaid work in 1748 to 1761, all cases, against 3,070 of paid; read. Over the game's working year of 2,496 hours |
| `line::HOME_HELD`, `HOME_REACH` | a thousandth, 1,000 | the hours at home are held when asked within a thousandth of those there are, and the search raises their price at most a thousandfold over the floor | the search's bounds, not rules |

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
- What the hands at home are given to make is matter's (`data/matter/by_hand.toml`), and eleven of its rows are quicker than any shop's card of the same good: sawn timber 140 times, tools 24, glass 27, lime 8. The row for sawn timber grows, fells and pit-saws in three quarters of an hour a load, on ground the core does not read, so wood costs a home its hours alone; the row for tools is an oak implement where the smithy's card is of wrought iron. Four fifths of the made goods sold in 1800 are made at home for it, and no saw pit or smithy runs (`speed rents` and `speed way` in the core's examples; the backlog, "The turn"). A mend that holds the hand to its good's card was built and is not landed (branch `supply-turn-hands`): with it the hands at home are asked for three times the hours they have, because the works that should take the making over cannot get the land's goods, and a month at home's price, which has no ceiling short of `HOME_REACH`, climbs to 36 times the wage.
- Hours at home do not answer to their price. Women's, children's and the old's hours are a count, not a choice, and no man saws at home however far a month at home's price stands over his wage.

"Incomes from work and property, one rule for every need" on the road ([ROADMAP.md](../ROADMAP.md)) replaces the fixed shares with households that choose work; "Prices that ration" replaces the doubling bracket.
