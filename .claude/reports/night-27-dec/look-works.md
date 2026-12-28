# look: works

## The story

On the evening before the first day there were 1,442 works, all but four of them rows of small shops, and they used 24 to 30 in 100 of what they could make from 1750 to 1755. Between 1756 and 1770 coin grew from about 10 to 39 million pounds, prices rose several times over, and founders built far ahead of what anybody bought: 1,576 openings of large works were told in the 1750s and 3,809 in the 1760s, while the hands in all works stayed near 8,000 to 10,000. By 1770 used capacity had fallen to 5 in 100, and it never rose above 11 in 100 again. From then on the picture is steady as a share and grows as a heap: works of all kinds go from 4,647 in 1770 to 8,077 in 1800, 13,022 in 1830 and 15,107 in 1853, and used capacity stays between 6 and 11 in 100. In all 37,630 large works (planned for 20 hands or more) were begun. 16,202 of them (43 in 100) ended without ever opening, 7,851 opened and are gone, 12,585 stand and 992 are still rising. A large works that opens is nearly always slack from its first month: 47,949 of 52,816 openings were followed by the news "runs slack" about half a year later, and in 73 of 100 works that ever opened no single year reached 35 in 100 of capacity. They do close, 79,627 times in 105 years, mostly for want of stuff (26,911), because nobody took over a failed firm (14,175), for the rent of the ground (12,158) or for want of coin (11,173). But nothing is cleared, because a buyer comes: 95 in 100 closings are followed by a sale, half of them within two months, and the new owner closes again after about three years. On the last day 1,511 large works run, 7,479 are slack, 2,476 are closed and 1,119 are ruins. Together they could employ about 204,000 people and do the work of 15,000. The few that find buyers do very well: 576 large works more than half busy hold 7,967 hands and earn 537,000 pounds a year on plant worth 728,000. In the shadow of all this about 55 works given up between 1755 and 1848 were never struck off, and they hold 3.0 million pounds of coin to this day.

## founders-count-buyers-who-do-not-come: Founders judge price and cost about right and are wrong by a factor of forty about how much they will sell, and this fills the country with idle works.
(fault, severity 5, cause read_in_code; known: ROADMAP.md G8 ('Founders' sums are a dream') and OPEN.md in the part on what is heard of works, point (e) ('The founders' sums are the thing to mend', 14 pounds of promised takings for each pound of outlay). New is that price and cost are right and only the amount is wrong.)

**Evidence.** The founder's own promise against what came of it, for the 3,590 standing large works that were founded or refitted since 1844 and have had at least a year (IDLE_13.py, table ventures of state last): promised sales 106.2 million pounds a year, real sales 2.67 million; promised gain 56.4 million a year, kept 0.06 million; outlay 16.5 million. The output of the whole region in 1853 is 116 million. Price and cost come true: the price today is 1.01 times what they expected to have left and a run costs 1.12 times their full cost (medians, 3,934 works, IDLE_15.py). The amount does not: the median works sells 1.4 in 100 of what was promised. Those founded since 1844 that still exist planned together 1.3 times all the clothes the region uses, 40 times the canned food, 24 times the preserved meat and 15 times the lamp oil (IDLE_37.py). It is not optimism: the median hope is 0.95 of the sums, and only 4 in 100 were founded against their sums. When a new works opened after 1844, the median town already had 16 large works of the same trade, and 7 in 100 had none (IDLE_29.py).

**Cause.** The sum of crates/works/src/prospect.rs (at_size, weighed) sells a full plant at 85 in 100 of capacity as long as Buyers::room and Buyers::left in demand.rs find room at a lower price (the median plan is 0.79 of today's price). That room is far too large for the reasons in the next two findings, and each founder after him sees nearly the same room again once the last works has opened and stands idle.

**In main.** Yes. crates/works/src in main 0.17.1 differs from 0.17.0 only in unmade.rs and ventures.rs, as-many-as-eat only in usual.rs beside these. Compared with diff -rq.

**Next.** Build true_sums around the amount: a founder should expect the share of the trade that the last newcomers in that town really won, and see how full the plants of his trade there are, before he weighs price and cost.

## idle-rivals-are-invisible: A founder counts an idle works as hardly any rival, so four fifths of all the idle capacity does not frighten anybody away.
(fault, severity 5, cause read_in_code; known: new. OPEN.md says that founders do not ask whether stuff is to be had, not that idle rivals drop out of the sum.)

**Evidence.** All plants that stand could make goods worth 40.1 million pounds a month at the prices of their towns in 1853. A founder's way of counting makes that 7.1 million; they really make 1.0 million; 4.2 million are sold there (IDLE_11.py). In 1,008 of 2,160 pairs of town and good where capacity is more than twice what is sold, the founder still sees a shortage. I rebuilt his count of room from the last day's board for his own town (IDLE_18.py, IDLE_18b.py). For clothes at a price a fifth below today's he sees room for 649,000 pounds a month. It would be 373,000 if every standing plant counted, 244,000 if homes and merchants did not give way, and 133,000 with both. The large works that make clothes sell 226,000. Over all goods at a tenth below today's price the room falls from 503,000 to 225,000 and to 128,000 with both.

**Cause.** demand.rs:573 multiplies a rival's capacity by l.able. That is runs done divided by runs wished (week.rs:370), so it is measured on the few runs an idle works still wishes. The comment in memory.rs says whoever stands idle for want of buyers is able to make all he can. In fact the 5,945 slack plants that wish little for want of buyers have a median able of 0.19, because they keep few hands and little stuff. Beside it demand.rs:189 lets everything made at home or brought by merchants shrink with the third power of the price (OTHERS_BEND = 3, a guess in given.rs). Large works made 290,000 of 1.62 million clothes in 1853, so most of the room comes from that guess. A trial on the last world with OTHERS_BEND 0.25 founded, bought or refitted 149 large works in 40 days against 179 (one kind of luck, two runs), so this guess is a part of it and not the whole.

**In main.** Yes, demand.rs is the same file in main and in as-many-as-eat.

**Next.** Separate the two meanings of able: what a rival could not do for want of stuff or coin, and what he did not do because nobody asked. An idle plant with stuff to be had is a full rival at the cost of a run. What homes and merchants give up should be read from what happened when earlier works opened, not from a fixed power.

## dead-works-hoard-coin: Works whose building was given up can stay 'rising' for ever, and 55 of them hold 3.0 million pounds of coin and 2.1 million on deposit.
(fault, severity 4, cause read_in_code; known: new, nothing found in OPEN.md, ROADMAP.md or the reports)

**Evidence.** In state last 55 works (54 large) are Rising for over 200 days with nothing under way. Every entry still in their list of coming plants has no building, and in 54 of 55 it is a side step and not the main plant: charcoal for an ironworks, meat for a curing house, oil for a lamp oil works (IDLE_35.py). They were founded between 1755 and 1848. Haycliffe in Whitebank (id 12199, ironworks, founded 19 December 1776) has 673,838 pounds in its purse, Presfield in Eelhurst (8866, 1767) 570,453, Norfield in Oldwaters (7524, 1764) 394,219. Together that is 7 in 100 of the 41.5 million pounds in all purses and 41 in 100 of the coin in works. In 1843 the same works had 0.08 million in their purses and 3.33 million in banks, about a tenth of all deposits that banks owed to others than banks, and 40 to 69 in 100 of the deposits of six banks (IDLE_36.py). The hoards grew by interest for up to a century: one bank alone owed Haycliffe 407,000 pounds in 1843.

**Cause.** crates/works/src/hear.rs:483-507, given_up. When the main building is given up before there is ground, line 491 clears w.later, but the entry that begin.rs (start, the loop over inside) put into w.coming for each side step stays, with no building and nobody who will ever call one. So coming is never empty, the last line never folds the works, its coin never goes back to the backers, and year::look returns at once for a works that does not stand.

**In main.** Yes. hear.rs and begin.rs are the same in main and in as-many-as-eat.

**Next.** When the main plant is given up, drop the coming entries of the steps that were to share its ground, then fold. Those who look at banks and coin should know of it: these dead works were among the largest depositors, and their coin counts as coin of works (10.6 million in the record for 1853).

## no-end-for-idleness: No rule lets a large works close because it is idle, only because a run would not pay or it cannot pay for one.
(missing, severity 4, cause proven; known: Partly: OPEN.md on later centuries says two thirds of large works stand idle; the missing rule is new.)

**Evidence.** Of the 8,901 large works that ran or were slack on the last day, 1,387 had not used 2 in 100 of their capacity in any of the last ten years, and 740 not in the last twenty (IDLE_27.py). Of those 1,387 the counter that leads to closing stands at nought for 65 in 100 and under its limit of 40 for 94 in 100. They keep plant worth 1.86 million pounds that earns 1.4 in 100 a year. 526 of them are sugar works (IDLE_38.py). Of all slack plants, 62 in 100 by capacity wish to make little because few buy, though a run would bring 1.31 times its cost; 13 in 100 are held up because a run does not pay, 3 by coin, 4 by stuff, 5 by hands or other things (IDLE_09.py).

**Cause.** week.rs:372 counts a poor week only when a run brings less than it costs, or when a works that wishes to make something can make nothing and has not the coin for it, and takes four off in any other week. A works without buyers or without cane, but with a good price on the board and some coin, is never poor. The rule 'too many for the custom there is' (year.rs:97-107, IDLE_MANY) is asked only of rows of small shops. Large works also end by death of the owner (1 in 100 a year, GIVES_UP_LARGE), by ground rent and by unpaid debts. No yearly look asks whether the plant brings what its scrap and its coin would bring elsewhere.

**In main.** Yes, year.rs and week.rs are the same in main and in as-many-as-eat.

**Next.** Once a year the owner compares what the works leaves over, with its wear and the waiting for the coin in it, with what it would fetch as it stands or taken apart. If it leaves less, he sells or takes it down. The comparison needs no limit of its own.

## the-merry-go-round: Works are recycled all the time, but into the same mistake: 72,172 sales in 105 years, and the buyer never asks how it went for the last owner.
(missing, severity 4, cause read_in_code; known: new)

**Evidence.** Of 75,332 closings followed by another event 71,819 are followed by a sale, after 0.17 years at the median (IDLE_19.py). 37,207 sales take only the old walls for another trade, 34,965 go on with the same or as homes. A works sold whole closes again after 2.8 years at the median. Prices are low: 270 to 905 pounds at the median, 250 to 400 since 1840. In the 1840s there were 662 openings, 1,350 closings and 1,176 sales of large works a year (IDLE_19.py and last check). Only 1,101 ruins were cleared in 105 years, nearly all after 1790, because the price asked for a closed works falls by four tenths a year and somebody buys it before the 25 years are over.

**Cause.** prospect.rs weigh_old and refit.rs weigh reckon an old works like a new one, from prices and the same room among buyers. Neither reads the works' own accounts, its counter of poor weeks, why it closed or how often. The walls and their low price only make the same wrong sum cheaper, and with a new owner the works begins with clean books (ending.rs failed, year.rs warm set poor to 0).

**In main.** Yes, prospect.rs, refit.rs, year.rs and ending.rs are the same.

**Next.** A buyer looks into the books of the works: what it sold in its best and last year and why it closed. That is the cheapest true piece of news about the custom of a place, and he should weigh it more than the board.

## glut-without-a-fall-in-price: In a glut makers keep asking the full cost with plant and a margin, and whoever is cheaper sells no more, so nobody is driven out and the price never warns a founder.
(fault, severity 4, cause suspected; known: new for the glut; market_day.rs itself notes the idle oil mill that asked twenty pounds for what cost it nine)

**Evidence.** Slack large works ask 1.26 times the cost of a run at the median and 1.10 times their full cost with plant and margin; clothes works 1.21 and 1.05 (IDLE_25.py). Clothes works 10 to 20 in 100 cheaper than the middle of their town sell 0.9 a week at the median, those at the middle 1.5 and those 3 to 10 in 100 dearer 0.9 (IDLE_26.py, 4,813 works in towns with eight and more). In Hollowferry 370 clothes works share the trade while they could make more than three times as much. Sugar works could make 49 times what the region uses and still ask 2.28 times the cost of a run.

**Cause.** market_day.rs:174 and 196 bring an idle maker's price down to 'fair', the full cost with the plant at 85 in 100 use plus margin, and only a heap on the shelf brings it lower. An idle works makes no more than it sells, so it has no heap. That the cheaper door wins no more custom is seen in the figures; I did not read how buyers choose a door.

**In main.** market_day.rs is the same in main. crates/market has changed (merchants no longer sell to one another), and I have not measured with it.

**Next.** Find out in crates/market why a door a tenth cheaper wins no more custom. If buyers went where it is cheapest, the best works would fill up and the others would have to close, which would also make the price an honest warning.

## nobody-counts-the-cane: A founder does not ask whether others already compete for the same stuff, so 741 sugar works stand on the cane and beet of a few.
(fault, severity 3, cause read_in_code; known: OPEN.md point (e): 'A founder asks what the cloth costs and never whether there is any more of it to be had'; ROADMAP.md row 65, point 3. New are the two holes in the check and the share.)

**Evidence.** On the last day 29 in 100 of the capacity of slack plants can feed less than a tenth of what it wishes to make. 747 sugar works stood in 1843 and 741 on the last day, using 1 in 100 of their capacity, with 1.1 to 1.5 million pounds of plant and 0.69 million pounds of coin (IDLE_03.py, IDLE_12.py, IDLE_29.py). They lack cane (315) or beet (163) and could make 139,000 tonnes a year where 2,800 are used. Fruit, vegetables, hides, cotton cloth and woollen cloth are lacked in the same way: 855 clothes plants name cotton cloth. It is June, so harvest goods look worse than over the year, but the yearly means of 1853 are as low.

**Cause.** prospect.rs:622: whoever finds a stuff for sale goes ahead if as much is sold within reach as he alone needs (is_enough in demand.rs), without counting the works that already want it. And if not enough is sold but no works can make it, because it grows in fields, he goes ahead as well (ways_to is empty). Neither farmers nor makers of the stuff hear of him before he opens.

**In main.** Yes, prospect.rs and demand.rs are the same.

**Next.** Weigh a stuff as he weighs a market: what is to be had, less what the works that stand want of it, at a price that would bring farmers to grow more.

## most-of-the-cost-is-never-finished: Works took 72 in 100 of all pounds spent on building, and more than a third of that went into plants that were given up half built.
(number, severity 4, cause suspected; known: OPEN.md says 'half of what he plans is never finished'; the bill for the whole game is new)

**Evidence.** Every building order of the game (table board.projects, IDLE_21.py): plants for works 186.5 million pounds finished and 110.4 million given up, of 417 million for everything, homes, roads and public buildings included. 39,797 plants were given up, on the median 61 in 100 done. 9,284 large works that never opened had taken 63.8 million pounds and were 82 in 100 done at the median. All investment from 1750 to 1854 was 585 million of 14.5 thousand million of output, so works are about half of investment and 2 in 100 of output. On the last day 5,629 of 10,260 builders raise works, beside 30,804 people who work in works: one builder for every five and a half hands. Sums at prices of the day, so the dear years weigh more. How much timber and iron that was I did not work out.

**Cause.** The plans are begun because of the founders' sums. Why they stop is told by the builders: 51,399 of the stops that were told name goods that were not to be had, 27,166 coin, 28,552 'no longer pays'. What is given up ends mostly because it stood too long.

**In main.** The founding side is unchanged. The building side was not compared.

**Next.** With sums that see the custom, most of these plans would not begin. I would measure this bill again after true_sums and before anything is changed about builders.

## the-smallest-plant-is-small-enough: The smallest plants fit the towns; there are simply too many works, and many are built much larger than the custom.
(works_well, severity 3, cause read_in_code; known: OPEN.md says of the later centuries that the smallest plant could make many times what a town uses; that is not what decides in this game)

**Evidence.** For every town and good with large works I set capacity beside a year's use there and what leaves the town (IDLE_22.py). 52 in 100 of idle capacity lies where one works of the usual size would do and there are many; 23 in 100 where the smallest plant would do and the one built is larger than the use; 9 in 100 where even the smallest plant could make more than the town uses; 16 in 100 where capacity is within twice the use. The least size in the facts is about one hand for a workshop, smithy, brewery or tannery and two to four for a sugar house or glass cone. The steam spinning mill with 17 hands is the large exception. Clothes works are 45 in 100 of all large works, and all of them stand in workshops.

**Cause.** Facts of plants (sizes in builds) reach down far enough. Founders choose the size that fills the room they think they see (prospect.rs weighed), and firms may not found anything under 20 hands (Not::Small in found.rs), which pushes them to large plants.

**In main.** Yes, unchanged

**Next.** Keep the sizes. The rule that a firm founds nothing under 20 hands deserves a second look once founders see the custom.

## making-it-oneself-fails-half-the-time: Founders who plan to make their dearest stuff themselves, one in five, find costs twice what they reckoned, and in half of them the second plant is not there.
(fault, severity 3, cause read_in_code; known: OPEN.md, bold founders: 'Two plants are harder to finish than one')

**Evidence.** Of 5,937 large works founded or refitted from 1844 to 1853, 1,187 were to make one or two things for themselves, with 30 in 100 of all promised sales and 38 in 100 of all promised gain. Of the 569 that stand, a run costs 2.09 times the sum at the median, where it is 1.08 for the others, and in 49 in 100 a plant for another good stands beside the main one (IDLE_37.py). Lamp oil: 3.9 pounds promised, 63.7 today. Preserved meat: 83 and 226.

**Cause.** prospect.rs otherwise and at_size reckon the main plant with stuff at the cost of its own future plant. begin.rs calls builders for that plant only when the ground is staked, and if it is not built the main plant buys at the town's price.

**In main.** Yes, unchanged

**Next.** Count the chance that the second plant is finished in the sum, from what became of such pairs in the country.

## in-use-weighs-wrongly: 'Works in use' counts closed works as if they stood ready, and weighs rows of small shops many times over.
(display, severity 2, cause proven; known: new; .claude/reports/figures.md tells that the weighing took three tries)

**Evidence.** The record says 0.074 for 1853. Rebuilt from the board of the last day it is 0.076, and from the plants themselves, hours by hours, 0.074 of 214,000 full posts, so the size is right (IDLE_23.py, IDLE_39.py). Leaving out plants whose fire is out gives 0.107. On the first day the sizes of the rows of small shops add up to 2,056, but the measure weighs them as 39,128, because it multiplies a row's size, which is already that of all its shops, by the number of shops. So the 0.24 to 0.30 of 1750 to 1755, when nearly all works were such rows, is the least sure part of the curve.

**Cause.** crates/record/src/list/country.rs:172-186: the filter leaves in state Cold, and line 174 takes size times how_many, while page.rs writes the size of the whole line of a small row.

**In main.** Yes, main has the same lines 172 to 186

**Next.** Show working and closed works apart, since 'idle' and 'closed' mean different things to whoever plays, and take size once.

## the-good-works-are-very-good: Works that find their custom keep it for decades, run full and earn a great deal, so the machinery of a works itself is sound.
(works_well, severity 3, cause read_in_code; known: new)

**Evidence.** Of the large works at work on the last day 576 use more than half of their capacity: 315 make clothes, 60 shoes, 28 clocks and watches, 24 yarn, 23 books and newspapers. They hold 7,967 of 29,373 hands and earn 537,000 pounds a year on plant worth 728,000. Selfield, a clock and watch works in Hollowmoor founded in 1779, used 73 in 100 of its capacity on the mean of 72 years. Founders' prices and costs come true at the median (1.01 and 1.12). Works also close for reasons a person would give, and 12,158 closings for ground rent since 1770 show that works leave ground that has become dear.

**Cause.** The weekly making, selling and hiring in week.rs and market_day.rs, and the ground rents of towns

**In main.** Same code in crates/works

**Next.** Keep it. Take the good works as the yardstick when founders' sums are mended: the first test is whether more of them come and fewer of the others.

- SHE SAID: There were lots of works that were not up to capacity and just sitting there on the land. -> right: On the last day 7,479 large works are slack, 2,476 closed and 1,119 ruins, beside 1,511 that run well enough to be called running. All works together use 7 in 100 of what they could make, and I got the same figure in two other ways. In 1853 the median large works used less than 1 in 100 of its capacity.
- SHE SAID: They weren't getting recycled either, which felt strange to me. -> partly: They are bought and sold more than anything else in the game: 72,172 sales in 105 years, 37,207 of them for the walls alone, mostly within two months of closing. What she saw is right all the same, since the new owner stands idle too, only 1,101 ruins were ever cleared, and 1,387 works at work or slack had been nearly idle for ten years or more. About 55 more are dead and were never struck off.
- SHE SAID: For the first few years the economy is adjusting itself, with lots of growing and falling of towns and silver shipped around as coinage comes into circulation. -> partly: I looked only at works. From 1750 to 1755 they were at their fullest, 24 to 30 in 100 of capacity. The idle works came after that, from 1756 to 1770, with the coin and the rising prices.
- SHE SAID: After about 50, 100 years the game did settle. -> partly: The share of capacity in use settled near 6 to 11 in 100 after 1780. The works did not: 5,303 in 1780, 8,077 in 1800, 13,022 in 1830 and 15,107 in 1853, with about 1,350 closings and 1,180 sales of large works a year in the 1840s. A steady share hides constant failure.
- SHE SAID: Making things at home was still the major component, so it didn't feel heavily industrialized. -> right: About 30,800 people of 2.84 million work in works and shops on the last day. Large works made 290,000 of 1.62 million clothes in 1853, and nearly all bread, linen and cloth come from elsewhere.
- SHE SAID: There was a big chunk of wages too. -> cannot tell: Wages paid by works are small beside everything else, but I did not add up all wages of the country.
## Oddities
- Life 1, the works sold 38 times: Melbourne was founded on 24 February 1759 in Hollowmoor for woollen cloth. It closed for want of wool yarn in 1763, and its walls were then a cart shop, sugar works, smithies, a gold works that never got gold, lime kilns, a bakery, drying sheds and more. It was refitted 36 times and closed 38 times. In its best year it used 11 in 100 of its capacity, and now, under Fighurst, it makes clothes with a hundredth of a hand.
- Life 2, the same shop 27 times over: Pemfield in Windheath opened on 17 October 1764 to make clothes. From 1766 to 1808 it closed about every other year, mostly for want of cotton cloth or hides, and was bought back whole within days or weeks by another firm for 1,385 pounds at first and about 730 at the end. From 1814 it is in Stonymoor. In 1854 it cans food and is at last busy, 65 in 100.
- Life 3, a century of waiting: Langman, a sugar works in Orchidford, was founded in December 1753 on an outlay of 731 pounds, opened in March 1755, and its firm failed that July. It has been slack without a break since 10 October 1755. It never used more than 2 in 100 of its capacity in any year, and today it holds 3,081 pounds of coin, earns 2,670 pounds a year on a few tonnes of dear sugar, and wants no more.
- Life 4, a success: Selfield in Hollowmoor was founded by a firm in July 1779 for 2,682 pounds, opened in January 1782 with a promise of 50,700 pounds a year, and grew once, in 1792. It used 78 to 96 in 100 of its capacity until 1815 and fell to a quarter in the 1830s. It was back near 85 in 100 by 1848 to 1851, with 12 to 22 hands. It has never been sold.
- Life 5, the dead works with a fortune: Haycliffe, an ironworks for Whitebank, was thought of on 19 December 1776 with an outlay of 138,480 pounds. Its furnace was given up after 19,396 pounds had been spent, but its charcoal kiln stayed on the list as still to come. So it was never wound up. It lent its coin to banks, had 407,000 pounds in one of them in 1843, and holds 673,838 pounds in coin in 1854.
- Of the 37,630 large works 4,431 never got further than a list that nobody filled. Most of these were gone within eleven days.
- Upbourne, salt pans in Ebonybay, was given up in 1824 with 184,998 pounds spent and 89 in 100 done.
- Sugar works that use under 5 in 100 of their capacity hold 0.69 million pounds of coin, more than all clothes works, because they set aside the coin for a season's cane that does not come.
- Goods from plants known only through Stella's lessons (jennies, stamped jewellery and clocks, superphosphate, factory butter) are 1,633 of 14,919 standing plants of large works. The rest of the glut would be there without her.
- A closing after a sale comes for reasons that were on the board on the day of the sale: Ludbridge in Hollowferry was bought for clothes in 1807, 1811, 1820, 1829 and 1853, for 3,607, 3,435, 2,124, 148 and 18 pounds.
- The wishes of 10,577 working plants of large works add up to 34,300 hands and they get to 15,000, so even of the little they want to make more than half fails for want of stuff, hands or coin.
- The forty-day trials of the last world were run with one kind of luck each. The difference of 149 to 179 foundings and purchases may be partly chance.