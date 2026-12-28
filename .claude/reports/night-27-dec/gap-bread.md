# gap: bread

## The story

1750 to 1755: a million kilocalories of corn cost a farm hand about 135 hours. Corn was far too plentiful, teams did 77 in 100 of the ploughing, and the great farms hired some 180 hours of hand work a year for each head of the country.
1755 to 1760: corn rose to 509 hours. Fields shrank, the great farms' hired hand work fell to 93 hours a head, and teams fell to 27 in 100 of the ploughing.
In these same years the farms' list of unworked clearing jobs grew from 53 days of all their hired hands (January 1752) to 513 days (January 1760). The rule that forbids new ground while that list is long shut most of the country.
1757 to 1770: grass went from 2.37 to 1.61 million hectares, mostly to waste and at every distance from market alike. Farmers paid today's wages out of remembered prices, and what was left idle could not be taken back.
1765 to 1790: milk, meat and eggs fell from about 0.55 to 0.31 million kilocalories made a head. Palm oil made up part of it, and corn stayed near 385 to 450 hours.
1790 to 1825: oil grew no further, food from beasts fell on to 0.21, and corn made a head did not move (0.33 to 0.40). Corn went from 446 to 970 hours. Half of that is corn getting dearer beside other goods (times 1.5), half is the farm wage losing a third in goods.
1825 to 1853: nothing moved much any more; corn stood between 856 and 970 hours (five-year means).
The corn on the market for each landless head was the same all the time, 0.50 to 0.64 million kilocalories a year from 1760 to 1851. Only what they had to give for it changed: a shop worker's income bought 3.0 million kilocalories of corn a head in 1790 and 1.6 in 1851.
Held against life (all from memory): in England a million kilocalories of wheat cost a farm hand some 400 to 500 hours about 1770 to 1790 and some 800 in the famine years 1800 and 1801; in Germany about 1800 I would say 500 to 650. So this country lives from 1810 on as England did in its two worst years, but every year.
Between the three explanations: (a), the lost food of the beasts, is the push, by correlation and not by trial. (c), ground held scarce, is why nothing answered it and where the difference went. (b), empty purses of the great farms, is real in single towns and small for the country.
The worlds of 1780, 1800 and 1820 were not ready, so the hours hired are known only for 1752, 1755, 1760, 1770, 1844 and 1854.
In one sentence: a landless family eats in an ordinary year when its income buys about twice its bare need, some 1.25 to 1.5 million kilocalories of corn a head, which with the hours it sold in 1844 and the dividend of rents means corn at no more than about 560 hours of a farm hand, and what stands in the way is (c), the ground that nobody may take up, after (a) had taken the beasts' food away.

## beasts_food_fell_corn_did_not_answer: An hour of a hired hand bought ever less corn because food from beasts fell by three fifths a head while corn a head stood still for ninety years.
(open_question, severity 5, cause suspected; known: Critic's points 4 and 5 have the figures and call the cause likely. New are the joint fit, the check by towns that weakens it, and that corn sold for each landless head never changed.)

**Evidence.** Five-year means (bread_10.py, bread_15.py). Hours of a farm hand for a million kilocalories of corn: 299 (1765), 419 (1770), 446 (1790), 674 (1800), 872 (1810), 970 (1825), 910 (1850). Milk, meat and eggs made, million kilocalories a head: 0.55 (1767), 0.31 (1792), 0.21 (1827), 0.19 (1847). Corn made a head: 0.36, 0.39, 0.36, 0.35.

Over 1762 to 1851 two figures, corn made a head and beasts' food a head, account for 0.94 of the spread of those hours (weights -2.2 and -0.95), and with nearly the same weights for changes over five years (-1.7 and -1.07, 0.40 of the spread). A trend or people a hectare added to the sum takes nothing from the beasts (bread_16.py). By those weights the loss of beasts' food goes with about times 2.2 of the times 2.3 from 1770 to 1825.

Against it: town by town, with town and year taken out, the weight of beasts' food is only -0.2 to -0.3 in levels and about -0.1 in changes, so its size is not settled. It also works more through the wage than through the price of corn: over five years a tenth less beasts' food goes with about a tenth less real farm wage and with no dearer corn.

Account of the corn, thousand million kilocalories, for 1770 / 1780 / 1800 / 1820 / 1843 / 1853 (bread_20.py): grown 276 / 367 / 620 / 647 / 1,046 / 978; sold 250 / 257 / 295 / 334 / 462 / 490; landless people 459,000 / 477,000 / 530,000 / 576,000 / 758,000 / 856,000; sold for each landless head 0.54 / 0.54 / 0.56 / 0.58 / 0.61 / 0.57. Wages received a head bought 0.62 / 0.68 / 0.43 / 0.37 / 0.35 / 0.35 (the last two are 1840 and 1851).

Lived again, 1770 (iso-run food, other/bread/food_1770.txt): 312 reaped, 73 in 100 of it on families' own ground; 67 in 100 eaten, 23 fed to beasts and teams, 10 sown, 9 rotted, and stores fell by 43. First five months of 1844 (hunger/food44_base.txt): 640 reaped, 81 in 100 by families. Beasts' food eaten a head was 0.47 in 1770 and 0.19 in 1844, corn 0.24 and 0.29.

**Cause.** Beasts' food is the largest part of what was lost, and nothing replaced it but some palm oil, because neither fields nor grass grew faster than people (see gate_shut_since_1760). People buy about the same corn whatever it costs, so the price moves and not the amount. The wage follows what people have: crates/people/src/working.rs:238-270 (least) and hours.rs:79 (rest) let the idle ask less the longer they are idle, and nothing at all when they are hungry. That the beasts are the cause and not only a companion of the fall is my inference from correlation; no trial shows it.

**In main.** choose.rs, breed.rs, feed.rs, ground.rs, working.rs and herds.toml are the same in main 0.17.1 and in piece/as-many-as-eat (diff: 0 lines).

**Next.** Mend what keeps grass and fields from growing (next finding), live from 1770 for thirty years, and look whether hours for corn stay near 400 to 550. Only that decides it.

## gate_shut_since_1760: The rule that forbids new ground while the great farm has clearing left undone shut the country already by 1760, and it stops cattle from walking onto open grass as well.
(fault, severity 5, cause proven; known: look-land.md, clearing_gate (seen for 1843 and 1854, with a 30-day trial). New: it was shut from about 1755 to 1760 on, and it explains why the grass did not come back.)

**Evidence.** The list of undone clearing work, worked out from `worth --now` of six evenings (bread_14.py): 22 million hours in January 1752, 45 in 1755, 107 in 1760, 126 in 1770, 131 in 1844, 147 in June 1854. That is 53, 141, 513, 588, 210 and 206 days of all hired hands; the gate shuts at 40.

Out of the waste came 36,000 ha a year in 1749 to 1751 and 2,000 to 4,000 ha a year from 1758 to 1766, while 57,000 to 75,000 ha a year of grass went to waste (bread_18.py).

Trial from again/1760.world, one year, nothing changed but --given fields::given::BACKLOG_DAYS=100000000 (other/bread/g60_gate.csv), against her own 1760: grass 2.47 and 2.24 million ha, waste 5.82 and 6.08, crops 336,000 and 307,000 ha, milk 359,900 and 340,000 t.

It did not help the hungry in that first year: corn fell from 15.2 to 14.1 pounds, but the farm wage fell from 0.030 to 0.019, so corn cost a farm hand 733 hours and not 509 (a labourer 337 and 332). Hungry people 7,978 and 3,757, dead of hunger 1,968 and 1,886. I did not find why the farm wage fell. The trial also gives the clearing away for nothing.

One tract: number 79858 near Oxbury, 258 ha, went from 87 in 100 grass (1750) to 14 (1770) and stood at 13 for eighty years, while the farmed part beside it was reckoned at 236 pounds a hectare in 1790 and 122 in 1830. Oxbury's list was 41,000 days long in 1843 with 137 hours hired a day.

Of the ground that went from grass to waste between 1757 and 1770 (14,100 tracts, 511,000 ha), what was still waste in 1853 lay to 98 in 100 in towns that were shut in June 1854 (bread_25.py).

**Cause.** crates/fields/src/choose.rs:925 and 944: `busy = backlog > hands * BACKLOG_DAYS`, and `if wild && busy { continue; }` for every use, pasture too, though work_to_turn (choose.rs:989) asks only 15 hours a hectare to drive beasts onto open grass. crates/fields/src/ground.rs:93 puts all clearing on the great farm's list, also what families would do.

**In main.** Same code in main 0.17.1 and piece/as-many-as-eat. D:/WS/isostate-work/copies/new-ground takes the gate out (commit e853efd65, who breaks new ground is held back by his own hours).

**Next.** Take the new-ground branch in, and check there that open grass can be grazed without waiting for anybody's clearing. Then ask in the first year why the farm wage falls when ground is opened.

## grass_went_by_old_pounds: Grass was given up between 1757 and 1770 because farmers set today's wages against remembered prices; with the prices of the day it would have shrunk too, but to the plough and not to the waste.
(fault, severity 4, cause proven; known: old_pounds in look-land.md, for crops only. The grass side is new, and it corrects the guess that old prices emptied the pastures as they emptied the fields.)

**Evidence.** Of 893,000 ha of grass lost from 1757 to 1770, 648,000 went to waste (bread_06.py). It went at every distance from market alike (65 to 69 in 100 kept in each ring) and on soil as good as the grass that stayed (bread_24.py).

What a goat leaves in a year, rough sum with mean prices, in hours of a farm hand (bread_21.py): by prices of the day 31 (1755), 48 (1760), 37 (1766), 81 (1770); as a farmer reckons who turns ground 31, 16, 13, 37. Her work alone is 16 hours.

Trial from again/1760.world, one year, --given judging::SPELL=1000000 (other/bread/g60_trust.csv): waste 6.05 million ha against 6.08 in her game, so by my estimate of where the year began it grew about a third as fast; grass 2.01 against 2.24 million, crops 529,000 against 307,000 ha. So old pounds are not why grass shrank, but why it fell idle. Hungry people were 20,094 against 3,757 in that year. The same number also changes how barns and merchants reckon, so sizes are rough.

Hay is not the reason where I looked: its price went from 500 to 2,500 hours a tonne by 1757, but in Eelwaters the beasts' hay counts as nought, for there is no winter.

**Cause.** crates/fields/src/choose.rs:415 with `years` set in settle, and crates/judging/src/ahead.rs:65 (from_then_on): about five sixths of the weight is what a thing has cost for ten years. In move_ground (choose.rs:920) a further hectare of one use counts for less by 2 x GROUND_SPREAD (0.3), so a tract keeps grass on only (1 - cost / takings) / 0.6 of itself: when work eats nine tenths of the remembered takings, one hectare in six stays grass. That is how tract 7139 near Hollowmoor fell from 76 to 15 in 100 grass with a rent above nought all the time.

**In main.** Same in main and piece/as-many-as-eat. new-ground commit d600df6bd tells a remembered price in the money of today.

**Next.** Take that commit in, and repeat both trials together from 1757 for ten years. After about 1772 the sum for a goat is good again (62 hours in 1780, 239 in 1820), so from then on only the gate holds grass back.

## ground_takes_the_hands_part: Beside each other, the hand's part of a field's yield fell from nine tenths to one third and the ground's part rose to two thirds, though a new hectare costs less work than one year of its rent.
(fault, severity 5, cause read_in_code; known: The gate and the state's woods are in look-land.md; that the hand's part went from nine tenths to one third is new.)

**Evidence.** Median rent reckoned on tracts with over a quarter in fields (bread_05.py), in hours of a farm hand a hectare and year: 20 (1752), 196 (1760), 239 (1770), 394 (1790), 633 (1800), 1,011 (1810), 888 (1820), 943 (1830), 940 (1853). In corn: 0.14 million kilocalories (1752), 0.53 (1770), 1.28 (1790), 1.11 (1800), 1.01 (1810), 1.12 (1853).

With 450 hours of hand work a hectare, which is about what farmers reckon in 1843 and 1854, the hand's part of hand and ground together is 0.94 (1752), 0.63 (1770), 0.53 (1790), 0.40 (1800), 0.32 (1810), 0.34 (1851). The 450 hours are held the same for all years, which is too many for the first years when teams ploughed.

By the farmers' own sum on tracts that grow mostly corn, in the middle case, work is 22 and 24 in 100 of the takings in 1843 and 1854, rent 47 and 46 (bread_17.py).

Making a hectare costs 130 hours on grass and 870 in forest, once (crates/cost/src/given.rs:218-224). From about 1785 on the rent in corn stands still, so from there the hand loses to dearer corn and a lower wage and not to a higher rent in corn.

State foresters keep 450,000 ha of wood, 235,000 of it on ground like the fields (critic_23.py).

**Cause.** Hectares under crops stood at 0.39 to 0.44 a head from 1762 to 1847, so ground is scarce and hands are not. A field asks for a fixed number of hours; once those are done one more hand is worth nothing to the farm, and the wage goes to what the idle hold out for. Ground is scarce by rule and not by nature: the gate (choose.rs:944) and the state's woods, which no farmer may clear whatever bread costs (choose.rs:941, keeps_a_wood).

**In main.** Same in main and piece/as-many-as-eat. new-ground lifts the gate; the state's woods stay outside the farmer's choice there as far as I read.

**Next.** After the gate, let the state weigh its wood against what the ground would leave under corn, as it weighs it against the forester's wage today.

## empty_purses_explain_little: The great farms' empty purses keep about one hour in eight from being hired, in 19 of 74 towns, and do not explain the country's falling corn wage.
(open_question, severity 3, cause read_in_code; known: critic_21.py had it as not steadily more hungry; this gives the size. A trial with PAID_AHEAD_DAYS=5 for 60 days of 1844 was run, but without a base beside it, so I use nothing of it.)

**Evidence.** December 1843 (bread_13.py): great farms hold 702,000 hours a day; work that brings more than the wage and is not hired is 72,000, and 88 in 100 of that lies in the 19 towns whose purse could not pay it. Those towns have 15 in 100 of the great farms' ground and a smaller share of hungry people (1.3 against 3.0 in 100). June 1854: 562,000 held, 53,000 short, again 19 towns.

Hand work hired by the great farms, hours a head of all people: 182 (1752), 138 (1755), 93 (1760), 85 (1770), 84 (1844), 88 (1854). So it halved before 1760 and has not changed since, while the corn wage halved again after 1790.

Ground going from great farms to families goes with a lower farm wage between towns (weight about 0.5 to 0.6). The families' share rose from 0.65 (1770) to 0.79 (1805), which would be about a fifth of the rise of hours up to 1805 and none after.

It is real in Hollowferry: the great farm's ground went from 51,000 ha (1786) to 10,000 (1799), the wage from 0.089 to between 0.058 and 0.075, corn from 298 to 1,332 hours in 1799, and the hungry from under 1 to 11 in 100.

**Cause.** Hiring is capped by coin and corn for forty days (crates/fields/src/sell.rs:199-204). Why the purses are empty is ground_let_twice in look-land.md, which I did not follow again.

**In main.** sell.rs not compared; owners.rs is mended in piece/as-many-as-eat.

**Next.** Mend the double leases for the sake of those towns and of speed, and do not expect the hunger of the country to go with it.

## wage_far_below_what_the_hour_bears: A hired hour is paid a fifth to a ninth of what an hour on the fields brings, because farms need a fixed number of hours and everybody else is idle.
(missing, severity 4, cause read_in_code; known: ROADMAP.md 0g (nobody gets more out of a hectare) is the other side of it.)

**Evidence.** Median of the towns (bread_03.py): the best paid quarter of the great farm's work brings 9.5 wages an hour in 1843 and 9.2 in 1854, against 3.8 on the first evening; work on families' own ground 4.9 and 5.1, against 1.9.

Hours to spare in December 1843: 391,000 a day on the land and 239,000 among the landless; for about seven tenths of them an hour of rest is worth less than half the wage (bread_19.py). All great farms together want 594,000 hours a day above the wage and hold 702,000.

At the same time only 51 in 100 of the weeding on the great farms' ground was done in 1843 and 49 in 1854 (bread_04.py). How both can be true at once I did not follow.

**Cause.** crates/fields/src/week.rs:824-895 (hire) offers what each hour brings, down a list that ends when the work of the ground is done; crates/people/src/working.rs:238-270 lets those without work come down by up to half of what is usual. Nothing lets more hands on the same hectare bring more corn, so there is no rung between full work and none.

**In main.** working.rs is the same in main; week.rs differs in 12 lines that I did not read.

**Next.** Ask what more hands did on a hectare about 1800 (from memory: more hoeing, dung carried, roots on the fallow, two crops) and let work beyond the least bear something. That is a missing mechanism and no number.

## mare_eats_oats_and_does_not_plough: A mare is charged the oats of a working horse and credited with no work, so she loses money from the first years and horses die out.
(fault, severity 4, cause read_in_code; known: plough_back_to_spade and horses-died-out in the first round; the sum itself and the interest on a mad price are new.)

**Evidence.** Farmers' own sums on the tract with most pasture in Eelwaters (other/bread/think_YEAR_Eelwaters.txt), pounds a year. Mare in 1755: brings 3.61, corn 9.51, work 1.45, waiting 1.22, leaves -8.57. Cow kept for oxen: brings 1.02, corn 2.67, leaves -2.70. Goat +0.06, beef cow +0.50.

1770: mare brings 101, corn 124, leaves -98; ox -29; goat +1.25. 1844: mare brings 4,900, but waiting costs 8,201 because a horse stands at a mad price, leaves -3,401; goat +6.89, beef cow +27.1.

Teams did 77 in 100 of the ploughing in January 1752, 27 in 1760, 22 in 1770 and 2 in 1844. Wheat takes 340 hours a hectare of digging by hand of 605 in all (facts/living/crops.toml).

**Cause.** crates/fields/src/choose.rs, beast(): takings are milk, wool, dung and the young sold; pulling is not in it. That is right in part, since the plough pays through the price of the young horse. But eats x (1 - grass) charges 35 in 100 of 4.4 t as oats to a mare that stands idle, and in life she ploughed between foals. `waits` takes interest on the price of the day, so the dearer horses are, the less anybody keeps a mare.

**In main.** Same in main and piece/as-many-as-eat. new-ground commit 285bcabd9 lets a mare live on grass (0.88) and bcf3dcd46 feeds a beast as long as that pays.

**Next.** Take both in, then let the mare earn the days she could draw, and reckon the waiting on what it costs to rear one and not on a price that nobody expects to last.

## twice_the_bare_need: A landless family is safe from hunger when its income buys about twice its bare need in corn, and hunger falls smoothly with income below that.
(works_well, severity 3, cause read_in_code; known: new as a threshold)

**Evidence.** Groups without ground, income a head in corn of their own town beside hunger (bread_22.py), December 1843: under 0.40 million kilocalories a year 58 in 100 hungry; 0.40 to 0.63 (bare need) 24; 0.63 to 0.8 14; 0.8 to 1.0 7; 1.0 to 1.25 4.6; 1.25 to 1.5 1.9; over 2.0 0.3 or less. June 1854 has the same steps.

In 1844 a landless head sold 358 hours for hire and gave 193 to a bench, and the rents shared out by her law bought 0.27 million kilocalories. To reach 1.25, corn must cost no more than some 560 hours of a farm hand: at 840 the same head has 0.93, at 970 0.84. This counts bench hours at the farm wage and is rough.

The years agree: up to 1795 the hours mostly lay under 500 and the hungry mostly under 1 in 100; from 1799 on over 1 in 100.

**Cause.** Nobody wrote this line down; it comes out of purses, prices and larders (crates/people/src/using.rs).

**In main.** using.rs is the same in main, 7 lines differ in piece/as-many-as-eat.

**Next.** Keep it, and print in long runs how many hours of a farm hand a million kilocalories of corn cost: under 550 is an ordinary country, 800 a famine year.

## two_towns_through_1800: Through the turn of 1800 towns without newcomers went hungry as Edraspring did, by dearer corn and lower wages together and not by bad harvests.
(open_question, severity 3, cause suspected; known: Edraspring is in look-towns and the critic's notes; the other two are new.)

**Evidence.** Means of 1788 to 1793 against 1799 to 1804 (bread_11.py, bread_12.py). All towns over 8,000 people, weighed: corn 1.15 times as dear, farm wage 0.82.

Edraspring (68,000 people, then times 1.89): 1,056 and 3,049 hours, corn x1.97, wage x0.69, crops a head 0.40 and 0.25 ha, hungry 1.9 and 9.4 in 100; the great farm's ground fell from 34,000 ha (1790) to 11,000 (1796).

Eelwaters (40,000 people, times 1.07, more leaving than coming): 559 and 1,020 hours, corn x1.36, wage x0.74, crops a head 0.31 and 0.29 ha, corn made a head 0.48 and 0.51, milk and meat 0.33 and 0.30, hungry 1.1 and 5.6. In 1799, with a harvest of 1.06 of a usual one, 762 of its 48,800 people starved.

Hollowferry (108,000, times 0.86): 432 and 734 hours, hungry 1.1 and 5.0, 2,652 starved in 1799. It lost land to a new market about 1796, so its hectares do not compare.

**Cause.** In Edraspring it is ground: people came faster than fields. In Eelwaters people had as much corn as before; its price rose and the wage fell while waste ground stood at 120,000 ha and its clearing list was 1,218 days long in 1843. I did not find what set off 1799 there.

**In main.** Not run.

**Next.** When the world of 1800 is there, follow Eelwaters from harvest 1798 to summer 1799 with iso-run food and hungry.

- SHE SAID: The first years are the economy adjusting itself since it does not begin near an equilibrium. -> partly: Corn at 135 hours of a farm hand (1751 to 1755) was too cheap to last, and 400 to 450 hours is where a country like this would stand. But 509 in 1760 overshoots, and in the same years the clearing list shut the country, which no adjusting undid.
- SHE SAID: After 50 to 100 years it settled. -> partly: It did stand still from about 1825 to 1853, but at 856 to 970 hours of a farm hand for a million kilocalories of corn, twice as dear as in 1790. It settled at the level of an English famine year (England from memory).
- SHE SAID: There was some rent and there were some wages. -> right: But their weights changed places: of what hand and ground have of a field together, the hand had about nine tenths in 1752, half in 1790 and a third from 1810 on. Her law of day 2164, which shares rents by head, gives each head about 0.27 million kilocalories of corn a year from 1810 on, two fifths of bare need, so it holds part of the hunger off.
- SHE SAID: Population grew. -> right: And crops grew only as fast (0.39 to 0.44 ha a head from 1762 to 1847), grass much slower: 1.84 ha a head in 1770, 0.65 in 1853.
## Oddities
- Palm oil costs a farm hand 120 to 190 hours for a million kilocalories from 1775 on, corn 385 to 970: the cheapest food by far, yet used at about 0.3 million kilocalories a head all the time.
- In 1844 all food in store was 1,669 thousand million kilocalories, 0.64 a head, a full year of bare need, while 42,000 to 57,000 people were hungry.
- Goats number about 2.0 million in 1770 and 2.0 million in 1844; beef cattle fell from 317,000 (January 1752) to 19,000 (1844).
- The record's cost of a tonne of wheat is 6.0 pounds in 1800 at a price of 128, with 43 hours of work in it; by hand it takes 600 to 800. So the cost columns are of no use for corn (known as farm-cost-too-low).
- On the first evening farmers' own sums say 0.05 pounds of takings a hectare where corn at the prices of the day would bring over 2; I did not look into it and used nothing from that evening for shares.
- The measure wild_land is wild and idle ground together: at the end of the 1760 trial 515,000 ha of it were idle, not wild.
- In the 1760 trial with prices of the day the farm wage rose by 44 in 100 while hands on the fields rose by 70, so the wage does answer to ground worked.
- When I stopped my first queue of trials its runs went on by themselves, so from about 02:08 to 02:34 on 28 December two of my runs stood beside each other. All are ended. Whoever measured speed in that half hour should measure again.
- Trials left without use: p43_purse has no base beside it, g60_both was stopped after seconds.
- bread_20.py first counted landless people twice over; it is mended, and the figures here are the right ones.