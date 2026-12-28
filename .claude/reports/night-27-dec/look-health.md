# look: health

## The story

On the evening before the first day the books are clean: 2,889 household groups, 1,442 works, 326 merchant houses, and every purse belongs to somebody alive. Coin grows from 2.0 million pounds at the end of 1750 to 31.6 million by 1758 and to about 40.7 million by 1790, and from then on hardly changes, so whatever gets stuck after that is missing elsewhere. From the first years merchant houses end and are never closed: all 35,059 that ended between 1750 and 1849 still have open purses in June 1854. A dead house gathers its coin at home while its bills are written on empty purses in other towns, so coin and debt stand side by side for ever. Idle coin ("coin_stuck") rises from 0.45 million pounds in 1798 to 4.0 million in 1822, 8.5 million in 1846 and 16.8 million in May 1854, and 9.0 million of that last figure lies with dead houses. The same frozen bills hold open some 3,000 firms that have had no works for decades. Household groups are merged away at 2,200 a year in 1750 and 7,000 a year in 1850, and nearly half of them (211,865 of 454,051) also stay open, because a few thousandths of a gram of milk or meat came in on the day they were to be closed, and nobody asks twice. From about 1770 landlords' fields are let twice over at each new letting, until in 1843 the leases cover 2.4 times and in 1854 2.5 times the ground that is meant to be let. The 197 farm leases of 1749 become 735,114 in 1843 and 973,146 in 1854, and going through them takes about a sixth of every day. Unpaid rents pile up to some 58 million pounds in 1854, more than all the coin there is, and are hardly ever struck out. News grows from about 4,600 items in 1750 to 53,400 in 1853, nearly all of it field sales of a few hundred square metres and failures over small sums. Through all of this the sums themselves stay right: coin, goods, people, loans and savings agree between books, board and record in 1854, and no monthly check ever stopped the game.

## dead-houses-hold-coin: Merchant houses that have ended are never closed, and in June 1854 they hold 9.0 million pounds, more than a fifth of all coin, beside debts of the same size that they could pay.
(fault, severity 5, cause proven; known: new as a cause. OPEN.md 'Where coin lies now' (26 December) and .claude/reports/nothing_stuck.md treat idle coin, but do not name this.)

**Evidence.** State 'last', scripts health_houses.py, health_dead_houses.py, health_dead_coin.py, health_trust2.py. 42,565 houses ever, 39,339 ended, 39,076 of those still have open purses (435,594 purses). Of the 35,059 that ended from 1750 to 1849 not one is closed. Their coin is 8,976,868 pounds of 41.5 million in all purses (notes included), 99.8 in 100 of it in the home purse. They owe 10.39 million, of which only 94,776 pounds are written on the home purse. 12,619 of the 20,439 dead houses with more than a pound have coin and savings within 5 in 100 of what they owe. Example: house 25655 of Lianalinn, ended 28 July 1834, has 77,092.33 pounds at home and owes 77,092.33 on 446 bills, mostly for clothes, on purses in Whitebank, Fairclearing and Mangobank with nothing in them; each bill has been asked for some 80 times. Test: with coin sent first to the purse on which each bill stands, 3,545 houses closed in 35 days from the last day, against 24 without (health_run_none.out and .err, health_run_peopletradelease.out, health.patch; that run also carried the repairs for groups and leases).

**Cause.** trade/src/purses.rs, clear(): all coin is brought into the home purse, then every debt is ended. BookAct::End pays only out of the purse named on the debt (books/src/act.rs, end, settle, pay), and that one was just emptied. What is over is reckoned as coin less debts, so exactly the debts stay behind. trade/src/founding.rs, after_end(), does not close while there is coin and debt, and books/src/act.rs, close(), refuses while anybody still owes the house, so dead houses hold one another open.

**In main.** Yes. clear() is the same in main (0.17.1) and in piece/as-many-as-eat, and after_end() is the same in main (diffed). In 0.17.1 merchants no longer sell to one another, so there will be fewer such bills, but bills to works, farms and firms (some 49,000 of the dead houses' bills here) go the same way.

**Next.** Let a house that ends pay each bill from where its coin is: send the coin to the purse the bill stands on, or let the books pay a debt out of all purses of one owner. Then let a dead house's claims pass to its owners or creditors, so that a ring of dead houses can end.

## living-with-old-bills: A debtor with enough property is given three more months again and again without end, so bills from the 1750s are still open and have been asked for up to 417 times.
(fault, severity 4, cause read_in_code; known: on_trust.rs itself tells of debts asked for 122 times in 1799 and mended the case of towns given up; this wider case is new.)

**Evidence.** health_trust.py, health_trust2.py. 481,239 bills between merchants stand, 9.7 million pounds; half are older than 22 years, the most often missed 417 times, yet only 59,890 pounds count as late, because each delay wipes the arrears. Of 410,375 such bills older than a year 382,671 stand on an empty purse, and in 404,435 cases the debtor has enough coin or savings elsewhere for that bill; in 355,121 he could pay all his bills. By kind: dead house to dead house 369,600 bills and 7.3 million pounds, living to living 61,385 and 1.37 million, dead to living 42,042 and 0.92 million.

**Cause.** banks/src/fail.rs, judge(), lines 230 to 242: if the debtor's things are worth more than his debts, every late bill gets a new day 91 days ahead (on_trust::GIVEN_TIME). After three misses the hurried value is asked, but there is no end to it, and nobody notices that the coin lies in another purse of the same owner.

**In main.** Yes, banks/src/fail.rs and on_trust.rs are identical in main and in the branch.

**Next.** Whoever has the coin pays: the judge should have the bill paid from the debtor's other purses before giving time. This mostly falls away with dead-houses-hold-coin.

## land-let-twice: Landlords' fields are let twice over: in June 1854 the farms pay rent on 7.15 million hectares while 2.85 million are meant to be let and 3.29 million are farmed at all.
(fault, severity 5, cause proven; known: OPEN.md, 'Where coin lies now', (f): Swallowcote lets 1.15 million hectares of 116,000 by 1775, cause not sought.)

**Evidence.** health_let2.py, health_let3.py, health_let43.py on fields/towns and the books. Ratio of leased to meant 2.5 in 1854 and 2.4 in 1843. Stonefield: 6,740 hectares meant to be let, 158,051 in leases (23 times); Reedbury 21, Aldwinbrook 15, Lianalinn 13. Towns whose farms have at least the reserve they aim at have ratios near 1, those with empty purses 3 to 23 (rank correlation -0.76). Rent asked is 2.48 million pounds a month where the ground that exists would leave 1.28 million by the program's own measure. Lived for 30 days from the last day with a note at each letting (health_land_none.err): 4,007 lettings, 28,558 hectares let anew, only 18,343 taken off the old leases, 10,215 hectares let twice in 1,170 lettings.

**Cause.** fields/src/owners.rs, let_afresh() and Notary::less(): when ground is let anew only the one old lease that runs out first gives way, up to its own size; the rest is dropped. The yearly measuring that would put it right (landlords()) is called only when the farms have their full reserve (month(), the else branch), so a town that has become poor stays wrong, and is poor because of it.

**In main.** Still in main (owners.rs identical). Repaired in both places in piece/as-many-as-eat: all old leases of the landlord give way in turn, and poor towns are measured too.

**Next.** Bring those two repairs of the branch into main ahead of the rest. A check that the hectares in leases are not more than those let would have found it in the first years. How many of the farms' failures, land sales and arrears follow from it should be measured after the repair.

## lease-splinters-cost-time: Each letting writes a new lease beside the old one, so 197 farm leases have become 973,146, and going through them takes about a sixth of every day.
(speed, severity 4, cause proven; known: new; OPEN.md (f) names the double letting, not the number of leases.)

**Evidence.** health_leases.py, health_leases2.py. 24,992 pairs of farms and landlord have 973,146 leases, up to 4,502 for one pair (landlord 169906 in Ambersands); half are under 1.7 pence a month, 627,142 (with those of families) under a hectare, 2,534 of nothing. Stopwatch from the last day, 3 threads: hearing of fields 34.6 of 215.6 seconds in 35 days (16 in 100); on many cores 6.3 of 32.6 seconds in 20 days (19 in 100, stopwatch-last.log). With leases of the same landlord in the same tract made one (937,423 joined, 41,894 left) it took 2.1 seconds. The whole test run was no faster, because my crude repair spent 46 seconds closing purses in between.

**Cause.** world/src/market_day.rs, deal_of(), makes a new deal for every trade in ground, up to four a letting (the bid has four steps), and books/src/act.rs, same(), joins savings books and shares but never leases. fields/src/lib.rs, hear(), then calls let_afresh() for each trade, and that collects all leases of the town again each time.

**In main.** Yes. The branch lets old leases give way in turn, which should end some of them, but it also writes one lease for each trade.

**Next.** More ground from the same landlord on the same terms is added to the lease he has, as with shares; with the branch's repair this needs care, because the new trade then has the same number as the old lease. And collect the leases of a town once a day.

## arrears-never-end: Unpaid rents are hardly ever struck out and in June 1854 come to some 58 million pounds, more than all coin in the country.
(missing, severity 4, cause read_in_code; known: OPEN.md (f) mentions only what is struck out for the farms; the rest is new.)

**Evidence.** health_rents.py. Behind on leases: families to farms 32.4 million (845 of 4,554 leases), farms to landlords 11.1, works to landlords for sites 7.4, firms for sites 3.1 and 1.6, works to farms 1.3, merchants for rooms 0.8. In 1843 families to farms 20.6 million. Group 386232 owes 1,005,930 pounds in Cypresshurst at a rent of 142 pounds a month, 7,088 months of it. Firms without any works owe 4.95 million, of which 0.55 million are wages, some since the 1760s: firm 6615, founded 1762, owes 27,383 pounds of wages. 690,397 of 847,898 land sales give arrears as the reason.

**Cause.** Arrears are struck out only for the farms as tenants, and only while their purse is below its reserve (fields/src/owners.rs, month()), and for some rents of families' rooms (people/src/roofs.rs:610). A family's farm lease has its rent lowered when it cannot pay (fields/src/held.rs, about 752 to 793), but what stood before stays for ever, and a lease with arrears counts as missed for ever, which makes its holder sell land every month (fields/src/estates.rs, who_sells). A firm without works does not end while anything is behind (works/src/ending.rs, wind_up).

**In main.** The same places in main; held.rs differs there by 17 lines, not about arrears as far as I looked.

**Next.** A landlord who cannot get old rent writes off what is older than some time, as the farms' landlords do, or takes the tenant's things; a firm with nothing left is wound up with a loss for those it owes. How the largest arrears arose (a rent set far too high for a time?) is not followed.

## groups-never-closed: Nearly half of all household groups that were merged away keep their purses and stores for ever, because a few thousandths of a gram of milk or meat arrive on the one day they are to be closed.
(fault, severity 3, cause proven; known: SPEED.md 'What to change' number 4 and .claude/reports/quick.md say that the rows stay; that the closing fails is new.)

**Evidence.** health_deadgroups.py, health_purses.py, and lived with a note at each closing (health_close.err, health_run_none.err). Of 454,051 groups gone 211,865 have 737,883 open purses and 707,728 open stores, with 109 pounds of coin in all. In 35 days 456 groups were closed and 251 refused, every one for goods: milk 246 times, meat 191, a few animals; for example group 457886 with 0.000003 and 0.000023 of a measure. Repeating the attempt closed 212,524 groups in a run of 35 days. 52 holdings in fields still name groups that went up to 6 days before.

**Cause.** people/src/passing.rs, hand_over(), about line 567: everything is passed on a second time after two days and the purse closed the day after, by an act that is sent once and never looked at. fields/src/held.rs, home(), gives milk daily to everybody who still has a row and a store in the town, and a merged group keeps its row for some days.

**In main.** Yes, passing.rs is identical in main and branch.

**Next.** Close when the books hold nothing, and try again until they do, as works/src/ending.rs, see_off, already does; and drop the holding of a merged group on the same evening.

## purses-everywhere: Every household and merchant keeps a purse in each town it was ever in: 119,348 purses for 5,730 living groups, nine in ten of them empty.
(speed, severity 2, cause read_in_code; known: SPEED.md, 'What to change', number 4: 'Let what is over leave the lists'.)

**Evidence.** health_purses.py, health_merge_mid.py. Living groups have 21 purses each, up to 62; 108,562 of the 119,348 are empty. 3,226 living merchant houses have 36,433 purses, up to 80 for one. In the test a kept year shrank only from 1,487 to 1,411 megabytes when 212,000 groups were closed, because closed rows stay in the lists. The save is 10.1 gigabytes, a year file 690 to 810 megabytes.

**Cause.** open_purse (books/src/act.rs) makes a new purse wherever somebody pays or goes to a fair (people/src/journeys.rs, towns/src/rooms.rs) and nothing gives it back; only promises have places that are used again (RESTS in books/src/lib.rs).

**In main.** The same in main.

**Next.** Do number 4 of SPEED.md for purses and stores as it is done for promises: empty purses away from home are closed after a year, and a closed place is used again.

## names-of-the-dead: What sellers remember of their buyers has grown to 13.6 million pairs, 84 in 100 of them with somebody who is no more.
(speed, severity 3, cause read_in_code; known: new)

**Evidence.** health_names.py on books/trust.json of the last day (1.03 gigabytes as text, the largest page of the books). 13,601,967 pairs: both gone 6.1 million, seller gone 3.5, buyer gone 1.8, both alive 2.1 million. Of 220,419 names 195,337 are of the dead.

**Cause.** books/src/trust.rs, forget(), is only called from close() in act.rs, and neither dead houses nor half of the dead groups are ever closed.

**In main.** Yes, for the same reason.

**Next.** It goes away once closing works. What it costs in memory was not measured apart.

## loans-without-end: A borrower who is late and has enough property gets his loan prolonged from its old last day each time, so loans run into the year 5365.
(fault, severity 3, cause read_in_code; known: new)

**Evidence.** health_held.py, health_loans.py. Of 44,664 loans with a last day 19,407 were prolonged, 10,819 more than five times (2.68 million pounds owed), the most 542 times. 5,348 are due after 1900 and 1,190 after 2100. Loan 150122 from group 123202 to group 93031, 4,732 pounds, is due in 5365. Rates themselves are sound: median 8.3 in 100, 99 in 100 below 16.5, none above 25.

**Cause.** banks/src/fail.rs, judge(), lines 243 to 246: the comment says 'half as long again as it was to run, from today', but the code takes the later of today and the old last day, and sets arrears and missed payments to nothing. It can happen every 28 days, so the debt becomes interest without end.

**In main.** Yes, fail.rs is identical in main and branch.

**Next.** Prolong from today, and once: whoever is late again with a prolonged loan is judged as the rest of the function does it.

## firms-without-works: Of 19,211 firms counted as alive 6,098 have no works, and 2,994 of them wait only for bills that dead merchant houses will never pay.
(fault, severity 2, cause read_in_code; known: new)

**Evidence.** health_firms.py, health_story.py. Half of these firms are older than 27 years and 1 in 10 older than 85, that is from 1770 or before. 3,029 wait for bills, 2,994 only for dead houses; 1,580 have 306,560 pounds of savings, nearly all at banks whose doors are shut; 1,645 owe wages or rent that nobody has coin for.

**Cause.** works/src/ending.rs, wind_up(): a firm ends only when nothing is owed to it or by it and its purse is empty.

**In main.** The same rule in main.

**Next.** Follows from dead houses and arrears. Until then every count of firms, from the board or iso-run, should leave out firms without works.

## happenings-noise: Of 2.46 million news items a yearly list of the 40 largest needs 4,200; two thirds are sales of tiny fields and failures over small sums.
(display, severity 2, cause read_in_code; known: new)

**Evidence.** health_happen.py, health_happen2.py, health_land.py, health_happen_cost.py. LandSold 847,898 (half of them under 0.07 hectares and 10 pounds, one ever reached ordinary weight), FirmFailed 691,587, ProjectStopped 217,589. Among the 'failures' are 330,300 told by banks, attorneys and for unpaid goods, a quarter of them of debts under 10 pounds, 1 in 10 under a pound, and the same bank in the same town told 5,045 of them. 4,565 items in 1750, 53,433 in 1853. 718 megabytes as text; in the running game record/src/told.rs keeps up to three copies of the list (their size not measured).

**Cause.** fields/src/estates.rs, sold(), and banks/src/fail.rs, tell_not_paid() and tell_failed(), tell a happening for every case however small; the paper sorts by weight afterwards, but nothing is ever dropped.

**In main.** estates.rs was not compared; fail.rs is identical.

**Next.** Below ordinary news a kind and a town are summed by month ('214 fields sold, 41 hectares'), and only what stands out is told by itself.

## larder-by-nothing: 'Bread in the larder' shows billions of weeks when a new group has not worked out yet what it needs.
(display, severity 2, cause read_in_code; known: new)

**Evidence.** health_anom.py, health_larder.py. Cypressgarth 1843: 2.27 billion weeks with 14,933 people; whole region that year 10.2 million weeks. 1,337 of 5,160 town years show more than two years of bread at home. On the last day Lowfell shows 1.7 million weeks.

**Cause.** people/src/stores.rs, larder(), line 248: food is divided by the least that a group needs a week, or by a thousand millionth where that is still nought, and the mean over heads is taken of these quotients instead of dividing sums.

**In main.** Yes, stores.rs is identical in main and branch.

**Next.** Add up food and need over all groups and divide once. Loans to deposits (one bank 330 million in 1804) and 'stock lasts' (594 billion weeks) have the same weakness.

## check-misses: The monthly check finds whatever is wrong inside one sum, but not whatever never ends or does not fit the world, so none of these faults could stop the game.
(missing, severity 3, cause read_in_code; known: new)

**Evidence.** Read: books/src/check.rs, people/src/telling.rs, trade/src/check.rs, fields/src/held.rs, world/src/check.rs. Checked: coin and goods add up, no purse or store below nothing, notes agree with banks, a promise stands on open purses, groups are where they are noted, shelves agree. Not checked: hectares let against hectares there, purses and claims of parties that ended long ago, promises missed for years, last days in far centuries, arrears against coin, pledges on works that are gone (521 loans, 23,517 pounds), firms without works, groups with nobody (86). trade/src/check.rs passes over dead houses by name.

**Cause.** The check was written against coin from nowhere (its own comment tells of an earlier version) and has not grown with the promises.

**In main.** books/src/check.rs was not compared with main; the parts I read follow the same pattern.

**Next.** A yearly 'what never ends' list in iso-run and in the tests: parties gone for more than a year with purses, claims or bills, promises missed more than 24 times, last days more than 50 years away, leased ground above farmed ground. As warnings, not as a stop.

## sums-hold: After 104 years the great sums still agree between books, board and record, and hardly a value is impossible in itself.
(works_well, severity 4, cause proven; known: design page 2 and books/src/lib.rs promise it)

**Evidence.** health_sums.py, health_figs.py, health_board.py, health_projects.py, health_sites.py. Last day against the record of May 1854: people 2,843,353 and 2,841,981; metal coin 40.52 and 40.50 million pounds; savings 25.9 and 26.4 million; bank loans 14.1 and 14.4 million; loans and bills 33.4 and 33.5 million; works' hands 30,804 and 30,426. No NaN or infinity in the 280 figures, no purse below nothing, no living group in a town that is gone, no works alive of a firm that is gone, one site of 13,271 held by a works that is gone, no loan rate above 1. Projects do not stand still for decades: of 1,158 stopped ones half are under 2.5 years old, 20 older than ten years, none older than 19.5.

**Cause.** One door for all coin and goods (books/src/act.rs), whole numbers, and the check of purse by purse and good by good each month.

**In main.** act.rs is identical in main.

**Next.** Keep it, and put new rules through the same door.

- SHE SAID: A lot of silver is shipped about in the first years as coin comes into circulation. -> partly: Coin did come in then: from 2.0 million pounds at the end of 1750 to 31.6 million by 1758 and some 40.7 million by 1790 (money_base). Whether it was shipped I did not look at. What she could not see is that it does not all stay in circulation: by June 1854 9.0 million of it lies with merchant houses that ended long ago.
- SHE SAID: The bank rates were quite stable and reasonable, or converging. -> partly: The loans in the books of June 1854 bear sound rates: median 8.3 in 100, 99 of 100 below 16.5, none above 25. But of 153 banks and attorneys only 8 banks have open doors, 71 are shut and 74 are attorneys, and thousands of loans never have to be paid back because they are prolonged without end.
- SHE SAID: Many works stood far under capacity and were not cleared away. -> partly: Works are cleared: 54,237 of the 70,492 ever built are gone. What is never cleared is what stands behind them: 6,098 firms without any works and 39,076 merchant houses that have ended. Why the works that stand are so little used is another side's question.
- SHE SAID: Each year took very many seconds. -> right: A day takes 1.6 seconds on this machine, about ten minutes a year. Some 16 to 19 in 100 of that goes to walking through 973,146 splintered farm leases, and a large part of memory and of the 10 gigabyte save to parties that are no more.
- SHE SAID: Population was growing. -> right: Board and record agree: 651,000 in 1750 and 2.84 million in June 1854.
## Oddities
- 86 living household groups have nobody in them, with 29 pounds in all (state last, board/groups).
- 521 loans (23,517 pounds) are pledged on works that are gone, for example loan 2216463 on works 49874.
- 5,298 loans (1.18 million pounds) stand on projects that were given up, the oldest 75 years, none marked as missed for half of them.
- A plant in town 17 (project 40527) has been rising for 85 years and is 98.9 in 100 done; 282 stopped projects are more than 95 in 100 done and have cost 364,000 pounds.
- Project 8592, a way finished in the 1750s, has 228,000 pounds in savings.
- 1,827 works that are not gone have size 0, 6 of them 'Running'; 1,330 of these are still rising.
- 1,056 sites carry more than one works, site 11611 ten of them.
- 'on_trust' in the record shows 4.7 million pounds for May 1854 where the books have 14.9: it leaves out the bills of dead houses, while 'debt_all' (33.5 million) contains them.
- Prices for single wares reach 28.7 million pounds (silk cloth, Cloverwood 1765) and 17.4 million (horses, Hildhaven 1784); whether anybody ever paid such a price was not followed.
- Demand for glue in 1824 is 61 billion measures a year, 23 billion of it in Darkmoor; likely a bid at a price of nearly nothing.
- 'Works beside their promise' (heard_hope) falls to minus 18 times the price in Almondton in 1840, and works 49911 there 'earns' minus 59 million pounds in 1839.
- school_places is nought in every year, rate_rail and want_met have no values at all, students are 8 in 1750 and then none.
- Shut banks: 71 of 153, 38 with own capital below nothing, together minus 1.58 million pounds.
- 1,009 building projects, finished or not, still owe 21,585 pounds of wages (job rows with no hours).