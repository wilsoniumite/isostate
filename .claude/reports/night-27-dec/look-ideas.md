# look: ideas

## The story

In 1750 the country knew 7 inventions. Works employed 3,700 hired hands, 1 in 100 of all people at work, and nearly all power was muscle and some water. Few ideas came of themselves before 1800: seed drills, lead-chamber acid and crucible steel spread from town to town. In April 1758 landowners began a rush to bore for slate. They sank 3,100 holes that year for 3.8 million pounds, a tenth of a year's output, and the country's miner's wage jumped from 0.07 to 1.58 pounds an hour. It never came down again.

From July 1758 to August 1759 Stella taught 36 ideas to Ochreford, a town of about 1,400 people. Half of them were more than 33 years ahead of their time. For 12 years they hardly left that town. In April 1771 she taught 33 of them again to Windheath, which had 7,700 people. From there most reached ten towns within 5 to 25 years and nearly every town by 1814. Spinning jennies were at work from 1773, the first mill and mule spinning from 1775 and reapers from 1786. Hands in works rose to 24,400 by 1790, 4.1 in 100 of those at work.

From 1800 on new ideas arrived by themselves, mostly within three years of their date in history. By 1854, 68 of the 72 ideas whose year had come were known. In works, wind and water took over the wheels: 7,500 hands worked by wind and 3,000 by water in 1853. No steam engine was ever built, because this region has no black coal at all and a windmill gave power at about a fifteenth of what steam would have cost. The iron power loom was known from 1822, and 32 years later still not one works wove with it.

Cloth made rose from 0.45 kg a head in 1750 to 0.97 kg in 1853. Wrought iron fell from 2.3 to 1.6 kg a head. Hands in works stood still at some 30,000 from 1820 on while the number of people at work grew by half, so their share sank to 2.2 in 100. That this land got no steam is right for its ground. That it has no weaving machines, no engineering trade and hardly any mines is partly the work of faults.

## no-coal-and-dead-slider: The region has no black coal, coking coal or anthracite within reach, and the coal slider at 4.6 did nothing to bring any.
(fault, severity 5, cause proven; known: OPEN.md:1098 says coal is too rare on usual planets. That the slider has no effect on such a planet is new.)

**Evidence.** Beds of state 'last' (land.beds/rows.json, ideas_g.py): in the whole region 3 anthracite seams at 996 to 1,156 m depth, 2 brown coal fields (0.38 billion tonnes from 23 m down, 2.8 billion from 134 m down), no black coal and no coking coal. The figure 'made' shows no coal dug in any year but one (1 tonne in 1810, picked from a heap). iso-run look on her own planet with --counts: black coal in reach under 0.07 in 100 of all land (design hopes for 1.6), coking coal 0.03 (0.7), all coals 1.27 (page 3 says 4). The same planet made again with every other setting of hers but coal=1: black coal 0.08, coking coal 0.05, all coals 1.57. So 4.6 times gave no more than 1 times. Planet 1 with all settings as usual: black coal 0.45, coking coal 0.73, all coals 2.77. The region card says it plainly: 'No anthracite within reach', 'No black_coal', 'No coking_coal'.

**Cause.** crates/planet/src/beds.rs:203-204: the amount hoped for is multiplied by the slider and then held down to 0.6 of the ground that suits (SUITED_HOLDS). Her other settings (land 0.60 for 0.34, plates 12 for 7, plate speed 1.5, more hot spots and islands) leave only 34 in 100 of the land with laid-down rock where the usual planet 1 has 63. Hardly any old coal swamp is left to hold coal, so the slider pushes against that limit.

**In main.** planet/src/beds.rs is identical in main 0.17.1 and in piece/as-many-as-eat (diff).

**Next.** Let the wealth in coal work on what makes coal (how wide and how long swamps lie in basins, how thick the seams are) and not only on the share of ground that already suits. When a slider has no ground left to act on, the planet page should say so while it is being moved. Before the next long game choose a region whose card lists black coal and coking coal.

## right-or-held-back: No steam is right for this land, but the lack of machines, engineering and mines is partly caused by faults; neither ideas nor capital was missing.
(open_question, severity 5, cause suspected; known: taking_up.md had seen earlier that no power loom ever ran. The weighing is new.)

**Evidence.** Hands in works as a share of all people at work: 1.0 in 100 in 1750, 4.1 in 1790, 3.7 in 1820, 2.2 in 1853 (works_hands over at_work, ideas_aq.py). Ideas: 68 of the 72 that were due by 1854 are known. Capital: 301 million pounds were spent on plants of works from 1750 to 1854, against 36 million on homes and 21 million on roads (board.projects 'spent', ideas_ap.py), yet used capacity stood at 0.05 to 0.11 from 1770 on. Of 17,697 lines of plant on the last day the one in the middle has 0.2 hired hands and nine in ten have under 7. Hands are cheap: a labourer's hour cost 0.040 pounds in 1853 and a spinner's 0.014.

**Cause.** In order of weight, as I read it: (1) no coal; (2) buyers are poor and few, since real output a head fell from 10.3 to 5.9 while people grew 4.4-fold, so mills stand empty; (3) the wages of fitters and miners are stuck far above all others, which makes every machine and every shaft several times too dear; (4) wind power costs next to nothing, so nobody needs an engine. (1) and (2) are how such a country would behave. (3) and (4) are faults.

**In main.** The code behind (3) and (4) is unchanged in main and in the branch.

**Next.** Test it by direction and not by story: the same land with one coal field put under it, once as the code stands and once with the wage and power faults mended. If steam still does not come with coal at half a pound a tonne, look again at how wind is reckoned.

## mills-without-windmills: Works run on wind and water without owning a windmill or a wheel: they buy only the crumbs that wear off.
(fault, severity 4, cause proven; known: new in the main; OPEN.md:1467 (works that wait for a water wheel) is a symptom.)

**Evidence.** Runs of all plants on the last day times power_kwh of their recipes (ideas_ae.py): works on wind use 4.76 million kWh a year. One windmill (10 kW, 2,000 hours a year) gives 20,000 kWh, so they need about 240. In the stores of works (books/stores, ideas_ac.py) lie 6.8 windmills; farms own 0.44, families 4.3, and merchants have 68 for sale. For water: 1.20 million kWh need 50 wheels, and works own 2.1. The mill of works 42478 (linen yarn, 47 hands) alone uses eight windmills' worth. A total of 555 windmills were made in 104 years, in fractions. 157 plants lack a crumb of windmill and 137 a crumb of water wheel; 99 of these 294 stand cold.

**Cause.** crates/cost/src/power.rs:225-250 (Wheels::takes) puts only the worn part of the engine (kWh divided by its life) on the list of goods. crates/works/src/machine.rs:42-55 makes works buy whole machines only where a Helper or the recipe's own wear names them; what turns the wheels is passed over ('an hour of somebody else's machine is hired and not owned'), and nobody is that somebody else. The first line of power.rs says 'an engine is bought whole', but that holds for the price and not for the thing. OPEN.md:1467 sees one edge of it.

**In main.** The cost crate is identical in main 0.17.1 and in as-many-as-eat; works/src/machine.rs is unchanged in main.

**Next.** What turns the wheels becomes part of the first outfit of a plant, bought whole like a loom. The mill then needs coin for it, a millwright has orders, and an engine works could have customers. Where power is hired, somebody has to own the engine and be paid for it.

## wages-of-miners-and-fitters-stuck: The wages of miners and fitters jumped once and stayed 15 to 40 times a labourer's for generations, although hardly any of their offered hours are taken.
(fault, severity 4, cause suspected; known: new for miners and fitters. OPEN.md:1187 tells the same loop for clerks, which was mended for halls only.)

**Evidence.** Miner, pounds an hour (price of hours, region): 1757 0.07, 1758 1.58, 1780 1.44, 1800 1.24, 1820 1.47, 1853 1.34. A labourer had 0.04, 0.12, 0.10, 0.09 and 0.04 in those years, so every other wage moved and this one did not. The last day (ideas_an.py): the usual miner gets 1.66, a fitter 0.69, a smith 0.15, a labourer 0.043. On the market 226 of 33,134 offered hours of miners are sold in a month and 474 of 38,497 of fitters. The fitter's wage rose from 0.15 in 1793 to 1.02 in 1794. The result: a steam engine would cost 21,200 pounds in the middle town, 94 in 100 of it wages. Paid as a smith is paid it would cost 5,700. A power loom costs 434 instead of 124, a lathe 1,919 instead of 516. Brown coal from a shaft at Stonefield would cost 7.21 pounds a tonne, 6.58 of it wages, where firewood sells for 6.11 there.

**Cause.** Hands and those who hire both reckon from the remembered price. people/src/working.rs:193-218 (least): idle people ask the going wage less a part. building/src/buying.rs:117-143 (hands): builders bid round the usual wage and more for each week of delay. world/src/wares.rs:329-396: remembered prices move only in the measure in which something is sold. cost/src/town.rs:107-126: where nobody was paid, the wage of the next town is taken. So in a trade of a few hours a month the wage of one rush passes from town to town. Why the asking price of the idle does not pull it down within years I could not prove.

**In main.** people/src/working.rs and building are unchanged in main 0.17.1 and in the branch for these lines (working.rs compared by diff).

**Next.** Follow one miner's market for 60 days (Stratkraal or Hollowferry) and write down every ask and bid. The mend should be a cause: people with a few hours of such work and a bench at 0.003 pounds an hour must be willing to come for little more than a labourer gets, and labourers must see the wage and learn the trade in its two years.

## slate-rush: Landowners ruin themselves in boring rushes: 18,090 of 19,974 boreholes were dry, for 31.9 million pounds.
(fault, severity 4, cause read_in_code; known: new; OPEN.md has nothing on rushes for ore.)

**Evidence.** happenings HoleDry and OreFound, and board.projects of kind Bore (ideas_ag.py, ideas_ao.py, ideas_ap.py). Spent on holes: 31.9 million pounds from 1750 to 1854, nearly as much as on all homes (35.6 million) and more than on all roads (21.1 million). They come in waves for one ore: slate in 1758 (3,100 holes begun, 3.79 million pounds, output of that year 37.0 million), slate again in 1814 (1,103 dry holes, 3.0 million), magnetite in 1773 (1,209 dry), china clay in 1782, 1818 (1,600 dry) and 1832-33 (1,753 dry). The 1758 wave began in April, before Stella taught anything (July), and pushed the miner's wage up twentyfold.

**Cause.** crates/knowing/src/search.rs. Each owner thinks for himself and reckons with the whole need of the country (need_t) as his own. Other holes lower the worth only by the sum of their likelihoods (line 219, 1 + others), which stays small when each is unlikely, and only while they are being bored. A dry hole speaks only of the ground close by. The comment at the head says this 'keeps it from becoming a stampede'; it does not. Slate is the extreme case: 66 beds on the whole planet, wanted by every roof.

**In main.** knowing/src/search.rs is identical in main 0.17.1 and in as-many-as-eat (diff).

**Next.** Let owners learn from everybody's dry holes, as they do of losses elsewhere (22-who-hears-whom): what a district has spent in vain on slate should lower how likely the next owner thinks it. And let what one find would bring be shared among all who are looking for it.

## nobody-can-look-for-coal: Nobody in the game can ever think of boring for coal, because coal is only wanted as fire.
(fault, severity 4, cause read_in_code; known: new)

**Evidence.** Not one of the 18,090 dry holes was for black coal, coking coal, anthracite or brown coal; the list runs from slate (5,050) down to native gold (1). The brown coal field of 94 million tonnes known was struck in October 1841 by a 70 m hole meant for something else, and nobody has dug a tonne since. Coal was asked for in vain in 1850 (12 tonnes) and 1853 (76 tonnes) and nobody went looking. In this region there was no black coal to find, so it changed little here; in a region where coal lies hidden it would decide everything.

**Cause.** crates/knowing/src/search.rs:85-118. An ore that nobody has ever had is worth what the recipes that take it make (by_its_use). The only recipe that takes black coal makes 'coal', which has no price as long as nobody sells it, so the answer is None. That a fuel is wanted for heat or a boiler is not in 'takes' and is not asked. What is asked for in vain is counted for 'coal' and not for 'black_coal', since they are two goods.

**In main.** search.rs is the same in main and in the branch. below.rs in main changes only from which day lodes count.

**Next.** Reckon the worth of a fuel by the fuel it would replace in the same town (what a gigajoule costs there now), and follow a good through dressing to what it becomes. Works already do the first (fire_curve in works/src/demand.rs).

## wind-beats-steam-everywhere: A windmill gives a kilowatt hour for 0.004 pounds anywhere, so steam would lose here even with cheap coal.
(number, severity 3, cause read_in_code; known: new)

**Evidence.** The sum of cost/src/power.rs done again with the prices of all 73 larger towns on the last day at 10 in 100 interest (ideas_y.py), in pounds for a kilowatt hour, middle town: bare hands 0.71, horses 0.26, steam 0.063 (0.003 of it fuel, firewood or peat), windmill 0.0042, water wheel 0.0008. Wind is cheaper than steam in all 73. With coal at half a pound a tonne and an engine at 1,000 pounds, steam wins in 23 of 73 towns; with a windmill at 2,000 pounds it wins in all 73. No works ever waits for wind.

**Cause.** facts/goods/machine.toml, windmill: 'the tower is walls', but the sum for power charges no tower. The mill costs 531 to 630 pounds, about five labourer's years in 1853, where a tower mill of about 1800 cost several hundred to a thousand pounds, twenty years and more of a labourer's wage (from memory). It turns 2,000 hours a year but gives them whenever the works wants them. A river needs a site; wind needs none.

**In main.** cost/src/power.rs and facts are identical in main 0.17.1.

**Next.** Charge the tower where power by wind is reckoned, and let calm weeks stop or slow a works that has only sails, unless it has something beside it. Then coal and steam have the reason they had in life: power that is there when it is wanted.

## ideas-come-on-time: The country is not backward in what it knows: 68 of the 72 ideas due by 1854 are known, and most came within three years of their date.
(works_well, severity 4, cause proven; known: design page 13)

**Evidence.** state 'last' knowing/ideas.json with facts/ideas.json (ideas_h.py): of 268 ideas 72 have a year up to 1854; 68 are known. Missing are only the safety lamp (needs coal), the department store of 1846, the sewing machine of 1851 and wood pulp of 1854. Of the 29 that nobody taught and that came from 1800 on, most arrived within 0 to 3 years of their year (screw lathe 1800, gasworks 1814, water turbine 1827, telegraph 1840), the slowest contour maps after 11 and the penny post after 6. The place is credible too: photography in the town with the most silver, the steamer where most barges are built (56 in 100 of them).

**Cause.** knowing/src/coming.rs: an idea waits for its year, its forerunners and its materials, then for luck. That works as designed.

**In main.** The knowing crate is the same in main but for below.rs.

**Next.** Keep it. On the screen say '68 of the 72 that the world has', not '69 of 240', or every player will think the country stands still.

## what-her-teaching-did: Ideas taught to little Ochreford stayed there for twelve years; the same ideas taught to large Windheath went through the whole country.
(works_well, severity 3, cause read_in_code; known: design page 13)

**Evidence.** Ochreford (town 31) had 129 people in 1755 and 1,379 in 1758; by 1770 all but one of the ideas she brought there were still known in at most two towns. Windheath (town 1) had 7,715 in 1771; after that most were known in 10 towns within 5 to 25 years and in 60 by about 1814 (ideas_w.py). None was forgotten. Used in 1853: chosen seed on 93 in 100 of the field work (98 years early), fertiliser on 58 (83 years early), jennies for 63 in 100 of the spinning, smallpox vaccine by 53, reapers for 34, threshing machines for 20. Never used by anybody: water frame, steam winder, puddling, rolling mill; the first two reached 9 towns and the rolling mill 12, since nobody carries what does not pay.

**Cause.** Spread follows trade, travellers and what would pay (knowing/src/spread.rs, hearing.rs). A small town on the edge meets few.

**In main.** same code

**Next.** Keep it. A hint on the teaching page, how many people from how many towns come here in a year, would tell a player where an idea takes root.

## power-loom-deadlock: The iron power loom would pay many times over by the town's own sum, yet in 32 years no works has used one, and the skill for it fades.
(fault, severity 4, cause suspected; known: taking_up.md (two builders) saw no power loom in any earlier run and that the two sums disagree. The fading skill and the price behind it are new.)

**Evidence.** Known since 1822 in Elmley, in 9 towns by 1854; the towns' own page says it would pay 17 to 77 times over. It does the work of 0 to 0.8 hands in any year (idea_does). Not one was ever made (no price in 104 years). Skill in the middle town 0.19 in 1843 and 0.155 in 1854 (board/known, ideas_al.py). Works say 'unskilled' for 160 hands of 261 and 'too dear' for 66 (iso-run run --ideas on last.world). A loom would cost 434 pounds, 90 in 100 of it the fitter's wage, where a hand loom costs 9 and a weaver's year some 70. In Britain 10 in 100 of cotton cloth was woven by power in 1820 and 95 in 1845 (comparison/reading/ideas.md).

**Cause.** Three things lock each other. Skill grows only in works that do it (knowing/src/skill.rs:105-150) and fades where nobody does. A shop of a few hands cannot use a whole loom (works/src/taking.rs:272-315). And the maker would need fitters at a wage that is stuck (see there). The label 'unskilled' may also mislead: works/src/taking.rs:230-236 asks the second time without the shop's size, so 'too small' can be told as 'unskilled'.

**In main.** knowing/src/skill.rs and works/src/taking.rs are the same in main 0.17.1.

**Next.** Mend the fitter's wage first and look again. If the loom still waits: who tries a new machine first pays for learning, so let the sum of the largest works count the skill it will have after its first years and not the skill of the first day.

## steam-idea-counted-without-steam: The screen counts the high-pressure engine as used by 13,400 hands, though no steam engine was ever built.
(display, severity 2, cause read_in_code; known: new)

**Evidence.** idea_does for high_pressure_engine in 1853: 13,417 hands, nearly all on farms (iso-run run --ideas: 13,725 farms go by it). Steam engines made in all years: none; people in works by steam: 0 in every year. The machine is the threshing set 'threshing_steam', which needs 9 kWh an hour and takes them from the cheapest source, which is wind.

**Cause.** facts/living/herds.toml:611-624 names the idea of the engine but asks for no engine, only for power; cost/src/hands.rs:84 takes power from whatever turns cheapest. The use of an idea is counted by who has taken to the way of working, not by whether its engine stands there.

**In main.** facts and the cost crate are identical in main.

**Next.** A set that is called steam must ask for the engine itself. The same check should go over every helper and plant with 'steam' in its name: 'spinning_mill_steam' also runs on sails here.

## textiles-did-mechanise: Spinning did move from the wheel to jennies and small mills, and cloth a head doubled while the country grew poorer.
(works_well, severity 3, cause read_in_code; known: taking_up.md)

**Evidence.** Made in 1750, 1800 and 1853 (ideas_d.py, ideas_aq.py): cotton cloth 8, 266 and 1,472 tonnes, linen 156, 443 and 1,061; all cloth 0.45, 0.55 and 0.97 kg a head. On the last day (ideas_z.py) linen yarn is spun by 1,850 hands in mills on wind or water and 44 at hired hemp wheels, wool by some 700 hands with jennies and 610 in mills, cotton by some 870 with jennies and 130 on mules. The mule spreads where a mill can be filled and the jenny where it cannot, as in life.

**Cause.** works/src/taking.rs: each works thinks once a year whether a way would pay at its own size.

**In main.** same code

**Next.** Keep it. It shows that the way from knowing to using works wherever the machine can be made at a sane price.

## aluminium-out-of-rubbish: Aluminium comes out of rubbish heaps from 1814 on, in a land that never smelted any: 17,800 tonnes by 1853.
(fault, severity 2, cause suspected; known: new; matter_stays.md is about the ledger that should catch it.)

**Evidence.** The figure 'made': aluminium 2,485 tonnes and scrap aluminium 15,272 tonnes from 1750 to 1853, first in Edraspring in 1814, the year gasworks became known there. On the last day some 15,700 tonnes of scrap lie in stores. Bauxite made in 1853: none. The recipe is 'aluminium.old_aluminium_gathered', dug from heaps. Goods in use that are said to hold aluminium: only water wheels, 0.6 in 100 of their weight, of which 110 were made in all years.

**Cause.** What a good is made of is told by the ways known today (board/stuffs), and among the ways to make a water wheel is one with drawn aluminium rods; so heaps of old wheels are taken to hold it. That explains crumbs and not thousands of tonnes: somewhere on the way from good to scrap to good it grows. I did not find the place.

**In main.** facts and the cost crate are unchanged in main; I did not compare the matter crate.

**Next.** Run iso-run matter --ledger with aluminium on the 1820 world once it is there, and compare what goes into the scrap recipe with what comes out.

- SHE SAID: I increased the richness of the planet. -> partly: The ore slider worked: hematite lies in reach under 14 in 100 of the land, on a planet with usual settings under 4. The coal slider did not: with coal at 4.6 her planet has black coal under 0.07 in 100 of its land, with coal at 1 and everything else the same 0.08. Her region has none, and its card said so.
- SHE SAID: It did not feel heavily industrialised; making things at home was still the major component. -> right: Works had 30,600 hired hands in 1853, 2.2 in 100 of the 1.36 million at work. Of the income a head of 51.6 pounds 27.6 came from people's own business, fields and benches included, and 7.4 from wages.
- SHE SAID: Lots of works were not up to capacity and just sat there on the land. -> right: Used capacity was 5 to 11 in 100 from 1770 on, and on the last day the plant in the middle had 0.2 hired hands. From my side only this: 301 million pounds went into those plants, so it was never capital that kept the country from industry.
- SHE SAID: After 50 to 100 years it settled into a fairly stable state. -> partly: For machines and works it is true: the count of hands in works, the shares of wind, water and hands and the idea of each trade hardly move from 1820 on. But that is standing still while the number of people grows by 45 in 100, so the share of works falls from 3.7 to 2.2 in 100.
## Oddities
- What an idea would pay is shown with mad figures: alkali works up to 524,513 times over, the machine shop 962,728 times, the cotton gin 800,611 times (iso-run run --ideas on the last day). Somewhere a gain is held against a price of next to nothing.
- A horse costs 92,000 pounds in 1853 (56 in 1760) while rearing one would cost 50. Only 40 were sold in 1853. No works is driven by horses, and power by horse costs 0.26 pounds a kilowatt hour in the middle town. The mad price of horses is known (mad_prices) and is still there in 0.17.0.
- Nobody in the country is an engineer (0 people) and the number of students is 0 in every year from 1770 to 1853, yet the ideas 'engineering school' and 'monitorial school' are shown as used by all 2.8 million people. Such ideas count as used by hearsay alone.
- The list of ways to build a steam engine includes one with gold wire in the boiler (76,000 to 110,000 pounds) and one with silver wire, beside iron. Substitutes for iron plate are taken from every metal that can be drawn.
- 3,362 work contracts with firms whose works were cleared away long ago still stand in the books with 0 hours a day, some from 1754 (board jobs of the last day).
- A steam spinning mill (spinning_mill_steam) runs on a windmill or a water wheel in every case: 106 linen mills on wind, 14 on water, none on steam.
- Works lack a crumb of canned food more often than anything else: 735 canning works for 970 tonnes a year.
- Miners have a bench hour of 0.003 pounds and ask 1.5 pounds for an hour of mining. No works had a miner at work on the last day; the 218 hours a day that were paid went to building sites.
- The iron power loom is listed as known in 9 towns, steam winder and water frame also in 9. The number goes up and down (9, 7, 8, 9), so towns lose it when they vanish and others learn it again.