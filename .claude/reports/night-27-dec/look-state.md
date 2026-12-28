# look: state

## The story

In 1750 the state was small and worked: 233 people at its desks, £6,900 of taxes a year and hardly any debt. Stella then changed four laws. She fenced the commons (26 December 1750), had nobody feed the hungry (10 March 1751), let lenders ask what they like (27 April 1751), and gave all rent to everybody by head (6 December 1755). In the silver rush the state lost its clerks. A miner's hour at the seat rose to £1.77 in 1758 while the state offered a clerk £0.036, so clerks saw to 77 in 100 of its dues in 1750 and to half of one in 100 in 1757. Taxes fell to £540 in 1755, and between 1756 and 1764 the government ended and began again eight times with £300,000 to £670,000 in its chest. So her rent law stood on paper until about 1766. Clerks came back slowly (30 in 100 of the dues in 1768, 90 in 1810), and with them the state became a pump that takes the rents of families and hands them out by head: 20.1 of 22.9 million pounds of taxes in 1843 and 15.5 of 18.0 in 1854. From about 1792 it mistook the rent waiting to be handed out for its own money, taxed too little and borrowed the rest. Its debt rose from £0.18 million in 1790 to £21.4 million in 1833, at some 12 to 13 in 100. It took about three quarters of all bank loans in 1843 and never missed a payment. From 1833 the debt fell, to £10.3 million in June 1854. The councils built water works (77 in 100 townspeople had piped water in 1853), some hospitals, parks, many roads and many houses to let. They live on rents and on what the dead leave more than on rates, and £2.6 million lies in their chests while 14 of their buildings stand half finished. Nobody was fed by law from March 1751 to the end. 756,000 people died of hunger from 1752 to 1853, 18 in 100 of all deaths, and the News said 1,197 times that nobody feeds them. Eight more laws changed by themselves on British dates between 1751 and 1847; only the ten hours and the tax on pay leave a mark in the figures.

## rent_pot_makes_the_debt: The state borrowed up to 21 million pounds because it counts the rent it holds for everybody as its own money, and so taxes far too little.
(fault, severity 5, cause read_in_code; known: new. OPEN.md and law_and_offices.md do not mention it. It shows only when a law gives rent to everybody, which Stella chose.)

**Evidence.** gov_pot.py, 1843 state. The chest counted £2,295,000, of which £1,778,000 was rent not yet handed out (state/pot.json) and only £518,000 its own. It needed £3.79 million a year: £0.62 million for its house, £3.17 million for its debts. By the rule as written the tax level comes to 0.645, and the level found in the state's memory is 0.645. Without the pot it would be 1.134, that is £4.2 million to raise and not £2.4 million. In 1854 the same sum gives 0.278 with the pot and 0.779 without; the level found was 0.426, on its way down, since it moves half way each quarter. Second sign (gov_chest.py): from 1782 to 1850 the chest was on the mean 1.06 times a month of ALL outgoings (spread 0.17), exactly the line at which the state borrows. Third sign (gov_taxlevel.py, the News): on 14 November 1795 the four taxes were set to bring £52 a year 'because of the chest', while the state owed £1.4 million. Debt: £0.18 million in 1790, 2.7 in 1800, 8.6 in 1810, 17.2 in 1820, 21.4 in 1833. In 1854 debt service of £2.14 million took 85 in 100 of the £2.52 million of taxes that are its own.

**Cause.** Two rules in crates/state/src/treasury.rs pull against each other. set_taxes (line 189) wants three months of the state's OWN needs in the chest and subtracts chest() (line 367), which includes State::pot, the rent that belongs to everybody. borrow (lines 286 and 304) wants at least one month of goes_out() (line 142), which includes the rent handed out, repayments and even coin put into its own bank account. So the tax rule drives the chest down to about £1 million, the borrowing rule fills it to about £2 million, and lenders pay the difference every year. I did not run a mended version, so that this explains all 21 million is a conclusion from the rules and the sums.

**In main.** Yes. treasury.rs, visits.rs, sums.rs and lib.rs in crates/state are the same file in 0.17.0, in main and in as-many-as-eat (compared with diff).

**Next.** Hold everybody's rent apart: chest(), at_hand, for_others and the mint should not see the pot, and what only passes through (rent handed out, own savings) should count in neither rule. Both rules should then ask for the same chest. Then live from 1790 and see whether the debt appears at all.

## state_debt_is_the_banking: Most bank lending of the nineteenth century went to this mistaken debt, and the 'reasonable' savings rate rose with it.
(fault, severity 5, cause suspected; known: new)

**Evidence.** gov_lent.py: £15.6 of 20.4 million of running bank loans in 1843 were to the state (76 in 100), £10.1 of 14.1 million in 1854 (72 in 100). Two banks, 94 and 41, hold 94 in 100 of it. In 1854 bank 94 had lent the state £4.5 million at about 12 in 100 and held £3.1 million of the state's own savings; the state earns about 6.7 in 100 on its savings. The savings rate was 0.1 to 0.5 in 100 until 1805, 1.8 in 1810, 4.0 in 1815, 7.6 in 1830 and 5.1 in 1850. Its correlation with the state's debt from 1790 to 1851 is 0.97. All money beyond the coin grew from £1.4 million in 1790 to £21 million in 1835, about as much as the debt.

**Cause.** The state bids for safe loans at up to 5 in 100 plus what prices rise by (treasury.rs borrow, cost::PUBLIC_WAITS), is always trusted, and always wants more. So banks have one safe borrower without a bottom and can pay savers. The first half follows from the finding above; that the savings rate hangs on it is a correlation and not a trial.

**In main.** Yes, same code in crates/state.

**Next.** Mend the debt first, then judge the bank rates again. I expect the savings rate to fall back towards nought and works and farms to be offered more loans. Whoever reviews the banks should not take the calm rates for a sign of health.

## nobody_feeds_was_her_law: Poor relief is nought because Stella set the law to 'nobody' on 10 March 1751, and putting it back helps only a little.
(open_question, severity 4, cause proven; known: That relief misses hungry people is in OPEN.md ('The parish passed by ...') and mended further in branch as-many-as-eat. That this game ran without relief is new.)

**Evidence.** begun.json: day 433, law 4 (hungry), answer 3 (nobody). fed_by_parish was 1,349 in 1750, 376 in 1751 and then nought. Two trials. (1) 1750 to 1752 lived again from 1749.world without any of her laws (gov_out/nolaws.csv): 714 died of hunger in 1752 where her game has 934; all deaths 17,208 against 17,499. One luck. (2) 75 days from the last evening of 1843, same luck, once with parish relief from 2 January 1844 and once without (gov_out/w44_parish.csv, w44_nobody.csv): 20,383 of 25,081 people without bread were fed by a rate of 0.4 in 100; 53,346 were hungry against 57,928; people dead of hunger in the last twelve months 11,531 against 11,805; 315 more people alive. In all, 756,398 people died of hunger from 1752 to 1853, a quarter of all deaths from 1844 to 1853. Relief as the parish gives it would have moved £472,000 in 1854, 2.6 in 100 of taxes. The branch as-many-as-eat already changes relief.rs so that a thin family is fed whatever its purse looks like on paper.

**Cause.** relief.rs given() returns nought for that answer, as the law says. That relief does so little when it is on is the open part: it feeds whoever lacks coin and bread on paper, and most of the hungry are not among them (57,928 hungry, 34,472 'cannot buy bread'). Why was not followed here.

**In main.** The law is the same. relief.rs in main equals 0.17.0; as-many-as-eat differs (it feeds 'thin' families).

**Next.** Do not read this game's hunger as the parish failing, and do not expect the parish to end it. Repeat the 75 days with the relief of as-many-as-eat to see how much its rule adds.

## no_clerks_beside_a_full_chest: For ten years the state had almost no officials while hundreds of thousands of pounds lay in its chest, because it never offers more than the trade was paid before.
(fault, severity 4, cause read_in_code; known: The halving and an empty chamber beside £70,000 to £100,000 are in OPEN.md under 'What law_and_offices left open' (e). The eight ends and the ten years are new.)

**Evidence.** gov_clerk.py and gov_news.py. At the seat, Windheath, in 1758 an hour of a clerk was paid £0.036, of a labourer £0.044, of a miner £1.77. Clerks there fell from 485 in 1750 to 116 in 1763. State hands: 233 in 1750, 24 in 1755, 6 in 1757, 14 in 1763, 171 in 1766. Treasury: £312,000 in 1756, £557,000 in 1758, £669,000 in 1764. A full staff of about 300 clerks at that wage would have cost some £27,000 a year. The government ended on 6 March 1756, 24 May 1757, 22 July 1758, 19 October 1759, 9 January 1761, 28 March 1762, 4 June 1763 and 28 August 1764, and began again 3 to 48 days later each time. Taxes were £540 in 1755.

**Cause.** crates/state/src/hall.rs line 362: the offer is usual_wage, a slow mean of what clerks went for and so mostly the hall's own last wage, times 1 + keen. keen grows by 4 in 100 a week (line 383) only while more clerks live in the town than it employs, and is halved whenever anybody at all comes (line 435). Full coffers do not enter. In a wage storm this never catches up.

**In main.** Yes, hall.rs is the same file in main and in the branch.

**Next.** Let a hall reckon what a filled desk is worth to it: a state clerk brings in many times his wage in taxes. And let it look at what the same people could earn elsewhere in the town, not at its own last offer. That is what an employer who must have somebody does.

## rent_law_takes_walls_and_builders_do_not_know: 'All rent to everybody' takes the rent of houses along with that of the ground, and nobody who builds or buys reckons with it.
(fault, severity 4, cause read_in_code; known: new)

**Evidence.** wide.ground, the part of rent that is for ground and not for walls, is 1.0 in the states of 1749, 1843 and 1854. Recomputed for 1854 (gov_ground.py, gov_who.py): the ground under houses is put at £77 million a year and farmland at £169 million, while rooms are let for about £11 million and farmland for about £38 million by the leases, and the output of the whole region was £116 million in 1853. In 1854 the 28,083 people who live on property got £459 each in rent and lost all of it, net minus £451 a head. A search of all crates finds law.rent_to_all read only in crates/state (and in the screen of surprises). Not taxed at all: the great farms of the towns (£8.7 million of rent by the leases), councils (£1.0 million), the state's own houses.

**Cause.** sums.rs lines 293 to 302: ground under houses is priced at the mean of the dearest square metre in the middle and the cheapest at the edge, over all built land, and farmland at board rent, what a harvest might bear. The sum is larger than all rents, so the share is capped at 1. visits.rs takes the tax only of groups. towns/src/streets.rs hope() (line 289) counts the full rent for the builder. The design says such a tax 'leaves the farming as it was, because the land stays where it is'; that does not hold for walls.

**In main.** Yes, sums.rs, visits.rs and towns/src/streets.rs are the same in main and in the branch.

**Next.** Weigh ground by what each street's plots really let for, let the tax reach every landlord and not only families, and let whoever builds or buys count what the law leaves him. Then the law would lower the price of land and leave building alone, which is what makes it interesting.

## council_base_larger_than_the_country: The council rate looks like nothing because it is laid on land rents that nobody pays, larger than the whole output of the region.
(number, severity 2, cause read_in_code; known: new)

**Evidence.** The base of all councils in 1854 is £177.8 million a year (gov_council.py), the output of the region £116 million, farm rents by the leases some £38 million. The rates brought £293,000: 0.16 in 100 of the base. council_rate fell from 3.2 in 100 in 1750 to 0.6 in 1853, and 40 of 55 councils ask for less than 0.1 in 100.

**Cause.** council.rs line 127 base_of() adds sums.farms, and visits.rs line 90 worth() takes the rent of the tract from the board. would.rs says of the same figure that no landlord has ever seen it, and uses the leases instead.

**In main.** Yes. base_of is the same in main and in the branch.

**Next.** Lay the rate on what the ground is let for by the leases. The same figure would mend the rent law above.

## councils_sit_on_coin: Councils have become landlords and heirs with 2.6 million pounds, nearly all of it more than they need, and nothing gives it back.
(missing, severity 3, cause read_in_code; known: OPEN.md says 'councils keep nothing' as a rule and lists G12 (coin gets stuck) without this place.)

**Evidence.** gov_council.py, gov_estate.py, last day: 32 councils hold more than three years of their needs, £2.45 of 2.60 million. Oldwaters has £479,500 and needs £10,500 a year. £1.03 million lies with five market posts that have no council at all (Stenforce £508,000 with 816 people, Fairclearing £457,000 with 481). The record's council_coin does not see these, which is why it says £1.16 million in 1853 where coin_councils says £2.22 million. In 1854 councils took £815,000 in rents, £191,000 from what was wound up, £82,000 by inheritance and only £293,000 in rates. 17,769 of 294,000 houses are theirs. In 1790 one town, Hollowmoor, held £1.71 million, 4 in 100 of all coin.

**Cause.** Whoever dies without heirs leaves everything to the nearest council (estates.rs falls_to_all), and councils build homes where rooms are short (towns/src/streets.rs builder). A council whose chest is full only lowers its rate to nought (council.rs meet) and wishes for one public thing at a time. When a council ends its chest stays where it is (council.rs change).

**In main.** Yes, same code.

**Next.** What a full chest is for is missing: more than one building at a time, relief beyond the law in a bad year, or a share back to those who pay. A council that ends should hand its chest to the next one or to the state.

## one_stuck_building_stops_a_town: A sewer that waits for pipes nobody sells keeps a council from building anything else for years.
(fault, severity 3, cause read_in_code; known: The kind of fault is in OPEN.md for houses ('nobody begins a house for which he could not have the doors in time') and for lamps and stations; for the pipes of councils it is new.)

**Evidence.** gov_stuck.py, June 1854: 17 councils have a building in hand, of which one was begun in 1847, two in 1850, three in 1851 and five in 1852. Eadkopje's sewers have been on the list since 12 December 1847: £8,017 of £10,441 spent, nothing laid, no hands. Drainpipes were never sold in Eadkopje while 5,000 to 10,600 a year were asked for in vain from 1849 to 1853; in Oldwaters 20,800 to 50,000 a year. The record shows drainpipes made in 1810 and 1830 only, of the years looked at. 17 sewage works were built and 8 towns have drains.

**Cause.** build.rs line 55: while anything is rising nothing else is wished for, and a project is dropped only when it is gone from the board. The works for sewage is wished for before anybody asks whether there are pipes for the streets.

**In main.** Yes, build.rs is the same.

**Next.** Give councils the rule that builders of houses have since 25 December: begin only what could be finished in time, and let a stopped project free the place on the list. Why nobody makes drainpipes though towns ask for tens of thousands belongs to the side of works.

## news_gives_false_reasons: The News gives reasons for the state's troubles that are not true.
(display, severity 3, cause read_in_code; known: Related to G13 in ROADMAP.md ('The game does not say what goes wrong'); these cases are new.)

**Evidence.** gov_news.py and the last script of gov_debt. (1) From 1810 to 1849 the News says of about £21 million of new loans that the state borrows them 'for the towns'; it lent the towns about £0.6 million in those years. (2) At all eight ends of the government it says that taxes cannot pay for it; it had £312,000 to £669,000 and had lacked anybody at its desks for a year. (3) state_spends counts coin put into its own savings (£1.26 million in 1854) and repaid debt as spending: in 1758 £920,000 were 'spent' with 7 people in service. taxes counts rent that is handed straight out again, 86 of 100 pounds in 1854.

**Cause.** lib.rs line 330 calls the whole loan 'for towns' as soon as the towns want one pound (to_lend > 0). treasury.rs stand() has one reason for two causes. record/src/list/others.rs lines 75 to 81 sum all that goes in and out.

**In main.** Yes, state is unchanged. I did not compare the record crate.

**Next.** Say the share for towns only for that part, name the empty desks, and split both figures into the state's own and what passes through.

## laws_come_on_british_dates: Laws change on British dates whatever the region is like, and most of them leave no trace.
(missing, severity 3, cause read_in_code; known: Known and meant: laws.toml, design page 12, ROADMAP.md.)

**Evidence.** gov_news.py and gov_effect.py. By themselves: toll roads 18 January 1751, open trades 25 November 1814, unions 2 December 1824, votes for ratepayers 30 August 1832, tax on pay 27 April 1842, forced sale 3 October 1845, ten hours 1 February 1847, set prices 17 February 1847. Seen: hours a year fell from 2,422 to 2,394 in the month of the ten hours and were back at 2,417 by 1851. State hands rose from 1,856 in 1842 to 2,292 in 1843, since each kind of tax adds visits. No break within three to five years of 1814, 1824, 1832, 1845 or the price law in wages, incomes, prices or work. Who has a voice does nothing yet.

**Cause.** laws.rs day_of(): the year in the facts and a drawn day. laws.rs names law.voice as waiting for politics. Dated laws were Stella's choice on 22 December 2026 until politics comes.

**In main.** Yes.

**Next.** The sums of who gains and who loses are already made each month for every answer. Let a law come when those who gain outweigh those who lose for some years, as page 12 says. That turns eight dates into something to watch, and needs no new figures.

## usury_law_is_seen: Two of her laws show clearly: free interest doubled lending at once, and fencing ended a million hectares of common.
(works_well, severity 3, cause proven; known: new as a measurement)

**Evidence.** Lent by banks at the end of the year in her game and in the control without her laws: £79,900 against £35,600 in 1751, £106,400 against £50,200 in 1752. The loan rate stood at 5.0 in 100 under the old law in December 1752, where her year had 8.8 on the mean. Commons: 1,091,000 hectares in 1749, 1,025 in 1843, 433 in 1854. One luck; that lending would have stayed behind for longer was not lived.

**Cause.** cost::interest_most is read by whoever lends; fields/src/owners.rs law_of_commons shares the ground out and hedges it tract by tract, seven tenths to the lords.

**In main.** Not compared line by line; nothing in the notes of 0.17.1 touches it.

**Next.** Keep it. A page that shows two histories side by side, as design page 12 asks, would let a player see this without a tool.

## laws_need_people: Laws hold only as far as somebody upholds them, and this works.
(works_well, severity 3, cause read_in_code; known: law_and_offices.md)

**Evidence.** The toll law was loose from 23 August 1757 to 29 December 1807 and the fence law from 22 September 1759 to 16 October 1805, because trust in the court fell from 0.98 in 1750 to 0.47 in 1795 and came back to 0.86 by 1850. Rent for everybody was collected as far as clerks came: about £0.02 a head in 1756, £2.5 in 1770, £13 in 1810. Constables stayed near 0.98 and order in towns at 0.96 to 0.99. The state never missed a payment on 1,860 running loans. The page shows for each law who gains, who loses and how much changes hands. The state lent towns £0.93 million in 104 years for water and drains.

**Cause.** order.rs, court and seen_to in state/src; would.rs for the sums.

**In main.** Yes, the same.

**Next.** Keep it, and tell the player louder when one of his laws stops being upheld: her fences were without a judge for 46 years, and one line in the News said so.

## schooling_without_school_places: School places are nought by definition and not because nobody learns; people buy lessons, and learning falls once the country is poorer.
(display, severity 2, cause read_in_code; known: The market for lessons is in OPEN.md under School; the measure is new.)

**Evidence.** gov_school.py: months of lessons made a year 244,000 in 1750, 890,000 in 1800, 1,570,000 in 1850; some 300,000 a year asked for in vain from 1810 on. Schooled: 0.16 in 1750, 0.70 in 1805, 0.55 in 1853. No school was built by a council, since the school law stays 'bought' until 1880. Students: nought from 1763 on.

**Cause.** council.rs show(): schools counts only places that everybody pays for, times law.school_paid, which is 0. The title in the record says 'the share of children for whom there is a place at school'. Why learning falls after 1805 was not followed; lessons grew less than people.

**In main.** main has 'students buy bread before lessons' (commit 22b6bfd2d), which touches students and not this measure. Not compared further.

**Next.** Count bought places as well, or call the figure 'free school places'.

## no_government_to_care_about: There is no government yet that a player could care about: it has no aim, no quarrel and nothing to show for its money.
(missing, severity 3, cause suspected; known: Politics is planned for after 1.0 (design page 12, laws.toml).)

**Evidence.** In 1854 the state spends £560,000 of its own on wages, for 2,650 people of whom 98 in 100 of the hours are clerks who collect and hand out. It keeps eight houses. It builds no school, no road and no hospital itself. The largest thing it does, 13 in 100 of all output passed from landlords to everybody, came from one click in 1755 and appears on no page as a result. Hunger killed 18,000 people in 1853 and moved no law.

**Cause.** This is my judgement of what the parts add up to. The machinery is there (purse, clerks, courts, sums of gain and loss); what is missing is anybody who wants something from it.

**In main.** Yes.

**Next.** Two small things would carry far without politics: laws that move by who gains, and a yearly account on the government page in plain sentences, saying what came in from whom, what went to whom, what is owed and what that costs, and what each law of the player has done since.

- SHE SAID: It settled into a state where there was some amount of government action. -> partly: The sums are large, up to 28 million pounds a year around 1835, but 86 to 88 in 100 of the taxes are rents passed on by head under the law she set herself in December 1755. What the state does with its own hands is small: some 2,600 people, nearly all clerks. The state's own budget was not at rest either: its debt grew until 1833.
- SHE SAID: There was some amount of rent bearing. -> right: Rents were about 23 to 27 million pounds a year in the state's count of 1843 and 1854. But since her law all of what families get in rent is taken and shared out, about £8 to £10 a head and year. The income figures show rent before that.
- SHE SAID: The bank rates were quite stable, or at least converging to some level, and quite reasonable. -> partly: The figures do look so: savings 5 to 8 in 100 from 1820 to 1850, loans 10 to 13. But the savings rate was near nought until 1805 and rose and fell with the state's debt (correlation 0.97), and that debt comes from a fault in the state's rules. Three quarters of bank loans went to the state in 1843.
- SHE SAID: There's a lot of shipping of silver around as coinage is put into circulation. That seems to be what's happening, at least. -> right: The state's mint struck it: all money was 2.0 million pounds in 1750, 5.5 in 1754, 19 in 1756 and 36 in 1760, and hardly grew after that. The mint buys at one price at the seat with whatever lies in its chest, so silver has to travel there. I did not follow single loads.
## Oddities
- A quarter of the state's visits, and so of its 2,650 people in 1854, are for a tax on rent that is laid on nothing, since all rent already goes to everybody (chores.rs line 450 counts kinds of tax, not what they bring).
- The treasury figure jumps from £562,000 in January 1854 to £3,195,000 in March, because its savings count only as far as the bank has coin in the till that day. Taxes are set by this figure.
- The state raised its taxes 3,349-fold in one step of the News on 1 May 1802 and 1,365-fold on 5 October 1792, after having cut them to almost nothing.
- The state is a landlord itself: £463,000 of rent in 1854, almost as much as its wage bill, from land and houses that fell to it.
- Councils spent £14.3 million on roads in 104 years, £6.4 million on wells and £1.7 million on public buildings.
- Councils started 6,000 housing projects and gave up 1,226; 471 stand open in June 1854, 129 of them stopped.
- Hospital beds in Ebonybay fell from 75 in 100 of need in 1830 to nought in 1853; its council had £256 in its chest at the end of 1850. Not followed.
- Edraspring, the largest town with 26,800 people in 1854, still had no drains and no hospital; its sewage works has been going up since June 1851 (£28,000 of £46,000 spent).
- Windheath, the seat, had only half of the constables it wants on the last day (0.51); nearly every other town has all of them.
- The parish law would have moved £536,000 in 1843, the workhouse £324,000; the page of the law shows this as £0.04 to £1.27 a head and says nothing of deaths.
- The state paid about 13 in 100 on its debt in 1843 while its own savings earned about 7.