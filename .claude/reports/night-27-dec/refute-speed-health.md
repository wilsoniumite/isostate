# refute: speed+health

## three-seconds-needs-design: fact holds with corrections, cause likely, severity 4
I timed old and trimmed programs myself, twice each in alternating order (last.world, 7 days, 1 thread). Work a day was 12.5 and 15.5 s for the old program and 6.9 and 7.6 s for the trimmed one. Both my runs and theirs were made while all 48 threads were busy, which slows each thread. Their own quieter run (speed/last-t1-fine.txt) has the old program at 8.3 s a day, not 12.2. The markets-held step is 111 thousandths of a second a day there, not 169, so some 41 s of work a year and not 62. On a quiet computer the gap to 3 seconds on 8 cores is therefore a factor of roughly 70 to 110, not 100 to 150. The conclusion stands: the held markets alone cost more than the 24 s of work that 3 seconds allow. That the reason is the number of things, not how often each is done, was reasoned and not measured. The hope of 20 to 40 s a year from steps 1 to 4 is a guess.

## ended-houses-keep-a-fifth-of-the-coin: fact holds with corrections, cause proven, severity 5
The recount agrees: 39,076 ended houses with open purses hold £8.98m of coin and owe £10.39m. I read clear(), end(), settle() and pay(): a debt is paid only from its own purse and from savings that belong to that purse. Two corrections. (1) The example is told wrongly. House 25655 ended in July 1834, but at the end of 1843 it had £9 of coin and £77,093 of savings at bank 15, which had £14,354 in its till and owed its savers £1.01m. The coin came later; that bank was gone by April 1851. The 30,348 houses that ended before 1844 had £4.4m of coin and £8.1m of savings then, and £7.5m and £2.7m now. So a good part of the rise in idle merchants' coin after 1843 is failing banks paying out, not new deaths. (2) Ended houses own £12.9m in all, since £3.88m more lies in savings (£2.97m of it at shut banks). I paid all their debts on paper from their own coin, round after round. With coin alone £2.93m goes to living creditors, £6.05m to their owners, and £0.4m stays unpaid. With savings it is £3.05m, £9.8m and £0.01m. £7.3m of the £10.4m is owed by one dead house to another and cancels out. So the main losers are the owners, who are living families, not the creditors.

## ten-cuts-halve-a-late-day: fact holds with corrections, cause proven, severity 4
Four runs of my own, all with the mark 3d54798ae8049665. By the clock 87.6 against 48.4 s, and 109.0 against 53.2 s, for 7 days on one thread. By processor time, less some 30 s for loading, the gain is about 1.7 times. So a late day costs between 1.7 and 2 times less. The single steps repeat: founders 3,205 to 1,163 thousandths a day, houses 2,071 to 740, hearing of leases 729 to 40, village pits 429 to 118, half-built houses 274 to 0, banks hearing 275 to 79, loads gathered 168 to under 1. The absolute figures in their table come from a full computer and are about 1.5 times too high. A whole year and other planets are still untested, as they say themselves.

## founders-walk-every-rubbish-heap: fact holds with corrections, cause proven, severity 4
I read mine.rs lodes_of and prospect.rs ways_to: it walks all beds, twice for each good and place. The step is 26 in 100 of the day's work in my runs too. Corrections: 164,469 of the 187,430 beds are heaps, 88 in 100 and not four in five. 99,289 of these heaps have less than a tonne left, so more than half of all beds are empty heaps that never leave the list. Only 22,961 beds are natural. Also, setting 15,500 looks a year against a net growth of 24 to 203 works misleads. In 1853 578 works were opened and 1,402 closed, so about 4 looks in 100 end in an opened works. That is few, but not nothing.

## oldest-news-worked-out-each-time: fact holds, cause proven, severity 3
I read Hearing::oldest(): it goes through every ear of every town at each call. In my own runs merchant houses fall from 2,071 to 740 thousandths a day and the cost step from 486 to 184. The mark is unchanged.

## farm-leases-only-grow: fact holds with corrections, cause proven, severity 4
974,763 leases is right, for 25,574 pairs, the largest with 4,502. 343,447 leases bring less than a penny a month, not 290,727; the median is 6.7 pence. The top tenth brings 86 in 100 of the rent. The early growth was slow: iso-run coin on the relived worlds shows some 8,000 leases at the start of 1760, against 736,028 at the end of 1843. The median lease is 8 years old. The trial by the health side joined 937,423 of them and left 41,894, which answers the open question here of how many tracts a pair has. The cause was only read here but is proven by that trial.

## the-dead-keep-their-purses: fact holds, cause proven, severity 3
Recounted the same: 737,883 purses of 211,865 groups that are gone, and 435,594 of 39,076 ended houses. I add that 210,280 of the 211,865 now have no goods, no coin and no claim left, so nothing stands in the way today and one repeated request would close them. The health side's trial shows what refused them on the day: crumbs of milk and meat.

## holes-left-are-kept-for-ever: fact holds, cause proven, severity 2
works/commons.json has 195,636 entries, 189,291 of them left, over 151 towns of which only 76 still stand. I read places_of() and dug_by_hand(): both search the whole list. My runs: 429 to 118 thousandths a day. It is one of the ten cuts and small by itself.

## half-built-and-hurts: fact holds, cause proven, severity 2
I read ruins.rs there(), a search through all heaps for each ruin, and on_trust.rs remember(), a sweep of the list for each call. My runs: 274 to 0 and 275 to 79 thousandths a day. In a quieter run the old figures are 184 and 225. Real, but some 4 in 100 of the day together.

## loads-inserted-one-by-one: fact holds, cause proven, severity 1
I read is_sent(): a sorted insert for each load. In my runs the gathering step in trade falls from 168 thousandths a day to below what the stopwatch prints.

## too-many-small-agents: fact holds with corrections, cause doubtful, severity 3
The counts are right: 3,226 houses, 336,323 shelves, 13,899 works busy under a tenth. But that half of the houses gained nothing is mostly youth. 1,020 houses are younger than one year and 1,862 of the 3,226 younger than two, before which the rule does not judge them (TRIED_YEARS, 2 years). Of those older than five years only 18 in 100 gain nothing. In 1853 1,117 houses were begun and 1,062 ended. So merchants that gain nothing do end, fast; the trouble is that a third of the trade is founded anew every year. For merchants the suggested cause, that idle ones do not end, is wrong. For works I did not check it.

## memory-and-save: fact holds with corrections, cause likely, severity 3
From the logs: a kept year is 210.1 MB at the end of 1752 and 1,486.9 MB in 1854; memory at the most is 2.6 GB in 1753 and 10.5 to 10.9 GB in 1854; on disc 34 MB for 1749 and 690 MB for 1843. Closing the dead does little by itself. In the health side's trial, 212,000 groups closed and 937,000 leases joined brought a year only from 1,487 to 1,411 MB, because closed rows stay in their lists. The guess of half needs the places to be used again, not only the closing.

## what-only-one-thread-can-do: fact holds, cause likely, severity 3
Their 24-thread printout with the cuts has 10.24 s for 7 days, of which acting is 4.65 s, so 0.66 of 1.46 s a day (their 1.32 leaves out the keeping of the year). I read the figures only, on a computer that was full, so the exact share is weak. The cause was read in code and not tried.

## same-to-the-last-bit: fact holds, cause proven, severity 4
Four runs of mine with two programs give the same mark. A second and stronger test: the game lived again from its first evening by a newly built program stands on 1 January 1760 with 754,967 people, exactly what the record of the played game says for the end of 1759. again/live.log prints 754,945 only because it counts people another way, as the 1843 state shows too (2,589,667 against 2,589,696).

## people-and-markets-scale-well: fact holds with corrections, cause likely, severity 2
True for families (181 to 434 thousandths a day for 4.2 times the people), for markets while they are held (50 to 168) and for builders' plans. Not true for the market step as a whole, which goes from 97 to 595 thousandths, 6.1 times, and still 5.3 times with the cuts. The surplus is in who trusts whom, desks and loan papers. The title should say markets while held.

## dead-houses-hold-coin: fact holds with corrections, cause proven, severity 5
The same fault as ended-houses-keep-a-fifth-of-the-coin, and the figures agree by both routes. The same correction applies to house 25655: until at least the end of 1843 its £77,093 lay as savings in a bank that could not pay, and only later as coin. On the trial: 3,545 houses closed in 35 days is only 9 in 100 of the dead, since each is asked once in 30 days and only the first link of each chain was freed. In the run without the repair 14,108 requests were refused with no coin at all, only because somebody still owed the house. By my reckoning three or four monthly rounds would settle nearly all. If savings are paid out, only 292 dead houses are still owed something; if they stay locked in shut banks, 12,451. 80 in 100 of what dead houses owe (£8.25m) is owed to other merchants, which 0.17.1 no longer allows, so the fault should be smaller there. That is not measured.

## living-with-old-bills: fact holds with corrections, cause proven, severity 2
The counts are exact: 481,239 bills, £9.71m, median age 22.8 years, most missed 417 times, which fits one request every 91 days since 1750. But it is not a separate fault of the judge. Of the bills that living houses owe only 135, worth £916, have been missed more than 12 times. The endless ones are practically all debts of ended houses. So this is an effect of dead-houses-hold-coin and goes with it. An end to the giving of time would still be sound.

## land-let-twice: fact holds, cause proven, severity 5
A physical check of my own: in 1854 leases cover more than the whole district of the town, wild land and all, in 20 of 76 towns (Stenforce 2.9 times, Stenhurst 2.7, Lianalinn 2.5), and in 18 of 74 at the end of 1843. In sum 7.15m hectares are leased, 3.29m farmed and 2.85m meant to be let. Rent asked is £29.7m a year where the let ground leaves £15.4m; in towns that let more than three times over, 6.5 times what it leaves. The rule is big enough: the trial's 10,215 hectares a month would add 123,000 a year, while the real excess grew by some 60,000 a year from 1843 to 1854, so part is measured away again. It is not her laws: OPEN.md saw it on planet 7. It grew late here. In sum 0.78 of the farmed land was let at the start of 1760 and 2.0 times at the end of 1843. A check of the sum would not have found it early, but one by town would (Oldwaters 1.40 at the start of 1755, 5 of 32 towns above one in 1760). Towns that let more than three times over have a real wage of 0.56 against 1.17 where the ratio is below 1.5 (1853), but no more hunger (2.7 against 3.1 in 100). What follows for the people is therefore not shown.

## lease-splinters-cost-time: fact holds with corrections, cause proven, severity 3
The number is right. The sixth of every day is the clock's time on many threads for everything the fields hear (6.3 of 32.6 s in 20 days on 24 threads), because that runs on one thread while the others wait. Measured as work it is 6 in 100 (729 of 12,505 thousandths in my run). The cut of the speed side removes nearly all of it (to 40) without joining a single lease. So for speed the lists need only be sorted once an evening; joining the leases is worth it for memory and for clean books.

## arrears-never-end: fact holds with corrections, cause likely, severity 4
I get £57.9m behind on leases, £32.4m of it from families to farms on 845 of 4,554 leases, with 0.8m of wages beside it. Yearly output is some £131m (1853). Corrections: group 386232 is in Cedarfield, not Cypresshurst. The 100 largest leases hold 89 in 100 of what families owe, so it is a matter of few places. The part not followed can be said: £21.6m of the £32.4m stands in 24 towns begun in 1840 or later, on leases mostly written in 1844 to 1852. Cedarfield began in 1844 with prices 24 times the region's; Cypresshurst's tracts bore an unweighted mean rent of £8,245 a hectare in 1850 and £12,215 in 1851. The rent was written at such a moment and later lowered, but what had piled up stayed. That no rule writes off a family's old farm rent I read myself in owners.rs and held.rs; the famine-price origin is likely, not proven for every town.

## groups-never-closed: fact holds, cause proven, severity 3
Their log has 456 groups closed and 251 refused in 35 days, the ones I read all for crumbs of goods. My count of what still stands in the way in June 1854: goods in 1,554 of the 211,865 open dead groups, coin in 39, claims in 2, nothing in 210,280. The crumbs have spoiled since and nobody asks again. passing.rs sends one Close and forgets it.

## purses-everywhere: fact holds, cause likely, severity 2
119,348 purses of 5,730 living groups, 109,088 of them under a penny; 472,169 open purses of merchants, dead and living. open_purse() makes one wherever it is asked and nothing gives it back. What it costs in time was not measured by anybody.

## names-of-the-dead: fact holds, cause proven, severity 2
My own count over books/trust.json: 13,601,967 pairs, both gone 6.11m, seller gone 3.55m, buyer gone 1.81m, both alive 2.13m. trust.forget() is called only in close(), which never succeeds for the dead. Purely an effect of the two closing faults. No cost in time was shown, so I put it lower.

## loans-without-end: fact holds with corrections, cause proven, severity 3
5,348 loans due after 1900 (£2.05m) and 1,190 after 2100 (£0.91m), 10,819 prolonged more than five times (£2.68m of the £18.4m lent), the latest in 5365: all confirmed. I read judge(): it takes the later of today and the old last day, against its own comment. alter() writes the day of agreement anew, so the times counted this way are a lower bound. Most of it (£1.88m) is families owing banks. The median rate of 8.3 in 100 is right, but weighed by pounds it is 11.2 in 100.

## firms-without-works: fact holds, cause likely, severity 2
6,098 firms, 3,029 waiting for bills, 2,994 of these for dead houses only. They also owe £4.4m of site rent and £0.55m of wages, so freeing the bills will not end all of them. I did not count how many are held up by one reason alone.

## happenings-noise: fact holds, cause likely, severity 2
Same counts: LandSold 847,898, FirmFailed 691,587, ProjectStopped 217,589. FirmFailed jumps from 16,815 in 1851 to 37,728 in 1852 and 25,933 in 1853, so inside the noise the bank crisis can be read. A sum by month should keep that.

## larder-by-nothing: fact holds, cause proven, severity 2
I read stores.rs larder(): food divided by the least need or a thousand millionth, then averaged over heads. In the mended yearly figures the region stands at 12,552 weeks in 1760, 10.2 million in 1843 and 6,260 in 1853, and 1,472 of 5,176 town years are above two years. No conclusion about bread at home can be drawn from this measure in any year.

## check-misses: fact holds, cause likely, severity 3
I read books/src/check.rs whole: sums of coin, notes and goods, nothing below nought, promises on open purses, arrears not above the debt. Nothing on age, on dead owners or on hectares. The most useful check is by town, leased hectares against farmed hectares. It would have spoken in 1755; the sum over the region would have been quiet in 1760.

## sums-hold: fact holds, cause proven, severity 4
By another state: the board of 1843 has 2,589,696 people and the record the same number. Merchants' purses, purse counts and the £41.5m of coin in all purses agree with both sides. In January 1760 of the relived game the books balance as well.

## MISSED BY BOTH (severity 4): Families lose by the dead houses more than creditors do: two thirds of the locked wealth is owed to the owners.
I let every dead house pay its debts from its own means, round after round, on the books of 16 June 1854. Of £12.86m (£8.98m coin and £3.88m savings) £3.05m goes to living creditors and £9.81m to the owners; by coin alone £2.93m and £6.05m. 39,073 of the 39,339 dead houses have an owner in the books, 51,799 shares held by families, none of whom are gone. For comparison, all families together have £5.8m of coin in their purses. Script D:/WS/isostate-work/scratch/hot-lands/py/skeptic_speed_06.py and skeptic_speed_14.py.

## MISSED BY BOTH (severity 4): Old rent arrears take every pound a tenant has on each rent day.
books/src/due.rs, falls_due(): what is due on a lease is everything behind plus the new rent, and rent ranks before lenders. In June 1854 538,756 people, 19 in 100 of the country, live in groups that owe their town's farms more than a year of rent (231,413 in 1843). They have £1.01 of coin a head and other tenants £1.87. In 48 of the 60 towns that have both kinds they are the poorer ones. They are not hungrier: only in 2 of 60 towns more, in 36 less. So this binds families and keeps them from buying and saving, but it is not a cause of the hunger. Scripts skeptic_speed_15.py and skeptic_speed_24.py in the same folder.

## MISSED BY BOTH (severity 3): The great arrears are made in new towns, where first rents are written at famine prices.
24 towns begun in 1840 or later hold £21.6m of the £32.4m that families owe the farms. Cedarfield (begun 1844, price level 24 times the region's in its first year, 18 in the second, people falling from 49,942 in 1844 to 18,603 in 1847) alone has £4.3m on 45 leases, all written in April 1844. held.rs, rents(), writes a first lease at what the ground leaves at that day's prices. Cypresshurst, Thymeley, Honeyworth and Ashgorge follow, but their first price levels were only 0.6 to 2 times the region's, so there the rent peaks of single tracts (up to £6.8m a hectare in Cypresshurst in 1851) matter more. How a tract comes to such a rent was not followed.

## MISSED BY BOTH (severity 3): A third of all merchant houses is founded anew every year and a third ends.
Begun and ended: 223 and 221 in 1760, 524 and 498 in 1820, 746 and 778 in 1840, 1,117 and 1,062 in 1853, with 3,226 standing in June 1854. 1,862 of those are younger than two years. 81 in 100 of those in their first year are below what a family needs to live. 42,565 houses in 104 years for a country that needs some 3,000. The note in trade/src/given.rs itself names shops of 1946 to 1954 of which half were gone after two years, so high losses are life-like, but the number of beginners should fall when beginners fail. Script skeptic_speed_16.py.

## MISSED BY BOTH (severity 2): More than half of all beds in the country are used-up rubbish heaps that nobody takes off the list.
land.beds of June 1854: 187,430 beds, 164,469 of them heaps, 99,289 of these with less than a tonne left; natural beds 22,961, nearly all still with ore. Founders, villages looking for a pit and the hearing of beds all go through this list. Script skeptic_speed_25.py.

## MISSED BY BOTH (severity 2): All timings of this review were made on a computer that was completely full, so absolute seconds are about half as high again as they should be.
My four runs had 47 of 48 threads taken by others and gave the old program 12.5 and 15.5 s of work a day, a spread of a quarter for the same program. The speed side's own earlier run gave 8.3 s. Ratios between programs run one after the other are good to about a fifth. A quiet measuring hour is needed before any aim in seconds is written down.

## Connections
- The two reports overlap in three faults and agree in the figures. Ended houses with their coin, dead groups with open purses, and farm leases that multiply are each one finding, not two, and should be mended once.
- One cause and a chain of effects: a house that ends sweeps its coin into one purse and cannot pay from it. From this follow the old bills missed up to 417 times, some 435,600 open purses, most of the 13.6 million remembered pairs, 2,994 firms without works that never end, and a good part of the trade part's own list. living-with-old-bills and names-of-the-dead are effects, and firms-without-works is one in part. Only the dead groups need a mend of their own: ask again until the books say yes.
- Banks and dead houses hang together, which neither side saw. In 1843 dead houses were great savers, with some £8.1m of about £52m to £59m of deposits, in banks that called themselves open and could not have paid. When banks failed and paid out between 1844 and 1854, that wealth became idle coin in dead purses. So the rise of idle coin of merchants from £4.0m in 1840 to £8.6m in 1853 is partly the bank crisis seen from the other side.
- Double letting and splinters come from the same act: every trade in ground writes a new lease and takes only from one old one. Mending only the count (joining leases) leaves the false hectares, and mending only the hectares leaves many leases. The order should be: first let all old leases give way and measure poor towns too, then join.
- The poor farm purse and the double letting feed each other. The yearly measuring runs only when the purse is full, and a town that lets three times over is asked for 6.5 times what its ground leaves, so its purse is never full. The rank correlation of the ratio with coin per farmed hectare is -0.63 in both 1843 and 1854.
- An apparent contradiction about leases is only two ways of counting: a sixth to a fifth of the clock's time on many threads (health) is 6 in 100 of the work (speed). Both are right. The step runs alone while the other threads wait.
- The speed side asks for idle merchants to end, while the figures say they end very fast: 1,117 begun and 1,062 ended in 1853 with 3,226 standing. This turnover is what fills every list with the dead, so it is a cause of the memory and part of the slowness, and the closing faults only make it permanent.
- The ten cuts and the clearing of the dead do different things. The cuts give nearly all of the time. Clearing gives memory and disc only when closed rows can be used again: the trial that closed 212,000 groups saved 5 in 100 of a kept year and was no faster.
- Her edits decide none of these faults. Fencing the commons (day 359) raises the share of ground that is let and so gives the double letting more to work on, but the rule fails on other planets without her laws. In 0.17.1 merchants no longer sell to one another, which should remove most new bills between houses (80 in 100 of what dead houses owe), so the size of the coin fault must be measured there again before its effect on prices is promised.