# gap: silver

## The story

On the evening before the first day a labourer earned 0.0054 pounds an hour and a tonne of silver cost 254 pounds to make in the middle town, while the mint gives 8,797 for it. In 25 of the 28 towns the villagers had a place to dig silver ore where the hole measured 0 cubic metres, as if nobody had touched it before 1750. From 1750 to 1753 coin rose only from 3.1 to 5.2 pounds a head, and in these quiet years most of the damage to the fields was done: they fell from 704,000 hectares in 1750 to 386,000 in 1755 and 304,000 in 1761. The flood came from 1754 to 1759, when villagers made up to 870 tonnes of silver a year (1756), and coin stood at 35.7 million pounds, or 46.6 a head, in 1760. The same 200 by 160 km of her country with usual ore also begins to coin, but there it is over by 1756 at 5.2 pounds a head. With her ore the same rectangle stood at 14.8 pounds a head in 1758 and was still climbing. So her setting makes the size of the flood, and the cheap hours in the facts make it possible at all: planet 5 with usual ore more than tripled its coin by 1761 and had not stopped. In 1758 prices in the rectangle stood at 220 with her ore and 140 with usual ore (1750 = 100), and an hour of labour at 0.019 against 0.010 pounds, but the fields were nearly the same, 82,600 against 86,800 hectares. Up to 1758, then, the silver explains most of the rise of prices and wages and hardly any of the loss of fields. The digging ended about 1760 for two reasons: a spade reaches only 10 metres, and hired pits could not pay a miner's hour that the slate rush of 1758 had driven to 1.58 pounds. From 1760 to 1780 hardly any new coin came (35.7 to 39.9 million), yet prices tripled again, because coin that had lain still went round three times as fast. From then to 1853 coin stayed near 40 million, although over nine tenths of the rich ore is still in the ground, so the flood can come back once a miner's wage is a normal one.

## her-ore-makes-the-flood: With usual ore the flood in her country would have ended by 1756 at 5.2 pounds of coin a head; with her ore setting of 4.69 the same ground passed 14.8 in 1758 and her whole country reached 46.6 in 1760.
(number, severity 5, cause proven; known: The brief suspected that part of it is her setting; the size is new. OPEN.md:18 suspects the silver on planet 5.)

**Evidence.** The critic's two runs on the same 200 x 160 km, both on his shelf (planets 050dea29 and eb087aac) and both now finished to the end of 1758: other/critic/silver_1.txt and silver_4.688644707202911.txt, laid side by side by py/silver_q1_compare.py. Coin a head, ore 1 / ore 4.69: 1750 3.22 / 3.16, 1754 4.84 / 4.69, 1756 5.27 / 6.59, 1757 5.23 / 9.26, 1758 5.19 / 14.81. Silver made in tonnes a year: 27.5 / 6.8 in 1752, 3.5 / 26 in 1755, 0.5 / 114 in 1757, 0.9 / 163 in 1758. Deflator in 1758 (1750 = 100): 140 / 220. An hour of a labourer: 0.010 / 0.019 pounds. The end of the run with her ore was not reached. In her full game 2,827 t of clean ore came out of beds inside this rectangle by 1854, some 13 million pounds of coin (py/silver_q1_inner.py). Each run is one luck only.

**Cause.** The setting multiplies the number of beds of ore (crates/planet/src/beds.rs:203). Up to 1754 both countries coin alike, because then hands and buyers set the pace. After that it counts how many outcrops are left to go to once one pit is 10 m deep (crates/matter/src/spine/lodes.rs, Way::Gathered, 0 to 10 m).

**In main.** The same: beds.rs, lodes.rs, commons.rs, ores.toml and metal.toml are byte for byte alike in 0.17.0, main and as-many-as-eat (cmp).

**Next.** Judge nothing about a usual country by the money of this game between 1754 and 1780. Do not limit the setting: with right hours more ore would mean more silver but no windfall of forty times.

## fields-go-without-the-flood: The fields are lost just as fast without the flood of silver, so the silver is not what emptied the land in the first years.
(fault, severity 5, cause suspected; known: It corrects the critic's point 3 and the brief, which let the coin drive the fields given up. Twice the corn on the first day and the old pounds are known from the first round.)

**Evidence.** The rectangle with ore 1: 145,500 ha in 1750, 82,400 in 1755, 86,800 in 1758 (minus 40 in 100). With ore 4.69: 142,000, 85,900, 82,600 (minus 42). In her full game 704,000 ha in 1750, 386,000 in 1755, 304,000 in 1761: 79 in 100 of that loss had happened by 1755, when the flood was only beginning (counted from 1751 it is 66 in 100; py/silver_q1_fields.py). On planet 7, where coin stays flat at 0.55 million pounds, fields fell from 99,700 ha in 1750 to 81,600 in 1756 (another session's run, scratch/engines/runs/wage1-7-1-1750.csv, a slightly different program). An hour of labour doubled in all trials, also where hardly any coin was struck: 0.006 to 0.010 or 0.011 pounds in my trial on planet 5. Not tested: grass, which fell from 27 to 17 in 100 of her region between 1758 and 1775, after the flood, and bread, of which a tonne of wheat cost 337 hours of labour in 1754 and 2,316 in 1761.

**Cause.** Suspected, from what others found: the first day sows 1.7 times the corn that is used, and farmers hold today's wage against old prices. Wages double in the first two years of every country I looked at, and that alone would be enough for it. I did not follow the farms' own sums.

**In main.** Not looked into on the side of the farms.

**Next.** Look for the cause of the doubled wage of 1750 to 1752 in a country without silver, planet 7 or planet 5 with the other hours. It is a separate fault, and mending the silver will not cure it.

## silver-hours-far-too-few: By the facts a tonne of silver takes 34,000 hours of hands from rich ore near the surface, where the richest mine of the world took about 94,000 and a good Freiberg mine about 600,000.
(number, severity 5, cause proven; known: The first round gave 17,000 hours for the ore and a figure for Potosi from memory. The source and the reason are new.)

**Evidence.** Recipe argentite.outcrop for rich ore: 16,993 hours a tonne of clean ore (py/silver_q1_ways.py); 1.9 t of it and 2,000 hours of melting make a tonne of silver. That is 15 hours for each tonne of rock. Source: A. von Humboldt, Political Essay on the Kingdom of New Spain, vol. 3, London 1811, pp. 201-204, read through a web tool in the scan archive.org/details/politicalessayon03humb. Valenciana: 3,100 workers, 360,000 marcs, 720,000 quintals of ore a year, that is 82.8 t of silver, 37 workers a tonne, some 234 hours for a tonne of ore. Himmelsfuerst near Freiberg: 700 miners, 10,000 marcs, 14,000 quintals, that is 2.34 t, 299 miners a tonne, some 2,040 hours for a tonne of ore. District of Guanaxuato 1803: 5,000 people for 500,000 to 600,000 marcs. The scan is garbled in places, but quintals times ounces give the marcs. Hours a year are mine: 2,500 in Mexico, 2,000 at Freiberg (five days a week by Humboldt p. 247, eight hours a day from memory). Freiberg as a whole gave about 6,000 kg a year early in the 18th century and 11,500 about 1800 (weltkulturerbereise.de/bergbaugebiet-freiberg); 4,700 miners about 1750, seen only in a search summary, would make 1.6 million hours a tonne. A Freiberg miner earned 4 to 4.5 livres a week (p. 247), about 0.0043 pounds an hour, so the mint price bought some 2 million of his hours: there silver just paid.

**Cause.** facts/goods/metal.toml:4851-4875 reckons 4.84 hours to break and 4 to wash a tonne of rock at the surface and 13 in a shaft, as if a vein were a quarry. The barren rock beside a narrow vein, the galleries and the sorting are missing. The program knows how thick each bed is, but only an open pit asks for it (crates/matter/src/spine/lodes.rs:420-423, all other ways: `_ => leaner`). At the surface without powder the rock even breaks twice as fast as in a shaft with powder. The richness is not at fault: rich ore here holds some 500 g of silver a tonne, Valenciana's had 2,500.

**In main.** The same in main and in as-many-as-eat (metal.toml and lodes.rs are byte for byte alike).

**Next.** Write hours for veins from these two mines instead of from rock by the tonne, the same for the other metals that lie in veins (tin, copper, lead, gold, quicksilver), and let the rock to be broken depend on how thick the bed is.

## right-hours-end-the-flood: With the hours of a Freiberg mine the flood does not come on planet 5, and the country begins and lives as before; that is the simplest right mending.
(missing, severity 5, cause proven; known: The first round proposed old workings first and looking up the hours second. I would turn that round.)

**Evidence.** My trial: a copy of the facts in other/silver/facts_hours with argentite.outcrop times 17.5 and argentite.shaft times 8.5 (about 600,000 hours a tonne of silver), read with --facts, planet 5, 120 x 160 km, one luck, 1750 to 1756 (other/silver/p5_hours.txt, beside p5.txt). Coin: 879,000 pounds in 1750 and 897,000 in 1756, where the usual facts gave 950,000 and 1.95 million. Silver made: 0.5 to 2.1 t a year instead of 14 to 46. A tonne cost 3,085 to 3,997 pounds instead of about 1,600. People were the same, 329,300 and 330,700 in 1756. The other ways, by py/silver_q5_table.py at the wages of the first evening: old workings alone would not do, since a shaft to 150 m in rich ore costs 1,235 pounds a tonne of silver and one below 400 m in ordinary ore 2,882, so works would dig what villagers no longer can (I guessed 0.01 pounds for a kilowatt hour). Fewer beds would only end it sooner. First prices that fit the mint would need 0.26 pounds an hour for a labourer, 47 times his wage. Still open: even with these hours silver costs less than half of what the mint pays, and I do not know why so little is dug then.

**Cause.** The country of the first day is laid out without asking whether silver pays at the mint: the only use of the mint price is in crates/state/src/treasury.rs, and nothing in the plan of the first day reads it (searched in works/usual.rs, works/open.rs and board/opening.rs).

**In main.** Nothing of it is there. treasury.rs in main differs only in how the government stands.

**Next.** First the hours, by sources. Then let the old country have dug every outcrop near its towns down to where the next tonne just pays at the prices of the first day; unsettled land keeps its rich outcrops, as Mexico did. Last a check on the first evening: the best silver mine at work may earn no more than other trades. In that order, for with today's hours old workings would have to empty beds more than 400 m deep.

## nobody-dug-before-1750: The old country has never dug its silver: on the first evening the ore of the richest class lies open near 25 of 28 towns with no hole in it.
(missing, severity 4, cause read_in_code; known: The first round named the missing old workings and took `old` for them.)

**Evidence.** py/silver_q2_first.py on state 1749, page board/commons: 25 places for silver ore, all in the richest class, 1.9 m deep in the mean, hole 0 cubic metres; the same for clay, stone, lead and copper ore. The 27 silver mines that stand on that evening had taken 56 t of ore together. In the first 20 years the country then made 4,206 t of silver; a search summary gives 4,100 t for all of Freiberg from 1168 to 1824 (that source I did not open).

**Cause.** crates/works/src/open.rs:358-378 (`commons`) chooses the places of the villages and gives them no past. Only works that stand on the first day have one (`dug_before`, open.rs:279-303), and that is about 16 years at their small pace (OLD_PACE). The brief says that the facts know old workings for some ores. That is a misreading: `old` in the facts marks what people threw away, such as scrap in tips (crates/facts/src/catalogue.rs:679-680), and no ore of the ground has it.

**In main.** open.rs and commons.rs are the same in main and in as-many-as-eat.

**Next.** See right-hours-end-the-flood: dig every outcrop near a town of the settled half down to where it just pays on the first day. That is one rule for all ores and no list of old mines.

## planet-5-floods-too: A usual planet with silver in reach is flooded too, only more slowly: planet 5 more than tripled its coin in eleven years and had not stopped.
(number, severity 4, cause proven; known: OPEN.md:18 and OPEN.md:1460.)

**Evidence.** Planet 5, ore 1, 120 x 160 km, 0.17.0, one luck (other/silver/p5_to_1761.txt): coin 0.95 million pounds in 1750, 1.76 in 1755, 3.23 in 1761, that is 3.2, 5.4 and 9.0 pounds a head; silver 46 t in 1750, 14 in 1753, 46 in 1761; deflator 215 in 1761. I stopped it after 1761 to have time for the trial with other hours, so the years to 1765 are missing. Planet 7, with next to no silver ore in reach, I did not live to 1765. Runs of other sessions show its coin flat at 0.55 million pounds from 1750 to 1756 (scratch/engines/runs/wage1-7-1-1750.csv, scratch/what-is-over/goals/b5-7-1.csv).

**Cause.** The same hours. Silver ore is in reach on 2 in 100 of that region (iso-run look), and a tonne cost 620 to 3,038 pounds to make in these years.

**In main.** The facts and the rules are the same.

**Next.** The script other/silver/small.sh holds the command lines for planet 7 and for planet 5 to the end of 1765, one after the other, if somebody wants the missing years.

## silver-can-flood-again: What has kept the silver in the ground since 1760 is mostly the stuck wage of miners, so mending that wage alone would let the flood begin again, even in 1853.
(open_question, severity 4, cause read_in_code; known: The first round warned that the miners' wage should not be mended before the silver. The figures for 1853 are new.)

**Evidence.** In June 1854 some 254,000 of 271,000 t of the richest ore in beds that show were still there (py/silver_q1_beds.py). A tonne of rich ore from a hired pit of 10 to 30 m takes 10,294 hours of labourers and 6,968 of miners. At the wages of 1853 (0.041 and 1.34 pounds, py/silver_q1_second.py) that is about 9,800 pounds, or 18,500 for a tonne of silver: far over the mint's 8,797. With a miner at twice a labourer's wage it would be about 1,000, or 1,900 a tonne of silver. I worked this out by hand and did not live it.

**Cause.** Two bars and no more: a family digs only to 10 m, and it reckons its own hour and not a miner's (crates/people/src/making.rs, `hours_of` and the bench); hired hands must be paid as miners. Nothing says that the ore is worked out.

**In main.** The same rules in lodes.rs and commons.rs.

**Next.** Mend the hours of silver before or together with the wages that are memories, and after that live a late world of hers for some months to see whether pits open.

## deeper-pits-were-begun-and-failed: People did see that deeper silver would pay and began 80 mines by 1760, but nearly all were given up while they were being built, and those that opened could not pay their miners.
(fault, severity 3, cause proven; known: The slate rush and the miners' wage are known from the first round; the count of the failed mines is new.)

**Evidence.** py/silver_q4_why.py, silver_q4_projects.py, silver_q4_finished.py. Founded on silver ore: 23 in 1750 to 1754 and 57 in 1755 to 1760; 14 of the 80 ever dug, 13.8 t together, beside 7,382 t of ore made in the country by 1769. Of the 57, 51 were given up while building: no lender 19, for want of a blasting good that nobody makes in this version 11, no ground 8, too dear 6, stood too long 5, taken by somebody else 2. Nearly all were rows of small pits planned at the largest size, 20. The gain was no threefold one by the founders' own sums: Stanman (works 4591, Mangobank, December 1757) reckoned 1,338 pounds a tonne of ore against a price of 2,489, was ready in August 1759 and failed five weeks later. Oakfell (4654, Windheath) reckoned 1,820 against 2,082, opened in September 1758 and failed on 29 December. Highcreek (3524, Orchidford) opened in December 1755 at the surface and closed in March 1757 as too deep, at 41.9 m, after 0.63 t.

**Cause.** Miners were paid 0.07 pounds an hour in 1757 and 1.58 in 1758, after the slate rush, and a tonne of rich ore takes 6,968 of their hours. Highcreek went down so fast because whatever anybody digs from a bed near by counts as gone for all who dig there (crates/works/src/mine.rs:41-47 and 95-116), and every silver bed here dips by at least 1,200 m in a kilometre. That it was the villagers' digging in this case is my suspicion.

**In main.** mine.rs is the same. The missing good is a known gap of the project and Stella's to decide.

**Next.** Nothing for silver's own sake: at right hours these mines would not be begun in such a rush. For founders in general see the critic's point 7.

## prices-rise-on-after-the-coin: From 1760 to 1780 prices tripled again though hardly any coin was added, because the coin that had been hoarded in the flood began to go round.
(open_question, severity 3, cause suspected; known: The first round has the fall of the turns up to 1760. The way back is new to me.)

**Evidence.** Her region: coin 35.7 million pounds in 1760 and 39.9 in 1780 (plus 12 in 100). Output at steady prices 7.2 and 8.7 million pounds. Deflator 522 and 1,616. Coin turned over against output 3.37 times in 1750, 1.05 in 1760 and 3.47 in 1780 (measure turns_output). Coin, turns, output and prices agree with one another within a few in 100.

**Cause.** The new coin lay still first and came into use over some twenty years, while people went on expecting prices to rise: 8 in 100 a year in 1760, 6 in 1780. Who held it I did not follow.

**In main.** Not looked at.

**Next.** When the hours are mended, look whether prices of a country with steady coin stay steady over thirty years. If not, there is a second cause in how expectations are formed.

## ore-counted-five-times: The table `look --counts` says silver ore lies under nearly four times its hoped share of the land; by their true area the beds are about as many as the facts ask for.
(display, severity 2, cause read_in_code; known: new; it corrects the brief's 'near four times the Earth's share'. The same will hold for quicksilver and antimony, which seem to be 23 or 24 times too common there.)

**Evidence.** The table gives 0.37 in 100 of the land for 962 beds at ore 1 and 1.79 for 4,639 beds at ore 4.69: both times 3.5 square kilometres for each bed. In her region the 540 beds have 0.70 square kilometres in the mean, 378 together, which is 0.43 in 100 of the region where the facts times her setting ask for 0.47.

**Cause.** crates/planet/src/counts.rs:182-186: as soon as a point of the coarse net lies inside a bed, the bed counts with the whole ground of that point, and a small bed is laid round such a point. Only a bed without a point inside counts with its own size. That one point stands for 3.5 square kilometres I conclude from the figures and did not look up.

**In main.** counts.rs was read in 0.17.0 only; I did not compare main.

**Next.** Count every bed with its own area where that is smaller than the ground of a point. Until then trust no share of an ore with small beds in that table.

## the-mint-works: The mint itself is right: a pound is so many grams of silver, anybody may bring some, and coin stops growing by itself when digging does not pay.
(works_well, severity 1, cause read_in_code; known: The first round says the same of the rule.)

**Evidence.** The mint strikes 8,977 pounds from a tonne and keeps 2 in 100; that is the pound of 1750 at 111.4 g of fine silver. In the rectangle with ore 1 coin stood still at 1.19 to 1.21 million pounds from 1756 to 1758. On planet 7 it stayed at 0.55 million from 1750 to 1756. Reckoned from Humboldt's wage at Freiberg, the same price buys about 2 million hours of a miner, close to what a tonne may have cost there.

**Cause.** crates/state/src/treasury.rs:317-341 and given.rs:155.

**In main.** The rule is unchanged in main and in the branch.

**Next.** Keep it. Do not cap how much silver the mint takes and do not lower its price to stop a flood; the fault is in the ground and not in the mint.

- SHE SAID: For the first few years the economy is adjusting itself, because it does not start near an equilibrium; there is a lot of shipping of silver around as coin is put into circulation. -> right: Silver was the largest thing out of balance: it cost a fortieth of what the mint pays, and coin went from 2.0 to 35.7 million pounds in ten years. But the great loss of fields came first and happens without the silver as well, so there are at least two separate faults in the first day.
- SHE SAID: I increase the richness of the planet (as usual). -> right: The ore setting of 4.69 is what made this flood so large. With usual ore the same ground stood at 5.2 pounds of coin a head in 1758 and had stopped, where hers stood at 14.8 and went on. The fault that lets any flood begin is the program's and not hers.
- SHE SAID: The bank rates were quite stable and reasonable, or converging to some level. -> cannot tell: From my side only this: the loan rate went from 4.0 to 9.6 in 100 by 1754, before the flood, and to 16 by 1759 with it. My trials keep the legal limit of 5 in 100 that she lifted on 27 April 1751, so they cannot show what the rate would have done without the silver.
## Oddities
- MY MISTAKE, somebody should know: when I stopped my own queue at three in the morning my filter was too wide and also stopped five other jobs' wrapper scripts (scratch/basket-time/small.sh: fine3 lines 5 1, fine5 left2 5 1, fine5 left2 5 2, w14 w14b 7 1, w14 w14b 7 2). Their five programs were still running at 03:00:45, and each script holds only that one command, so the files in basket-time/runs should still be completed. But the session that started them may have been told that they ended or failed. I restarted nothing.
- Not done as asked: planet 5 was lived to the end of 1761 and not 1765 (I stopped it), planet 7 not at all by me, and the trial with other hours was stopped after 1756. All trials are one luck each.
- The deflator jumped from 178 to 50 between 1751 and 1752 in my trial on planet 5 and was back at 107 in 1755, while price_level went quietly from 168 to 177. Something in how the years are linked fails there.
- The measure hours_in is no count of hands: for silver ore it follows the cost divided by the common wage. It says 75,900 hours a tonne of ore in 1756, where the recipe for rich ore takes 17,000.
- In 1760 villagers of many towns also sift rubbish heaps for lost silver, for instance a hole of 111,000 cubic metres in a tip at Eelhurst (other/skeptic/commons_1760.txt).
- Of the posts of the state (measure state_clerks) 0.77 were filled in 1750, 0.28 in 1753 and 0.005 in 1757: the desks emptied before the flood as well.
- Towns far from the seat hardly learn the mint's price: on planet 5 silver sold for about 1,000 pounds a tonne from 1753 to 1758, an eighth of what the mint gives.
- Ten beds gave 30 in 100 of all silver ore dug in her game, and 89 of the 323 beds that show were never touched.
- Her region alone holds some 474,000 t of silver in its beds.