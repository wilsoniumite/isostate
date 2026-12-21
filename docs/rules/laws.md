# Laws: the book on the screen, and who pays and who gets

The questions a region has settled, each with its answer in force, the year it took force and who put it there; and for each other answer, last year's books read as if it had been in force. Pieces 1 and 2 of [designs/politics.md](../designs/politics.md).

## How it works

Code: `crates/isostate-core/src/laws.rs` (it only reads), the rent's part in `econ::pay_rent`, the laws' list in `rulebook::LAWS`, and the Laws tab in `crates/isostate-viewer/src/laws_tab.rs`.

1. **The laws** are eight rules an edit sets, as it sets any rule (`Edit::Rule`), under a setting of their own, **Laws come**: by the book, or by voice ([voice.md](voice.md)). Every law's first answer, the book's, shows as Automatic: the book of acts' under the book, the voice's under voice.

   | Law | The rule | Answers |
   |---|---|---|
   | The vote | `state.vote`, read by the voice alone ([voice.md](voice.md)) | Automatic (the owners until widened), owners, town householders, householders, everybody |
   | Rent dividend | `rent_by_head`, read by `econ::pay_rent` | Automatic (none by the book), none, 25%, 50%, all |
   | Public schooling | `state.school_years` ([state.md](state.md)) | the book's, none, 6, 9, 11, 13 years |
   | Pension age | `state.pension_age` | the book's, 60, 65, 70 |
   | Pension | `state.pension_share` | the book's, none, 20%, 25%, 40% of the town's wage |
   | University places | `state.university_share` | the book's (history's table), none, 5%, 15%, 33%, 50% |
   | Tax base | `state.tax` ([state.md](state.md), "The rate on rent") | Automatic (pay by the book), pay, rent |
   | Poor relief | `state.relief` ([relief.md](relief.md)) | Automatic (none by the book), none, the parish |

2. **The rent dividend.** `pay_rent` pays `Params::rent_part` of each town's land rent into the common fund, which pays it out by head ([commons.md](commons.md)), and the rest to the town's owners. Its two ends are the two old answers: none is the landlords, all is the commons (`rent_regime`). A game whose rules say commons pays all of it whatever `rent_by_head` says, so a game saved before opens the same. An edit that sets all of it sets the commons too, so that a loss on the land falls on the fund and not on the owners, as under the commons; any less sets the landlords. It takes force in the month it is set. The state's four take force on 1 January after, as they did.
3. **Who put it there.** The last edit that set the law (the game's list of orders), or the book's last act on it (`purse::Act`), or under laws by voice the voice's last step on it (`voice::VoiceAct`, shown as By voice), whichever is later; and the act's condition with its numbers as they stood: the towns' share of the people, the share over 64, or spending a head in baskets, read from the record and the people by age of the act's year. A law nobody changed has stood since the game began. The university's book is history's table of shares, in force from the year after the book's first university was founded.
4. **Who pays and who gets** (`laws::Sheet`). For each answer not in force, the last complete year's books read as if it had been: the flows moved at that year's wages and numbers and nothing played again (the design's "small view"). The groups are the workers, the towns' households, and the owners, `lord_share` of the people. The treasury stands between them.
   - Rent dividend: the owners pay the change in the part times the year's land rent (farms, pits, works' sites and town houses, what `pay_rent` paid), and the workers get it.
   - A state programme moved by a cost: the tax in force takes it (`Books::levy`), the treasury passes it on, and the workers get it again as teachers' pay, pensions, or the university's staff and rooms. Under the tax on pay the workers pay it all and the owners nothing. Under the tax on rent last year's rent bears it as far as it has room after last year's take, the owners their part and the workers, through the fund, the part paid by head; pay bears the rest.
   - Tax base: last year's whole take (the rate on pay's and the rate on rent's) laid the other way: under rent, on the rent as far as it bears and the rest on pay; under pay, all on pay.
   - Poor relief: under the parish, what it would have paid last year (`PurseYear::relief_want`), raised of the owners' and the fund's rent and given to the workers; under none, last year's relief undone. The treasury takes no part.
   - The cost of school: the pupils between the two laws' years from five, at `school_hands` a pupil, at each town's mean wage of the year. It is the law at its full reach: schools grow toward a law by `year_room` of it a year (`purse::close_year`), so the sheet says in how many years (`Sheet::reach`: seven from none to six years at 0.15, three from six to nine), and the first year after pays about that share of it (planet 4, thin, 1851: six years read £543k on the sheet and the treasury paid £88k). Of a pension: those over the age at the share of the town's wage. Of the university: last year's students at the other share, at what a student cost the treasury last year (staff and rooms); with none, a cohort of eighteen-year-olds for each year taught at `university_hands` a student.
   - **Wages given up** stand apart: children at school (ten to nineteen, at their ages' rates in `who_works`), the old a pension takes out of work, students. Nobody gets them. They count in the workers' net, and not in the flows.
   - **What moves** (`Sheet::moved`): half of every flow to or from the workers and the owners, the treasury's left out. A group can pay and be paid the same sum: under the tax on pay the workers pay their own pension, so their net is the wages of the old at every share, and with all the rent by head a tax on rent falls on the fund, so both groups net nothing. The tooltip leads with what moves, and the print of a script with it, so an answer that changes only who inside a group pays reads apart from its neighbours (21 December, `laws-truth`: pension 20%, 25% and 40% had read the same, and the tax on rent £0.00 on both sides).
   - **The answer in force by Automatic.** A chip that names the answer the book or the voice has put in force (a pension of 25% while the book's is 25%) reads nothing, and says that it is the answer in force.
5. **For or against.** A group is for an answer that would have left it better off a head by a farthing or more, against one that would have left it worse off, and neither between.

6. **Figures beside a law** (`laws::Figure`): coverage beside the rent dividend ([gauges.md](gauges.md), "Coverage"), the rates on rent and on pay beside the tax base, and last year's relief over the region's income beside poor relief. Each tooltip draws the figure's series.

It is worked out on the game's thread when the view asks for the rules (`live::Cmd::Rules`), from what a game keeps.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| the rent dividend's answers | none, 25%, 50%, all | the chips | picked by hand: the design's quarter and half between the old two |
| `FARTHING` | £1/960 a head a year | less is neither for nor against | picked by hand |

The rest are the state's and `who_works`' own numbers, read where they stand.

## What must stay true

- The flows of every sheet add up to nothing (`laws::tests`, `the_flows_of_every_sheet_add_up_to_nothing`).
- The owners' row for all the rent by head, from none, is the year's rent (`all_the_rent_by_head_takes_the_years_rent_from_the_owners`), and in a played game it is the rent the books record (`tests/laws.rs`).
- A pension's share moves its cost though the workers' net stands (`a_pensions_share_moves_its_cost_though_the_workers_net_stands`), and a tax on rent paid by head moves the take and nets nothing (`a_tax_on_rent_paid_by_head_moves_the_take_and_nets_nothing`).
- A longer school shows what the workers pay in the rate on pay and the children's wages (`a_longer_school_shows_the_rate_on_pay_and_the_childrens_wages`).
- None and all are the landlords and the commons to the bit (`tests/laws.rs`), and a part between pays the fund and the owners what they had before between them.

## What is wrong with it

- **First round only.** It is meant so: people judge a law by who pays and who gets. It is not what the law would do. A rent dividend that let households refuse work would move the wage; until households choose their hours ([designs/hours.md](../designs/hours.md)) it moves incomes only.
- **Two groups.** The pension moves money from workers at work to workers who are old, and the school from parents to teachers. Both are inside one group, so the rows net to the wages given up. The groups of [designs/incomes.md](../designs/incomes.md) will split them.
- **Children's wages** count every child newly at school as leaving work, though families already buy some schooling (`ages::births::school_line`).
- **The university's rooms** are counted as pay to workers, though the builders' owners take a part.
- **The owners pay nothing** for the state under the tax on pay. That is the rule, not a fault of the sheet. Under the tax on rent they pay.
- **Relief under none** is what the parish would have paid at last year's prices and shortfalls; paid, it would have changed both.
