# look: land

## The story

The first morning (1 January 1750) was laid out with 775,000 ha of ploughland, of which 565,000 ha were sown, and 314,000 ha of "orchard", for 651,000 people. In that first year the fields bore 703 thousand million kilocalories of corn. Only 174 were eaten as corn; even with seed, fodder, workshops and rot added, some 430 were used. Stocks doubled, a million kilocalories of wheat fell from 417 hours of wages in the plan to about 81, and the ground meant for crops went from 583,000 ha to 257,000 ha by December 1751. So the first half of the fall is a wrong first day.

From 1756 corn became dear again (wheat 405 hours a million kilocalories in 1760), and yet the fields went on falling, to 277,000 ha (3.2 in 100 of the land) in 1760. They hardly moved until 1772, because farmers held the wages of the day against ten-year-old prices while money lost its worth. Pasture and common shrank from 2.37 to 1.52 million ha by 1775, and wild and idle land peaked at 6.7 million ha in 1772. Horses sank from 38,000 in 1750 to 3,100 in 1780 and 152 in 1830, and in 1854 teams did 2.4 in 100 of the ploughing.

From 1772 the fields grew by about 1.7 in 100 a year, to 1.26 million ha in 1853. People grew as fast, so there were 0.40 to 0.45 ha of standing crops a head from 1760 to the end, and about 5 ha to each hand on the land in 1750 and in 1853 alike. Fallow fell from 27 to 12 in 100 of the ploughland, and hectares bore more food, mostly because oil palms came to 219,000 ha.

Over the same decades landlords' leases piled up to 973,000, over 2.2 times the land that is farmed. The purses of many great farms ran dry, and in 58 of 76 towns a list of unworked clearing jobs forbade anybody to break new ground. By 1853 there were two kinds of country. Towns like Edraspring (155,000 people, 16,000 hungry) had no wild hectare left within 20 km. Towns like Crosshaven had 29,000 ha as good as their fields lying in forest, and nobody may touch it.

## clearing_gate: In 58 of 76 towns nobody, not even a family with idle hands, may break new ground, because the great farm there has an old list of clearing work that it has no hands to do.
(fault, severity 5, cause proven; known: .claude/reports/fifty_judge.md and fifty_investigation.json (25 December 2026) found the rule and judged it small (made a head x1.05 after six to eight years). OPEN.md does not have it. New is how far it goes in a hundred years: from no town in 1749 to three towns in four.)

**Evidence.** State of 16 June 1854 (land_11_busy.py, land_13_backlog.py): the list ('backlog') is longer than 40 days of hired hands in 58 of 76 towns, which hold 73 in 100 of the farmed land. In December 1843 it was 47 of 74 towns and 56 in 100. The lists add up to 147 million hours (131 million in 1843). Reedfell has 4.1 million hours on its list and hires 162 hours a day, which is 70 years of work; Hollowferry's list is 2,568 days long, Crosshaven's 1,381.

Good flat land (board soil above 0.4, slope under 0.2, within 20 km of the market) is wild or idle on 1.3 in 100 of its area in the 18 open towns and on 18 in 100 in the blocked ones; the town medians are 0.2 and 7. Of 226,000 ha of farmable wild land within 20 km of a market, 221,000 lie in blocked towns (land_33_wild.py).

Trial with her own world and no change of code: 30 days from last.world as it is, and with --given fields::given::BACKLOG_DAYS=100000000 (land_run_busy.sh). In that one month 67,000 ha more were broken: 42,000 pasture, 10,000 plough, 10,000 orchard, 4,000 planted. A twelfth of the farmers decide in a month.

Against it as the cause of hunger: fields grew as fast in blocked towns as in open ones from 1844 to 1853 (10.9 and 10.0 in 100), and as many starved per 1,000 people (5.8 and 5.5), since the open towns are simply full (land_24_blocked.py).

**Cause.** crates/fields/src/choose.rs:925 and 944: `busy = backlog > hands * BACKLOG_DAYS`, where hands are only the hired hands of the great farm, and then every turn from wild, idle or wood is skipped for all tracts of the town. crates/fields/src/ground.rs:93 puts all hours of clearing on the great farm's list, although families hold 76 in 100 of the ground (only marl is divided by `own`). The ground is turned at once and the hours are owed. The great farms do 1.3 in 100 of the 'other' work asked of them each day, so the list never shrinks. BACKLOG_DAYS has no source ('Chosen').

**In main.** Yes. choose.rs is the same file in 0.17.0, in main 0.17.1 and in piece/as-many-as-eat (compared with diff).

**Next.** Whoever clears is held back by his own free hours. Divide the hours of clearing by who holds the ground, let ground bear only when it has been worked, and drop the town-wide gate. Land families have about 0.68 million idle hours a day (some 210 million a year); clearing all the near free land would take 29 to 93 million. The trial above gives clearing away for nothing, so it is no mend.

## old_pounds: Farmers decide what to plough by the prices of the last ten years in the pounds of then, and pay wages in the pounds of today, so in an inflation they give up fields while bread is at its dearest.
(fault, severity 5, cause proven; known: fifty_judge.md, 'Farmers hold today's wages against prices remembered in old pounds': judged likely for the dead and refuted for the flat line of output. Not in OPEN.md.)

**Evidence.** Corn cost 2.6 times as many hours of wages in 1760 as in 1752 (mean of eight crops, land_18_oldmoney.py), and the fields still fell from 512,000 to 277,000 ha. Worked out by the rule in the code, a farmer reckoned with 54 in 100 of the price corn fetched in 1757, 32 in 1758, 26 in 1760, 47 in 1766 and 68 in 1780. Only from about 1790 do the two agree.

Trial from again/1755.world for two years, without change of code (land_run_old_all.sh): once as it is, once with --given judging::SPELL=1000000, so that everybody trusts the price of the day. Land under crops was 382,000 and 478,000 ha in 1755, and 368,000 and 512,000 ha in 1756 (+39 in 100). The run as it is follows her own game to within about 1 in 100. Deaths by hunger were no fewer (1,024 and 1,162 in 1756). The given also changes how barns and merchants reckon, so the size is rough and the direction is not.

**Cause.** crates/fields/src/choose.rs:415 with `years` set (settle, move_ground) uses crates/judging/src/ahead.rs:65 `from_then_on`: about five sixths of the weight is `usual`, the mean of WareLine.long over judging::REMEMBERS = 10 years. Work is counted at tf.wage of this week. Nothing brings the remembered price into today's money. The price level went from 316 in 1755 to 2,042 in 1770.

**In main.** Yes: choose.rs and crates/judging/src are unchanged in main 0.17.1 and in piece/as-many-as-eat.

**Next.** Remember a price together with the wage of its time and bring it to today by that. Every long decision that reads `Ahead` has the same question (orchards, woods, works, houses), so mend it where the memory is kept and not in the fields alone. What makes the money lose its worth is another matter (OPEN.md line 17).

## first_day_twice_the_corn: The first fall of the fields does come from the first day being laid out wrong: the country opens sowing nearly twice the corn that it uses.
(fault, severity 4, cause proven; known: OPEN.md 59, 112, 164 to 170 and 199 to 202 describe the rule and that it cannot be taken out yet. That it halves the fields of a large region in two years is new.)

**Evidence.** iso-run food from 1749.world for 24 months (land_out/food_1749.txt). Corn in thousand million kilocalories in 1750: reaped 703, eaten as corn 174, sown 68, fed to beasts and teams 79, workshops and benches 55, rotted 45; stocks rose from 261 to 536. All food in store went from 461 to a peak of 1,016 in May 1750.

Pounds for a million kilocalories of wheat: 2.25 in the plan, 0.93 in March 1750, 0.87 in December. Hectares meant for crops: 583,000 in January 1750, 417,000 in December, 257,000 in December 1751. Every one of the 28 towns but Aldwinbrook, Darkmoor and Stonefield lost 40 to 80 in 100 of its cropped land by 1760, which speaks against any local cause (land_07_first.py).

**Cause.** crates/fields/src/open.rs:1101 calls held::sows_the_rest, which sows every field up to seven tenths with bread for 'the barn, the beasts and a worse year', on top of what as_wanted found to be wanted. So prices fall far below the plan's on which all the ploughland was laid out (choose::lies), and that land then no longer pays.

**In main.** open.rs is unchanged in main 0.17.1 and in piece/as-many-as-eat.

**Next.** Let the plan have a line for what a farmer sows against a bad year, price it, and lay out only as much ploughland as is then sown. OPEN.md 168 says the same: that line has to come before the rule can go.

## ground_let_twice: Landlords have running leases over 7.15 million hectares where only 3.29 million are farmed, and the farms owe three and a half times the rent that they collect.
(fault, severity 4, cause read_in_code; known: fifty_judge.md, 'The same field is let twice and poor towns are never measured' (not decided, small in the first eight years). Not in OPEN.md or SPEED.md.)

**Evidence.** All running farm leases read from deals.json by a stream (land_30_let.py). June 1854: 973,000 leases from farms to groups, 7.15 million ha let where 2.90 million should be by let_share; December 1843: 735,000 leases and 6.35 million ha. 64 of 76 towns let more than they farm: Reedbury 15.9 times, Upper Garham 7.6, Hollowferry 3.0. Eelwaters has 43,405 leases to 266 landlords.

Rent due from farms is 2.48 million pounds a month, against 0.70 million due from families, in a country with 40.7 million pounds of coin; a lease has missed 25 payments on the mean. These leases are 975,000 of the 2.67 million running promises, 36 in 100, so they weigh on every day and every save.

Where the farm's purse is empty its clearing list is long: rank correlation -0.66 between coin and days of backlog over the towns, and -0.80 between how much of its work the farm does and the backlog (land_31_farmcoin.py). Hollowferry's farm has 106 pounds, owes 79,900 a month and hires 192 hours a day for 18,300 ha.

**Cause.** crates/fields/src/owners.rs:336 `let_afresh`: when ground is let anew only one old lease of that landlord is made smaller, and if that is smaller than the new one the rest is let twice. And `month` measures leases again only when the farm has more coin than its reserve (`landlords` stands in the else branch), so poor towns are never put right. That the empty purses are why the great farms hire so few, and so why the clearing list grows, is my suspicion from the correlation and not proven.

**In main.** Still in main 0.17.1. Mended in piece/as-many-as-eat (owners.rs is the only file of crates/fields that differs there).

**Next.** Take these two mends of the waiting branch into main now, by themselves. A landlord should have one lease in a town that grows and shrinks, and never thousands. Then count promises and hired hours again after fifty years.

## plough_back_to_spade: Horses die out, and by 1843 teams do only about 2 in 100 of the ploughing: a country of 1.26 million hectares is dug by hand.
(fault, severity 4, cause read_in_code; known: OPEN.md 27 to 44, 'A horse at a mad price': six causes mended in 0.16.2, which is in the game she played. This seventh, that horses starve in families' yards, is new.)

**Evidence.** Horses in all stores: 38,100 in 1750, 28,600 in 1760, 9,500 in 1770, 3,100 in 1780, 369 in 1800, 152 in 1830, 233 in 1853. Price: 9 pounds in 1750, 846 in 1770, 170,000 in 1790, 92,000 in 1853, which is 836,000 hours of wages (land_27_horse.py). Mares on the land: 13,596, then 506 in 1854 where 3,667 are wanted.

Part of the ploughing done by teams, weighed by town: 0.023 in 1843 and 0.024 in 1854; of the teams that farms mean to use 2 to 4 in 100 are there (land_35_tools.py). An ox costs only 48 pounds, but beef cattle on the land went from 286,000 to 13,100, so few steers are left to break.

In 1854 the families' beasts get 2.8 in 100 of the corn they want (median town), the great farms' beasts all of it. A horse is reckoned to live on 65 in 100 grass, so where families hold the ground it is fed at 0.65; the mean of all horses is 0.81. By the rule that costs them 24 in 100 a year in deaths by starving (land_28_starve.py), and a horse would need some 140 pounds of oats a year.

**Cause.** crates/fields/src/held.rs:281-306: the families' bin for beasts is filled only out of the tail of what they thresh themselves, and only when the house has more corn than its own bread (`s.over`); all beasts share it alike, and families never buy oats, whatever the beast is worth. crates/fields/src/grow.rs (beasts): births go with the square of how well a herd is fed, and under 0.85 a hundredth of what is lacking dies each day. Why horses fell so fast from 1756 to 1770 I read only in part: hay went from 54 to 1,440 hours of wages a tonne by 1757. Why cattle gave way to goats I did not follow.

**In main.** held.rs of main differs only in what it tells the board. The bin is the same, also in piece/as-many-as-eat.

**Next.** Let whoever keeps a beast feed it as long as the feed costs less than he would lose with it, out of his own corn or from the market, by the sum the great farms already go by (fields/feed.rs). Then look at cattle against goats.

## full_land_no_better_hectare: Where the towns can clear, the land is truly full: a hundred years bring no more hectares a head, no more hectares a hand and hardly better tools, and the towns with least land a head go hungry.
(open_question, severity 4, cause unknown; known: ROADMAP.md 0g ('nobody gets more out of a hectare'), found on small regions. Seen here over 104 years and 76 towns.)

**Evidence.** Standing crops a head: 0.40 ha in 1760, 0.41 in 1780, 0.39 in 1800, 0.41 in 1820, 0.45 in 1853. Hands to a hectare of crops: 0.18 in 1750 and 0.20 in 1853, so about 5 ha to a hand throughout. Corn made a head and day, net of seed and fodder: 1,146 kcal in 1755, 1,172 in 1800, 790 in 1853. What keeps people alive is palm oil: 1,003 kcal a head and day used in 1853, on 219,000 ha of palms.

By town in 1853: with under 0.36 ha tilled a head 7.8 in 100 are hungry and 14.8 per 1,000 starve; with over 0.50 ha 0.9 in 100 and 4.3 per 1,000 (land_25_food.py, land_36_yields.py). Edraspring: 155,000 people, 16,080 hungry, no wild hectare within 20 km, 698 hours of work a year on each of the families' hectares.

**Cause.** People grew by 1.4 in 100 a year from 1750 to 1853 and fields by 1.7 from 1772 on. Teams vanished (see plough_back_to_spade), and fertiliser came only in the 1840s (17,000 t in 1853). Why nobody gets more out of a hand's hour I did not find.

**In main.** Nothing in crates/fields of main or of piece/as-many-as-eat touches it; the branch changes how readily people marry, which is the other side of the same sum.

**Next.** Mend the gate, the old pounds and the feeding of draught beasts first, live a hundred years again, and only then ask what is missing in the hectare: teams, rotation, dung.

## fields_without_seed: One hectare in ten that farmers mean to sow lies bare each year, above all rice and rye for which nobody has the seed, and the same fields stay bare for at least ten years.
(fault, severity 3, cause read_in_code; known: OPEN.md 24 (seed for spring sowing dear and scarce) touches it; the standing bare fields are new.)

**Evidence.** Last harvest of every field (fields/lately.json, land_32_seed.py): 76,800 of 755,900 ha meant were not sown in the year to June 1854, 53,800 of 657,200 in 1843. Rice: 75 in 100 bare in 1854 and 73 in 1843 (15,300 of 20,300 ha); rye 38 and 33; cassava 20 and 18. Rice seed in June 1854: 650 t wanted, 142 t in the families' lofts, and in most rice towns none at all. The rent reckoned for such a field is high all the same: tract 7791 near Aldwincrag has 84 ha for rice and nothing else, at 12,650 pounds a hectare.

**Cause.** crates/fields/src/seed.rs `sow_others` hands ground without seed only to another crop of the same tract that is sown within 200 days and has all of its own seed; 554 of the 2,058 tracts with much rice have nothing else in their plan. `to_be_had` keeps a crop in the plan as long as a hectare of it stands anywhere in the town. choose.rs reckons the harvest as if all of it were sown. Why rye lacks seed I did not follow (it bears some 0.7 t and takes 0.165 t of seed a hectare). Cassava takes no seed, so its bare fifth has another reason.

**In main.** seed.rs of main differs only in what seed may cost (no_echo). sow_others and to_be_had are the same.

**Next.** A farmer who could not sow a crop last year reckons with that when he plans it again, and sows something else before the season is over.

## orchards_without_trees: On the first day 272,000 hectares are called orchards on which not one tree stands; a quarter of the 'fields' of 1750 were never there.
(fault, severity 3, cause read_in_code; known: OPEN.md 1024 says that the orchards of the first day are mended in part only; the size is new.)

**Evidence.** State of the evening before (land_15_orch.py): 314,000 ha of orchard ground on 4,638 tracts, trees on 41,700 ha of it; 3,628 tracts with 272,300 ha have none. The figure `fields` counts plough and orchard, so 10.7 in 100 for 1750 has them in it. The farmers then plant oil palms there: 18,600 ha of palms on the first morning, 126,700 in December 1750, and 72,600 again a year later (food_1749.txt). In years when nobody yet reaps from them, that work is lost.

**Cause.** crates/fields/src/choose.rs `lies` gives ground to ORCHARD by what the best tree would bring at the plan's prices, without asking how much of its fruit is wanted. crates/fields/src/open.rs:712-719 (as_wanted) then hands out trees only until the wanted tonnes are reached and leaves the rest with `trees: None`.

**In main.** open.rs and choose.rs are the same in main and in piece/as-many-as-eat.

**Next.** Lay out orchard ground only as far as somebody wants what grows there, as with corn, and leave the rest pasture or wild. Read `field_land` (standing crops) and not `fields` when a year is judged.

## wild_is_mostly_mountain: That 55 in 100 of the land is wild is mostly right: four fifths of it is too cold, dry, wet or steep, and only 11 in 100 of the land could be farmed and is not.
(number, severity 3, cause proven; known: new)

**Evidence.** land_33_wild.py, June 1854: 4.79 million ha wild or idle. Taken away one after another: colder than 5 degrees on the year's mean 1.79 million, under 250 mm of rain 0.76, over 4,000 mm 0.92, steeper than 0.3 0.38. That leaves 939,000 ha, 10.8 in 100 of the dry land, beside 1.26 million ha that bear crops. 421,000 ha of it have better soil than the middle field. 226,000 ha lie within 20 km of a market.

The region is not hot as a whole: mean height 2,040 m, mean of the year 11.5 degrees (tracts from -35 to 27). My limits are round numbers and the crops' own limits are softer.

**Cause.** The region holds high mountains, desert and rain forest. What keeps the 226,000 ha near markets wild is the gate of clearing_gate: 98 in 100 of them lie in blocked towns.

**In main.** Not a matter of code.

**Next.** Give the record a figure 'could be farmed and is not', or show wild land by why it is wild; 'share wild' by itself misleads whoever looks for spare land.

## rent_mean_misleads: The mean rent says nothing: in 1850 a single tract makes two thirds of the region's figure, because one ton of cabbage at a mad price sets the rent of a field for a year.
(display, severity 2, cause read_in_code; known: The mad prices of crumbs are in OPEN.md 27 to 44. That they reach the headline rent is new.)

**Evidence.** land_20_rent_years.py: the mean goes 28, 224, 27 pounds a hectare in 1849, 1850, 1851, the median 10.2, 9.8, 10.4. In 1850 tract 3078 near Cypresshurst stands at 7.45 million pounds a hectare; in June 1850 vegetables there cost 9,792 pounds a tonne and manure 10,240, some 150 and 800 times the usual. In June 1854 the dearest hundredth of the farmed land makes 42 in 100 of the mean, and 5 in 100 of it has a rent below nought (down to -1,384), mostly by what horses cost.

Median rent in money: 0.06 in 1750, 3.7 in 1770, 18.1 in 1830, 9.2 in 1853. Prices rose fiftyfold, so in goods it is about three times that of 1750. The '1.5 hectares' in the first look is `field_size`, the size of one field; a hand works about 5 ha.

**Cause.** crates/fields/src/choose.rs `settle` writes v.rent from the prices of the farmer's day; crates/record/src/list/ground.rs takes the mean weighed by area.

**In main.** The same code. 0.17.1 has fewer echoes of merchants; whether cabbages still go mad I did not try.

**Next.** Show the median, or what tenants really pay in a year, and keep the farmer's hope for the tract's card.

## rings_and_soil_work: Rings round the towns, soil, fallow and yields behave as they should without anybody having written them down.
(works_well, severity 3, cause read_in_code; known: new for so large and long a game)

**Evidence.** Rent, June 1854 (land_19_rent.py): the median falls without a break from 18.7 pounds a hectare within 1 km of the market to 10.9 at 5 to 10 km, 8.6 at 25 to 30 and 5.9 beyond 75 km. Fields and orchards fall from 57 to 27 in 100 of the farmed land and pasture rises from 34 to 67. Vegetables stand 2.8 times as thick within 3 km as at 20 to 30 km, clover nine times, and sheep keep farther out than goats and cows (land_34_rings.py). Farmland near towns is not given up: idle land is about 1 in 100 within 5 km.

Hectares that are reaped give credible crops (June 1854, t/ha): barley 1.0, wheat 0.72, rye 0.72, maize 1.04, oats 0.88, millet 0.59, groundnuts 0.72, against 0.8 to 1.5 for corn in Germany and England about 1750. Fallow went from 27 to 12 in 100 as roots and clover spread; plant food in the ploughland sank only a little in 104 years (nitrogen within reach 59 to 52 kg/ha) while the store of old dung doubled (55 to 127 kg).

**Cause.** choose.rs asks of every use what a hectare leaves after the way, the work and the soil; soil.rs counts nitrogen, phosphorus and potash and the slow mould of dung.

**In main.** Yes, unchanged.

**Next.** Keep it. The rings are flat, since nine tenths of the people live among the fields and eat what they grow; they should sharpen by themselves if towns grow.

- SHE SAID: The first years are the economy adjusting itself since it does not begin near an equilibrium. -> right: On the land it is plain and has a cause: twice the corn that is used is reaped in 1750, and the ground meant for crops is more than halved in two years. But the adjusting overshoots. From 1756 to 1772 the fields lie far too low because farmers reckon in old money, so it is not only a search for balance.
- SHE SAID: After 50 to 100 years it settled. -> partly: Land a head stays at 0.40 to 0.45 ha from 1760 on and median rent moves little after 1800. Under that calm things run away: leases 735,000 in 1843 and 973,000 in 1854, unworked clearing 131 and 147 million hours, hungry people 24,000 in 1820 and 114,000 in 1853.
- SHE SAID: There was some rent. -> partly: Rent is there and falls with distance as it should. But much of what stands in the books is owed for ground let two or three times over, and is mostly never paid: farms owe landlords 2.5 million pounds a month and get 0.7 million from families. Her own laws weigh in: she fenced the commons (day 359, 25 December 1750), which made 1.09 million ha of common into pasture and is one reason why nine tenths of the farmland has a landlord, and from day 2164 she gave the rent of land to everybody by head.
- SHE SAID: Not heavily industrialised. -> right: Seen from the fields it could hardly be: a hand works about 5 ha in 1853 as in 1750, ploughs nearly always without a team, and seven people in ten live from the land.
- SHE SAID: Population grew. -> right: From 651,000 to 2.84 million, 1.4 in 100 a year, and the fields grew only as fast. So nobody has more ground, and the growth ends in hunger wherever the plain is full.
## Oddities
- Leofwater, a market founded in November 1852 with nobody living in it and no parish relief, lost a fifth of its 33,400 people within a year: 6,040 starved in the twelve months to June 1854, and its 3,236 for 1853 are 18 in 100 of all the hunger deaths of the region in that year.
- Town names are given twice or more: Torkraal stands for three towns, and Ashgorge, Weatherstead, Kingfisherwood, Agaterock, Little Parrotclearing, Great Brightmoor and New Redmoor for two each. Whoever adds up by name mixes them.
- The state's foresters keep 456,000 ha of wood in June 1854, 5 in 100 of the dry land; no farmer may clear it, and nobody weighs it against bread (choose.rs, keeps_a_wood).
- Palm oil gives 1,003 of some 2,500 kilocalories used a head and day in 1853, more than all grain together; whether people would eat 110 g of it a day nobody asks.
- Of 1.99 million people in land families in June 1854 almost none are hungry; the hungry are those who live from shop work, savings and business. In that month hunger is a matter of buying bread and not of growing it.
- Families' hoeing: in 1843 a third of the weeding on their fields was not done (great farms half), in 1854 a quarter, while land families had two thirds of an hour a day idle for each grown person.
- held.rs `feeds` asks whether a food crop is known in town 0 (Ebonybay) for the whole country, so one town's knowledge decides which crops feed families everywhere.
- About 30 in 100 of what families thresh may go to the beasts as tail corn, a share marked 'a guess' (TAIL_CORN).
- 30,000 carts and 8,000 seed drills lie in stores in 1853 with hardly a beast to draw them; a cart costs 1 pound in 1853 and 98 in 1780.
- The farm wage of 1758 stands at 0.102 pounds an hour between 0.029 in 1757 and 0.056 in 1760; not looked into.
- The great farms' purses hold 1.2 million pounds together, but Hollowferry's has 106 and Orchidford's, which owes its landlords 1.13 pounds a month for 63,900 ha, has 36,600.