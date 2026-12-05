# Who works, by age: school, the university and the pension take hands out of work

`crates/isostate-core/src/who_works.rs`. Wherever the game's people are kept by age (`people.enabled`, on in the
game's rules; [played.md](played.md)), each town's hands are its people in work, counted on its rows by age,
by one rule from the first month of the warm-up in 1750 to 2050. Tests: `tests/hands_by_age.rs`,
`tests/who_works.rs`, and the module's own.

Added on 25 November 2026 as a count that acted from 1901; counted from 1750 since piece S2 (4 December 2026),
and the game's whole the same day (S6).

## Why

A town's children go to school, the young go to the university, and the old are paid pensions (`state.md`).
Each of them takes a person out of work, and the hands an island has, its wages and its rate on pay, should
know it. So should the first century, whose growing people had more children than a people that stood still.

## What it does

At each year's end, once the ages have closed and the purse has set next year's laws, every town's people are
counted by age for the year to come (`who_works::close_year`):

| ages | in work, of that age | taken out by |
|---|---|---|
| under 10 | none | |
| 10 to 14 | a quarter (`child`) of those not at school | school |
| 15 to 64 | `working` (0.70) of those not at school and not at the university | school past 15; the university |
| 65 and over | 0.55 (`old`) of those no pension reaches, and 0.08 (`pensioned`) of those it does | the pension |

- **A child is at school** from five for the years its town gives it this year: what its families' income buys,
  on the same line in the log of income the cohorts carry ([births.md](births.md), `births::school_line` at the
  town's income of the last ten years), or what the treasury pays for this year (`purse`, its programme's reach
  as the book or a chip sets it), whichever is more. So with five years a child is at school from five to nine
  and may work from ten; with nine, from five to thirteen; with eleven, to fifteen, which takes the
  fifteen-year-olds out of the working ages too.
- **The university's students** (`state.md`, "The university") are counted out of the town they live in while
  they are taught, out of those aged 15 to 24, the youngest first.
- **A pension reaches** everyone over the pension's age while one is paid, as far as the programmes are paid in
  full (`purse.cut`, 1 unless the rate on pay passed its cap). Those it reaches leave work, all but 0.08 of them;
  those of 65 and over it does not reach work at 0.55. A pension's age set under 65 by hand reaches the working
  ages too. The pension's size does not enter: the book's pension is a fifth and then a quarter of the wage and
  never grows, and a rule on its size would only add a number nobody has measured.
- **One kind of household, and no separate rate for women.** The working ages work at one rate, the same for
  25 to 64 as for 15 to 24.

**At the start** each town is counted three times, each time for the months to come: where its rows are made,
before the warm-up (the first hands of the land and the works are read from it); again as the first year opens,
on the warm-up's incomes; and then at every year's end. The income a town's schooling is read at (`ybar`) is set
where the rows are made, at a bare living, so that the schooling the count reads exists from the start. A town
founded in the year takes the island's share until its first count.

**The old country's hands a head** (`who_works::old_country`): the stationary people at a bare living, the shape
the first people of both starts are made at, counted by the table above with the years of school a bare living
buys and no university or pension. It is computed from the hazards each time it is read: about one in two, 0.490
on the still people's hazards (England about 1681, the game's since 4 December 2026; 0.498 on the 1740s' before
them).
The settlers' pull reads it, so that a living at a port is set against the living abroad like for like
([immigration.md](immigration.md), "Like for like"), and **with the game's people off** (no ages kept) a town's
hands are this share of its people.

### Where it is read

- **The labour supply** (`econ::step_month`): each town's hands for hire are its share in work times its
  people, before the carters, the sinkers, the navvies, the menders, the teachers and the university's staff are
  taken out of them (`who_works::supply`).
- **The two places that turn the works' hands into townsfolk** (`towns::update_urban` under the game's rules,
  `land::update_urban` under the port's): a town's townsfolk are `0.04 + 0.8 * works' hands / hands` of its
  people, and `hands` is its people in work (`who_works::hands`). A works' hand brings a household, and with
  fewer of the people at work each hand brings more of it.
- **The first city's pull of opened jobs** (`city::pull`), and the facts that divide by the hands
  (`carters_share_of_hands_Y`, `carters_between_towns_share_of_hands_Y`, the check of more at work than people).

**Nobody is counted twice.** The count has the university's students out of work, so the university holds none
of them out of the hands, and hires its staff out of the people in work, as the teachers are: they are at work.

### What the purse does

Nothing new: it takes its rate on the pay there is, and its budget balances by its rule (`state.md`). With
fewer people in work and as many pensioners and pupils, the rate is higher than it would be with everyone at
work.

## Its numbers

Chosen again on 4 December 2026 (S6), each with its source, written here before any island was played under
it. They are readings by hand, to two figures, not fits.

| name | game | what it is | source |
|---|---|---|---|
| `who_works.child` | 0.25 | of those aged 10 to 14 not at school, the share at work | the census of England and Wales, 1851: about 37 in 100 boys and 20 in 100 girls of 10 to 14 had an occupation, a little under three in ten of both together, most of the rest at school or at home (Kirby, *Child Labour in Britain, 1750-1870*, 2003; from memory). A quarter, read by hand |
| `who_works.working` | 0.70 | of those aged 15 to 64 not at school or the university, the share at work | one rate for both sexes: in England and Wales about 1900 nearly all men of 15 to 64 had an occupation and about a third of women (the censuses of 1891 to 1911; from memory), and the census missed much of women's work in the household and on the farm. 0.70, read by hand; it was 0.705, fitted so that the island's count in 1900 was the half it played, which no longer exists |
| `who_works.old` | 0.55 | of those 65 and over whom no pension reaches, the share at work | men of 65 and over in England and Wales, 1881: about seven in ten had an occupation, falling to about half by 1931 (Johnson, "The employment and retirement of older men in England and Wales, 1881-1981", *Economic History Review* 47, 1994; from memory); women far fewer. A little over a half for both, read by hand |
| `who_works.pensioned` | 0.08 | of those a pension reaches, the share who work on | the United Kingdom about 2000: between five and ten in a hundred of those over 65 in work (the Labour Force Survey; from memory) |

The four shares are the design's table, with one rate for all the working ages where it had a rising one for
25 to 64. Nothing else of the rule is a number.

## What eight islands show

Islands 1 to 8, both starts, to 2050, under the game's rules with six families (the sweep of
[played.md](played.md), "What eight islands show"), as they stood on 4 December 2026 before births came to compare
the young's living with the living they grew up in: births' older rule, on the 1740s' hazards, where 1750 begins at
an old country's 0.498 (today 0.490). The share of the people in work (`work_share`, the year's mean), the mean of
the islands with the least and greatest:

| | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| settled | 0.498 | 0.468 (0.467-0.471) | 0.463 (0.460-0.465) | 0.470 (0.461-0.477) | 0.476 | 0.441 (0.430-0.457) | 0.409 (0.408-0.415) |
| Landfall | 0.498 | 0.429 (0.426-0.432) | 0.449 (0.445-0.452) | 0.457 (0.454-0.460) | 0.475 | 0.448 | 0.412 (0.410-0.415) |

and by age, settled (Landfall within a hundredth, but its old in 1950, 0.13, whose pensions came later on some
islands):

| | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| under 15 | 0.074 | 0.071 | 0.071 | 0.071 | 0.017 | 0 | 0 |
| 15 to 24 | 0.70 | 0.70 | 0.70 | 0.70 | 0.69 | 0.57 | 0.53 |
| 25 to 64 | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 |
| 65 and over | 0.55 | 0.55 | 0.55 | 0.55 | 0.08 | 0.08 | 0.08 |

- **The first century has fewer hands than an old country's one in two.** The stationary people the rows begin
  as become a growing people with more children, who work from ten at a quarter: 0.47 of the settled island's
  people from 1800 to 1900, and 0.43 to 0.46 at Landfall, whose births are higher.
- **What each takes, in hands**, settled, the mean of the islands: school 18,800 in 1950, 24,700 in 2000 and
  18,100 in 2050; the university 1,900, 8,300 and 10,000; the pension 41,000, 115,800 and 115,400. The pension
  costs most because the old are many and most of them would otherwise work at more than half time.

## In the viewer

Under the people by age, at the foot of the island half of the Markets panel, a chart **Who works**: the share
in work of all people and of each age (under 15, 15 to 24, 25 to 64, over 64), year by year from 1750, with
their figures in the year on the clock (`crates/isostate-viewer/src/ages_chart.rs`); `print` on that half adds
a `who works:` line. The Rules tab's chips for the years of school, the pension's age, its share and the
university's share say that they take hands out of work.

## Tests

`tests/hands_by_age.rs`: the hands are counted from the first month of the warm-up; the first count of both
starts is the old country's; with the game's people off a town works as an old country. `tests/who_works.rs`:
nobody is counted twice (on island 5 to 1935, no age has more at work than it has people, the count's students
are the university's, the university holds no student out of the hands, and its staff are still hired). In the
module, the count with school, students and a pension, set against the count with none of them: what each
takes, added back, is all that would work.

## What worries me

- **The old leave work at once.** A pension that reaches a person takes them out of work whatever it pays, so
  the work of the old falls from 0.55 to 0.08 within a generation of the first pension, where in history it took
  most of the century. The book's pension at 65 comes in 1917 (the design dates it 1945 to 1948 for Britain).
- **One rate for the working ages** leaves out what history's rise in work came from, women's: in 2050 the
  island has 0.41 of its people in work, where history's rich countries had about half. A rule of households
  would raise it.
- **The count is the year's at its start.** A town's share is set at the year before's end and held for the
  year; a town founded in the year takes the island's.
- **The children of 10 to 14 work at a quarter from 1750**, a reading of 1851; in the 1750s more of them may
  have worked, at home and on the farm, and fewer been counted.
