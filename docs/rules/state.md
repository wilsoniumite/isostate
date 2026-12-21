# The state

A treasury that balances, a tax on pay or on the land's rent, and schools, pensions and a university under a book of acts the island meets by itself. `purse.rs`, `university.rs`; `state.enabled`, on.

## How it works

1. The treasury is a purse (`econ::money_total` counts it); every flow is a transfer with a town's households in the month.
2. `purse::month` takes the rate on pay as it is banked: all wages, the teachers' and staff's included, and nothing else. No debt: short of money, it pays teachers and staff first, pensions from what is left, and counts the month short.
3. `purse::close_year` (after the ages close, before `who_works::close_year`) reads the book, sets the laws, counts next year's pupils and pensioners from the ages' rows, and sets the rate: `(spend * (1 + reserve_months/12) - treasury) / pay`. Spending is next year's programmes at December's wages, scaled by this year's real cost over its cost at December's wages, grown by pay's mean growth over `GROWTH_YEARS` (held to -5%..+10%), with rooms and road works in hand ([highways.md](highways.md)). Past `rate_cap` every programme is cut by one share, `purse.cut`, and the news says so.
4. The default book (`purse::book`), from `book_from`: schools of 6 years when towns hold `SCHOOLS_TOWNS` of the people, 9 and 11 a `GENERATION` apart; a pension when over-64s pass `PENSION_OLD`, a later one past `PENSION_RICH` baskets a head. Acts are news in January (`purse::announce`). `state.book = none` meets none. Chips (`school_years`, `pension_age`, `pension_share`, `university_share`; below nothing is the book's) override it from the year set. They are four of the laws on the Laws tab ([laws.md](laws.md)), which says who put each in force and who would pay and get under the others.
5. Schools grow toward their law by `year_room` of it a year. The treasury hires `school_hands` a pupil out of the town's hands before the wage is sought (`take_teachers`, at most `TEACHERS_MOST` of what the others left), counted at work, paid the town's wage. A cohort turning fifteen gets the years paid while it was at school (`purse::cohort_years`) where more than its families bought ([births.md](births.md)).
6. Pensions: each person over the age is paid the share of the town's wage, times `cut`. Schools and pensions take people out of work ([hands.md](hands.md)).

## The rate on rent

What the state taxes is a law, `state.tax`: pay (0, as before) or rent (1). Piece 4 of [designs/politics.md](../designs/politics.md).

- Under rent, `close_year` lays next year's need, `spend * (1 + reserve_months/12) - treasury`, on the land's rent first: the year's rent of every town above nothing (farms, pits, works' sites and town houses, as `econ::pay_rent` paid it out), grown as pay grows. The rate on rent is the need over that rent, at most all of it. What the rent cannot bear falls on pay, at the rate on pay, and past `rate_cap` on pay the programmes are cut as before. Both rates are shown on the Laws tab.
- `econ::pay_rent` notes each town's rent of the month (`purse::note_rent`). `purse::month` takes the rate of it before the purses are credited: the owners' part out of the owners' income, the part paid by head (`rent_by_head`) out of the common fund. With rent by head, the tax on rent and the dividend together are the paper's tax on rent and payment to all.
- The law is read as the year closes and is in force from 1 January. A game whose rules do not name it plays the tax on pay, and its rules are written as before.
- The books count the rate on rent apart (`IslandYear::tax_rent`): it leaves the landlords and the fund, as the rate on pay leaves the households.

## The university

7. The seat is the town with the most townsfolk when the first act is met (`choose_seat`). The first university opens there `FIRST_AFTER` years after the first schools act, a second in the largest other town `SECOND_AFTER` years on. The sandbox may found or close one.
8. Each year's end the book's share (`book::SHARE`) of every town's eighteen-year-olds goes to the nearest open university by the cost of the way, as migrants go, with cash, ages and schooling (`move_students`). Taught `university_years`, students are townsfolk there and out of its hands. Share times years is added to a cohort's schooling.
9. Staff, `university_hands` a student, are hired as teachers (at most `HANDS_MOST` of what teachers leave); `JUDGING` of them count as judging in [pay.md](pay.md), the rest clerking.
10. Rooms, `university_rooms` of building work a student, are ordered through the ledger (`rooms_order`): a twelfth a month of what lacks and wears, at most `ROOMS_PURSE` of the treasury, paid to the town's merchants (`rooms_got`). They wear `ROOMS_WEAR` a year.

## Its numbers

| name | value | what it does | source |
|---|---|---|---|
| `reserve_months`, `rate_cap` | 2, 0.5 | treasury held; highest rate | picked by hand |
| `year_room` | 0.15 | a programme's growth a year | picked by hand, as `works.year_room` |
| `school_hands`, `SCHOOL_FROM` | 0.1, 5 | hands a pupil (a teacher to fourteen and keepers); school age | picked by hand |
| `TEACHERS_MOST`, `HANDS_MOST` | 0.25, 0.25 | caps on teachers, then university staff | picked by hand |
| `GROWTH_YEARS` | 10 | pay's growth read over | picked by hand |
| `state.tax` | 0 or 1 | the law: pay, or rent first and pay for the rest | the design's two answers |
| `book_from` | 1900 | no act before it | a date ([years.md](years.md)) |
| `SCHOOLS_TOWNS`, `SCHOOL_STEPS`, `GENERATION` | 0.30; 6, 9, 11; 25 | school acts | the design's, by hand |
| `PENSION_OLD`, `PENSION_FIRST` | 0.055; 70 at 0.2 | first pension | the design's |
| `PENSION_RICH`, `PENSION_LATER` | 12; 65 at 0.25 | later pension | the design's |
| `FIRST_AFTER`, `SECOND_AFTER` | 5, 50 | years to the foundings | picked by hand |
| `book::SHARE` | 0.012 (1900), 0.027 (1938), 0.058 (1954), 0.085 (1962), 0.14 (1970), 0.13 (1980), 0.19 (1990), 0.33 (2000), 0.45 (2010), 0.50 (2020 on) | share of a cohort entering, straight between | Britain: Robbins report, *Higher Education* (Cmnd 2154, 1963) to 1962; age participation index 1970-2000; participation rate after |
| `university_years`, `university_hands`, `JUDGING` | 3, 0.15, 2/3 | years taught; staff a student; who teach | picked by hand |
| `university_rooms`, `ROOMS_WEAR`, `ROOMS_PURSE` | 60, 0.02, 1/6 | rooms a student; wear; monthly cap | picked by hand |

## What must stay true

- Money balances: every flow is a transfer within the month.
- With the book at `none` and no chip, nothing is paid. Where nothing flows nothing is added (`if net != 0.0`), so incomes stay to the bit; keep those guards.
- A chip set in 1750 is law from 1751: it is not the book (`tests/state.rs`).
- The budget scales on this year's real cost. Twelve times December's cost let the treasury swing from nothing to nearly four months: December's wage is not the year's, and one year's growth runs back the next.
- Teachers are hired hands: a good nobody makes stands at forty times its base price, which the treasury would pay.
- Students are out of the count of hands and staff are at work; nobody is counted twice.

## What is wrong with it

- The book is a date and fixed conditions in place of the franchise, parties and voters; without the date they are met before 1800.
- Nothing reads the wage after tax, so the rate costs no work. Nothing reads the rent after tax either: no works or farm is bought or left for it, so the rate on rent moves incomes only, as the paper says a tax on rent should, and for the game's want of a reason.
- The rate on rent is set on last year's rent grown as pay grows. A year whose rent falls short leaves the treasury below its reserve for the next year to mend.
- Schools buy no rooms or books; teachers earn the one wage. Both cost less than history's.
- The later pension comes early on twelve baskets. The second university comes by date, not need.

"No dates left in the rules" on the road ([ROADMAP.md](../ROADMAP.md)) takes the book's date; the rest waits for politics, after 1.0.
