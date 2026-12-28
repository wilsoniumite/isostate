# look: people

## The story

1750 to 1757: hardly anybody starves (0.1 in 100 hungry on the mean of these years, 1.5 of 1,000 dying of want a year), an hour of landless work buys very cheap corn, and people grow by 1.7 in 100 a year. 1758 to 1763 brings the first dearth (1.2 in 100 hungry in 1762), and after it come waves every four to ten years: 1772, 1788/89, 1792/93, each a year or so after a poor harvest. Until 1798 each wave ebbs to almost nothing. From 1799 it does not: 4.7 in 100 are hungry in 1799, and from then to 1853 the mean is about 3 in 100, between 0.5 (1817) and 5.6 (1845). So hunger did not rise from decade to decade. It took one step around 1799 and has gone up and down on that level since, while the number of people doubled. The step comes when what a landless head earns in a year falls from about 0.7 to 1.4 tonnes of wheat (1785 to 1791) to about 0.4 to 0.7 (from 1799 on). The low life expectancies of 1800 (37.2) and 1810 (37.5) are the troughs of such waves: 1801 has 42.0 and 1817 has 44.1. One town, Edraspring, carries much of 1796 to 1830. It grew from 75,000 people in 1790 to 218,000 in 1814 because half to four fifths of everybody who moved in the region went there, though it paid among the lowest wages, and in 1806 to 1808 a fifth of it was hungry. From 1800 on some 75 new market towns opened, and for their first three years people there died of want two and a half times as often as elsewhere. Food was never short in the country as a whole: at the end of January 1844, a month with 41,500 hungry, nine months' food lay in its barns, larders and shops. The hungry are mostly landless people without a penny, beside, in some winters, whole farming districts just before their harvest. Families began to plan (38 in 100 couples by 1853) and births fell from 44 to 37 of 1,000, but women went on marrying at 22 to 23 whether the land round them was empty or full. In all, some 760,000 of 4.1 million deaths were of want, and 304,000 people left by ship.

## coin-not-food: People starve for want of coin and not of food: the country holds months of food in its hungriest season, and the hungry are those with an empty purse.
(missing, severity 5, cause suspected; known: OPEN.md 118 to 150 says that most hunger on planets 5 and 7 is want of coin. New: that it holds for a century, and the step at 1799.)

**Evidence.** FOOD: my run of 1844 from 1843.world (iso-run food --months 5, hunger/food44_base.txt) has 1,590 thousand million kcal lying in the country at the end of January 1844 and 166 eaten in that month, so nine months of food, with 41,543 hungry. People eat 0.77 to 0.87 million kcal a head and year where the least is 0.63. WHO (hunger_w.py, landless people of the full state of 31 Dec 1843): of those with under 0.05 pounds a head 36 in 100 are hungry, with 0.5 to 1 pound 6, with over 2 pounds under 1. Work does not tell them apart: where hardly anybody looks for work 7 in 100 are hungry, where a fifth to two fifths do, 5. Families with 55 to 70 in 100 children: 6 to 7 in 100 hungry, those with under 10 in 100: 2 to 3. WHERE (hunger_o.py, November 1853): towns with over 3 in 100 hungry hold 16 weeks of food, all towns 28; bread corn costs 33 pounds a million kcal there and 21 in calm towns. WHY TOLD: the News gives 'no coin' or 'no work' for about three quarters of the 1,106 hungers told from 1800 on, 'dear' for a fifth, 'stores' for 64 (hunger_i.py). SINCE WHEN (hunger_u.py): a landless head's yearly income was worth 0.94, 1.37 and 1.08 t of wheat in 1785, 1790 and 1791, then 0.44 (1799), 0.48 (1810), 0.55 (1820), 0.45 (1853). Over 1790 to 1853 the hungry share goes with that ratio at -0.70. Labourers in England about 1800 were near the same 0.5 t (from memory). ONE STORY: the cooks of Crosshaven born in the 1810s (group 273689) had 58 pounds a head in 1827, 44 in 1841, 17.5 in 1853, and have been hungry without a break for 16 months.

**Cause.** Read: people eat what their purse buys (people/using.rs:195 to 204), and nothing beside the market reaches whoever has no coin. Kin give only to those whose usual income is below a bare living and whose purse is down to a few weeks (people/purse.rs:543). Why landless income fell behind corn is not settled here: in 1853 families hold some 6 of 40 million pounds of coin, and people grew 4.4 fold on the same coin.

**In main.** The same in main. I compared crates/people: only buying, given, kit, learning, shelf, stands and studies differ from 0.17.0, none of them in this.

**Next.** Follow the coin of the landless through 1785 to 1805: who stopped paying them, and where the coin went. That belongs with the money and works sides.

## nobody-marries-later: Nobody marries later or has fewer children because the land is full or the living poor, so hunger and ships are the main things left that check growth.
(missing, severity 5, cause read_in_code; known: ROADMAP.md line 27 ('a full country that does not marry later does not know that it is full') and own_measure. New: that it shows over a hundred years.)

**Evidence.** hunger_h.py: women marry at 25.4 in 1750, 22.0 in 1774 and between 22.2 and 22.8 in every year from 1800 to 1853, while hunger rises tenfold; about 77 in 100 women of 20 to 45 live with a man throughout. By how full a town is (snippet at the end of my work, figures wed_at, couples, births, market_area; all towns over 5,000 people, 1800 to 1853): 22.7 years with under 20 people a km2, 22.6 with 40 to 60, 22.6 with over 100, and births of 38, 39 and 43 of 1,000. Rank correlation of marriage age with density -0.02, with income -0.05. North-western Europe married at 25 to 27 (from memory). What does bring growth down from 1.9 to 0.9 in 100 a year (hunger_ah.py, 1790s against 1850s, per 1,000): births 42.1 to 37.1, all of it planning; deaths of want 2.8 to 6.1; net leaving by ship 0.3 to 2.6. Deaths of everything else fell from 21.7 to 19.2.

**Cause.** people/couples.rs:38 to 42 (`stands`): a home is held against PLAIN_LIVING, 1.3 bare livings, one figure for all countries. The mean home here is far above it, where the curve is flat, so readiness to marry reads 1.68 at the start and 1.78 in June 1854. The 3 in 100 who starve do not move the mean of their town.

**In main.** Main has the old rule. THIS is what as-many-as-eat would change most of all I found: there a home is held against what couples of that country had in its first year (couples.rs, board.measure.home). Since a head makes a third less in 1853 than in 1750, people would then marry later. Nobody has lived a century with it.

**Next.** Take own_measure in and live this region again to 1850. Expect marriage at 24 or later in full towns; if it does not come, the curve is still held against the wrong thing.

## new-markets-starve: A new market town starves in its first three years: from 1800 on people there die of want two and a half times as often as elsewhere, a fifth of all such deaths.
(fault, severity 4, cause suspected; known: new. The heading of people/along.rs says that every founded town went hungry within weeks until larders went along; that mended the first weeks and not the first years.)

**Evidence.** hunger_r.py. 1800 to 1824: of 1,000 people in towns in their first three years 11.5 a year die of want, 4.7 in the others; 1825 to 1853: 12.0 and 5.1. They hold 9.5 in 100 of the people and have 20 in 100 of the deaths of want; 75,000 more died than at the rate of the old towns. In 41 of 119 towns founded since 1760 over a tenth went hungry in one of the first three years. Before 1800 it is not so. THE STORY OF LEOFWATER (town 150, hunger_p.py, hunger_q.py): it opens on 25 November 1852 with 33,000 people of the country round it. On 6 January 5,814 are hungry, 'no work' says the News. Its great farm fails on 1 March 1853 owing 66,928 pounds with 296 in hand. From January 1853 to May 1854 next to no food comes in from outside (0.00 to 0.02 million kcal a head and year; about 0.15 in towns over three years old). In October 21,000 of 32,000 are hungry, and in 1853 3,236 die of want. In November its bread corn costs 107 pounds a million kcal where the region pays 25. Next door in time: Thymeley, Torkraal, Far Dustmoor, Rowangarth, Cedarfield.

**Cause.** Two suspicions. (1) Merchants bring no bread. trade/stalls.rs:18 to 25 lets a house take along only shelves whose share of the old sales pays for a cart, and few sold bread to farming villages: on the last day Leofwater has 350 merchants' desks and 29 shelves for bread corn, 10 for 10,000 people where old towns have 118. Towns under two years old have 2.7 merchant houses for 10,000 people against 14 to 20. (2) The new great farm begins with a share of a nearly empty purse (fields/ground.rs:507 `pass_on`): in 59 of the 119 it failed within a year, and there 14.4 of 1,000 died of want against 7.6 where it did not (hunger_x.py). Which comes first I do not know.

**In main.** Main and as-many-as-eat have the same along.rs, stalls.rs and founding rule (compared). Merchants of 0.17.1 ask who eats a thing in the end, which could help or harm here; not tried.

**Next.** iso-run founding on last.world or a later one of 'again' for one new town, two runs: once with bread shelves going along whatever they sold, once with the farm's first harvest wages paid. Whichever saves them is the cause.

## movers-go-wrong: People do not move to where one lives better: for twenty years most of them went to one of the poorest and hungriest towns of the region.
(fault, severity 4, cause suspected; known: OPEN.md 648 to 652 has a small part (people sent to smaller markets in 1755). The rest is new.)

**Evidence.** hunger_ab.py, ac, ad, ai: Edraspring (town 12) took 63 to 80 in 100 of all arrivals in eleven of the years 1793 to 1807, 21,000 people in 1804 and 30,400 in 1805, when 13 and 12 in 100 of its people were hungry. In 1805 its labourers' hour paid 0.052 pounds against a median of 0.086 (47th of 49 towns), a farmhand's 0.021 against 0.051 (last), and every way of living had 10 to 50 in 100 less a head than elsewhere. In 1808 14,900 of its 180,000 died. In general, 1760 to 1853: the net gain of a town by moving goes with its income a head at 0.09 to 0.19, with hunger at 0.01 to -0.26. Towns with 0.6 to 0.8 of the mean income gain 10 arrivals of 1,000 a year, those with 1.2 to 1.5 of it 11. WHAT THEY GO BY (hunger_ak.py, full states 1843 and 1854): the pay that a town is said to give in a trade (people/faces) and what homes that live by that trade there really have agree at a rank correlation of 0.24 and 0.25 over 805 and 863 pairs, and the said pay is less than half of it. Moving itself is of the right size: 1 in 100 of all people a year.

**Cause.** people/moving.rs:69 to 76 (`earns`): people reckon with an hour's pay times the likelihood of a place, or with a farm on free ground at the price of the day (`face.land`), and not with what those there live on. The farm is my suspect for Edraspring, since wages cannot have drawn anybody there and its people on the land went from 30,000 (1793 or so) to 188,000. In 1843 the two towns with the largest `land` (Cuthstrand 637 pounds a year, Wulfmoor 604) were also the two that drew most for their size in 1844; over all towns it does not hold (-0.08). So what drew them to Edraspring is not proven.

**In main.** moving.rs is the same in main and in as-many-as-eat.

**Next.** When 1800.world of 'again' is there: print for Edraspring what each mover's sum says, term by term, for thirty days. Then let people go by what is told of how those there live, as onto_the_land already does ('by what those have who farm already').

## law-feeds-nobody: In this game nobody is fed who cannot buy, because Stella set that law on 10 March 1751; giving the old poor law back halves the worst hunger but not the number of the hungry.
(open_question, severity 3, cause proven; known: new for this game. That relief is thin: OPEN.md 132 and 486.)

**Evidence.** begun.json: day 433, law 4 ('hungry') to answer 3 ('nobody'). fed_by_parish is 1,349 in 1750, 376 in 1751 and nought from 1752 to the end. TEST: 1843.world lived on for five months twice, one luck, once with the law 'parish' from 2 January 1844 (hunger/food44_parish.txt, food44_base.txt). Hungry on the mean of the five month ends 46,100 with it and 46,800 without. Those with under 0.7 of the least to eat: 4,350 with it and 6,750 without (1,910 and 4,177 in May). Alive at the end of May 2,604,694 and 2,603,366. What was wanting to everybody's bread was 556,000 pounds in 1843, 0.2 pounds a head and 1 in 40 of the 23 million that her other law, the rent of land for everybody, pays out by head each year. In the runs of others in parallel from 1750 without her laws the first eight years hunger much alike.

**Cause.** state/relief.rs:95 to 98 and `given`: the overseers go round, count who lacks bread (no_bread) and give nothing under this law. state/laws.rs:164: a law set by hand is never asked again, so the workhouse of 1834 never came either. That relief does less than one would think has two reasons I could read: only 48 of 74 towns had a council in 1843, and without one there is no chest to give from (561,000 people); and overseers pass by whoever has bread or coin on paper.

**In main.** Main: the same rule. as-many-as-eat changes just this: an overseer who finds a family thin orders its week's bread (state/relief.rs there, line 140 on). It would help the same people as my test.

**Next.** No fault to mend, but say it whenever this game's hunger is quoted. New towns without a council need somebody who gives: in life the old parish went on. And tell a player on the law's card how many went without in the last year.

## too-old-for-land: Hungry people beside free land may not take it if their group is over 32, lives on savings or a business, or is too weak, and that shuts out most of them.
(fault, severity 3, cause proven; known: OPEN.md 549 (b) has onto_the_land as mended on 25 December; that it leaves these out is new.)

**Evidence.** hunger_z.py, 31 December 1843: of 36,725 hungry people who do not farm, 31,989 live in towns where the game itself counts 5 ha of free ground for every home of their group. Only 7,235 may go: 16,663 are in groups of a mean age over 32, 7,086 live on savings, property or a business and are never asked, 2,696 have under 0.7 of the least to eat, and for 3,045 there is not enough for the whole group, so nobody of it goes. June 1854: 6,616 of 38,217 may go. TEST (food44_old.txt): the same five months of 1844 with people::given::TOO_OLD=70, one luck: 8,200 more on the land by the end of March, hungry 44,000 on the mean of five months against 46,800, those under 0.7 of the least 5,800 against 6,750, 313 more alive. So it is a small cause within half a year; what their first harvest does I have not seen.

**Cause.** people/learning.rs:507 and 510. TOO_OLD (people/given.rs:302, 32 years, 'a family cannot live on a learner's pay') was made for learning a trade and is used for clearing a field. The same line sends everybody home when there is less ground than the whole group needs, and :507 whoever has eaten under 0.7.

**In main.** The same line in main and in as-many-as-eat (learning.rs:517 there).

**Next.** Ask what a family of forty risks and has to eat until the harvest, as own.rs:130 does, instead of its age; let as many go as there is ground for; ask those on savings and idle shopkeepers too. Try it over eighteen months with four lucks.

## december-for-a-year: In the tables of this review the years 1846 to 1853 hold December alone, so 114,000 hungry in 1853 is the figure of one bad month; the year had 78,000.
(fault, severity 3, cause proven; known: new)

**Evidence.** hunger_g.py and hl.fig: 'month 0' of 1853 is 114,374, its eleven other months are between 48,000 and 115,000, mean of all twelve 78,071 (2.75 in 100). The same with every measure whose months are averaged: output a head at steady prices 1853 is 6.41 and not 5.9, price level 7,436 and not 8,752, works' use of capacity 0.070 and not 0.074, banks' losses 6.2 million and not 5.0, the loan rate 0.093 and not 'none'. Counts of a year (births, deaths, died_hungry, emigrants) are right. Up to 1845 the years are true means.

**Cause.** app/alone/opened.rs:131 asks the record for 31 December, and record/ask.rs:46 `page_of` gives the month's page as long as months are kept. The game's own charts ask `yearly` (ask.rs:230), which takes the year's page, so what Stella saw on her screen is right.

**In main.** page_of and yearly are in main as here; `opened` exists only in the working copy.

**Next.** Let `opened` write the year from `Record::yearly`. Until then use ry() and ty() in py/hunger_lib.py, which put the mean of the months in. Every side should check its last eight years.

## counted-by-whole-groups: Hunger is all or nothing for thousands at a time: a group of 19,700 farmers is hungry together one week and fed together the next.
(display, severity 2, cause read_in_code; known: OPEN.md 130 and 148 say that single large groups decide the figure.)

**Evidence.** Half of all people live in 154 of 5,644 groups, three quarters in groups of over 1,000. On 31 December 1843 two groups of farmers (19,706 at Windspring, 9,877 at Ashdown) are 45 in 100 of all the hungry of the region, both at 0.82 to 0.85 of the least and hungry for under three weeks. Edraspring reads 4,600, 31,600 and 16,100 in October, November and December 1853. Two runs from the same evening differ by 8,600 hungry in one month (test above) with hardly 1,000 people's difference in who lives. HOW THE FIVE MEASURES FIT: hungry counts everybody in a group that has eaten under 0.93 of the least over some eight weeks. no_bread counts those whose purse and larder do not reach for next week's least, whom a parish would feed (mean of 1853 66,000 beside 78,000 hungry). died_hungry is hunger itself, thin food and cold together: 17,000, 4,100 and 900 in the year to June 1854. lives_to is 44.3 years less 0.53 for each death of want in 1,000 and 1.17 for each fever death (it explains 88 in 100 of its ups and downs, hunger_ah.py). larder says nothing of all this, see the next but one.

**Cause.** people/using.rs:200: one figure of food for a group, one threshold (HUNGRY_UNDER). The means of rich and poor homes within a group are not held apart.

**In main.** The same in main and the branch.

**Next.** Count of each group the part whose homes would lie under the threshold, by the spread of purses that iso-run purse already lays out. The kills would then begin sooner and rise more smoothly, so weigh it.

## larder-is-nonsense: The region's figure for bread in the larder is meaningless: single towns are written down with millions of weeks.
(display, severity 2, cause read_in_code; known: new)

**Evidence.** hunger_b.py: the regional mean is 5,699 weeks in 1750, 59,240 in 1754, 89,750 in 1790, 20 in 1853; by month it was 2.5 million in February 1848. Aldwinbrook has 1,972,224 weeks in 1754. The median town, which can be trusted, has 28 weeks in 1750, 24 in 1770, 27 in 1800, 15 in 1850 and 16 in 1853. So larders are half as full as they were and nowhere near empty.

**Cause.** people/stores.rs:248 divides what lies there by `wants[food].least`, held up to one thousand-millionth. A group that has only just come has nought there for a week, and its sack of corn counts for thousands of millions of weeks. The town's mean by heads is then lost.

**In main.** Line 248 is the same in main and in as-many-as-eat.

**Next.** Leave out a group that has no least yet, or take the least from its mouths as using.rs:196 does.

## follows-the-harvest: Hunger follows the harvest of the year before and comes in the months before the new one, as it did in life.
(works_well, severity 4, cause read_in_code; known: new over so long a time)

**Evidence.** hunger_u.py: 1790 to 1853 the share of hungry goes with the harvest of the year before at -0.67, with that of the same year at -0.33. 1797 and 1798 bear 0.98 and 0.95 of a usual year, wheat goes from 118 to 181 pounds a tonne by 1799, and 4.7 in 100 are hungry. 1809 with 0.93 stands behind 1810, 1815 with 0.91 behind 1816. This is what 1800 and 1810 are about: life expectancy 38.7 and 37.2 in 1799 and 1800, back at 42.0 in 1801. By month (1846 to 1853): 113,000 to 126,000 hungry from January to March, 53,000 to 59,000 from June to August. Those who die beyond the usual are babies and the old, and fevers come on top (1.6 of 1,000 in 1800, 3.2 in 1842).

**Cause.** Weather, stores, prices, purses and bodies each do their own sum, and the wave comes out of them.

**In main.** The same parts. 0.17.1 mends merchants who sold corn to one another, so prices in a dearth may be calmer there.

**Next.** Keep it, and use the -0.67 as a check on later versions.

## lives-look-true: Apart from want, people are born, live and die at rates that a country of that time could have had.
(works_well, severity 3, cause read_in_code; known: .claude/reports/lives.md for a few years; new for a hundred)

**Evidence.** hunger_h.py, hunger_ah.py: births 36 to 45 and deaths 21 to 34 of 1,000, growth 0.5 to 2.2 in 100 a year (1.4 over the century; England some 1.1, from memory), life expectancy 42 to 45 in calm years. Deaths of everything but want fall slowly from 22.7 of 1,000 in the 1760s to 19.2 in the 1850s. A head eats 2,100 to 2,400 kilocalories a day. Of 1,000 people 9 or 10 move to another town in a calm year. Leaving by ship rises from nothing before 1756 to 11,400 in 1851 as life beyond the sea gets better.

**Cause.** The sourced rates of people/given.rs and dying.rs, cause by cause.

**In main.** The same.

**Next.** Keep. Only the marriage rule beside it is missing its brake.

## not-closed: The region is not closed: 304,000 people left it by ship and 80,000 came back or in, though no settlers were allowed.
(open_question, severity 2, cause read_in_code; known: OPEN.md 487 (what they take along))

**Evidence.** Figures emigrants and settlers, summed from 1750 to 1853: 303,837 and 80,289. By decade 11,500 (1800s), 26,800, 48,800, 71,000, 95,900 (1840s). 'Settlers' reads 3,404 in 1853 though begun.json has settlers false, and births less deaths with moves and settlers give exactly the growth of that year. Where a town has more hungry not more of its people sail (0.05): it is life beyond the sea that draws, and a fare that the hungry lack.

**Cause.** people/moving.rs:233 to 270 (`in_need`): whoever lives under 0.6 of a living beyond the sea sails by the nearest port if he has the fare, and takes coin with him. Who the 80,000 are I did not follow; passing.rs:816 and 861 count them.

**In main.** The same.

**Next.** Say on the page that some leave the region for good, and count the coin that goes with them: with a fixed stock of silver it is a steady drain nobody has added up.

## planned-early: 38 in 100 couples plan their families in 1853, far ahead of England, and this alone explains the fall in births.
(number, severity 2, cause read_in_code; known: new)

**Evidence.** families_planned: 0 in 1757, 0.04 in 1800, 0.15 in 1830, 0.38 in 1853; children to a woman go from 6.3 to 4.9. The source beside PLANS_SPREAD (people/given.rs:464) says that one couple in seven planned in England in 1900. France did so from about 1800 (from memory).

**Cause.** The idea planned_families has the year 1760 in the facts. Stella taught it to Ochreford on 18 July 1758 and to Windheath on 26 April 1771; by 1814 60 towns knew it. From then on people/couples.rs:237 to 243 lets it spread by 0.12 a year times the share of children not wanted, and with six children to a woman and 2.7 wanted that share is large.

**In main.** The same in main.

**Next.** Ask what kept English couples from it for a century although some knew how: what is taught by hand spreads here by want alone. Before that, see what remains once people marry later.

## oil-beside-the-hungry: A sixth of all fields bears oil palms, and the oil stands on the stalls at a fifth of the price of corn, beside people who starve and cannot live on it.
(open_question, severity 2, cause unknown; known: why_they_starve.md has the like for the first morning (oil before bread).)

**Evidence.** board/tracts of June 1854 (hunger_m.py): 219,400 of 1,257,500 ha in crops are oil palms, 18,000 in 1749; all bread corn together has 386,000. Mean of the months of 1853: 125,300 t made, 109,400 used, 44 kg a head made. At the end of March 1844 at Edraspring with 3,900 to 11,600 hungry oil costs 7.8 pounds a million kcal and millet 37.3; at Crosshaven 1.8 and 45.6; at Ebonybay 1.25 and 35.9.

**Cause.** That fat fills no more than a quarter of a meal is meant and right (facts/goods/food.toml:1767, at_most 0.25). Why growers keep and plant palms at that price I did not follow: palms stand for decades, and the land may be fit for nothing better.

**In main.** Not looked at.

**Next.** A question to the side of the farms: does whoever plants a palm ask what the oil will fetch when it bears?

- SHE SAID: population grew -> right: 651,000 to 2.84 million in 104 years, 1.4 in 100 a year, faster than England then. It slows at the end: 0.9 a year in the 1840s and 1850s, by planned families, hunger and leaving by ship.
- SHE SAID: after 50 to 100 years it settled -> partly: What settled is a level of hunger. From 1799 on about 3 in 100 are hungry with waves between 0.5 and 5.6, where it had been under 1 in most years before. Births, marriages and the share of people on the land (70 in 100 since 1810) have hardly moved since either.
- SHE SAID: the first years are the economy adjusting itself, towns grow and fall -> partly: Of my side: the people living in the streets of towns fall from 66,700 to 63,500 by the end of 1752 and grow from then on. Hunger is lowest in just these years. The large falling and growing of towns comes later, with some 120 markets founded since 1760, mostly after 1800, and Edraspring rising from 75,000 to 218,000 people and back to 155,000.
- SHE SAID: making things at home still the largest part, not heavily industrialised -> right: Seen from the people: in 1853 70 in 100 live from land of their own or as farmhands, 19 from a trade, 8 in 100 in the streets of a town.
## Oddities
- Eight town names were given twice or more: Torkraal three times, New Redmoor, Ashgorge, Weatherstead, Kingfisherwood, Agaterock, Little Parrotclearing and Great Brightmoor twice. hl.town() and townware() mix their columns up; use ids.
- A third as much food rots as is eaten: January to May 1844 about 276 against 873 thousand million kcal, two thirds of the rot in people's own homes.
- At the end of 1843 miners are said to earn 0.00 pounds a year in the median town, while homes of miners there have 152.
- A bare living without a room costs 1.25 pounds a year in Cloverwood and 22 in Fairclearing on the last day (people/faces).
- The great farms fail as borrowers 8,746 times in the News, typically owing 443,000 pounds with 46 in hand; in 1843 only a handful of them have any coin (median purse on the last day 29 pounds).
- price_level of single towns runs away: Edrawaters 169,283 and East Streetmoor 52,028 in December 1853 where the median is some 8,500.
- The hour on free ground is reckoned at 1.56 pounds at Windspring and 1.40 at Leofwater on the last day, 0.05 in the median town.
- 459,781 groups stand in the books for 5,644 that live; 563 of those have fewer than five people.
- Fear of hunger falls from 13.2 weeks a year (1774) to 3.1 (1853) while hunger rises: people of the first generation, who had little of it, feared it most.
- Cooks are 1.5 in 100 of the people and 9 to 16 in 100 of the hungry non-farmers at the end of 1843; smiths 25 in 100 hungry in that month.
- Of free ground within reach the game counts 854,000 ha in June 1854, of 4.8 million ha wild; most wild land is poor (2.0 million ha have more than a fifth of the best soil). Edraspring has 181 ha left for 155,000 people.
- Of the 74 towns of 1843 26 have no council, with 561,000 people; 21 of 76 in 1854.