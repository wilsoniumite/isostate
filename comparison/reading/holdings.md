# Ground held by families about 1750

Read on 23 December 2026, and checked against the sources the same day by a second reader. An acre
is 0.405 ha; a day's work is counted as ten hours. Sums marked "reckoned here" are ours and stand in
no source. All conversions were worked again.

## What the game should take

**1. Who holds what on the first day.** Of the people on the land in old country, about 35 in a
hundred have enough ground to live from, 20 have some and too little, 45 have a garden or nothing.
That is a middle of readings that lie far apart, so let countries differ:

| Enough, some, a garden or nothing | Where |
|---|---|
| 31, 17, 52; on farms alone 34, 19, 47 | England and Wales 1759 (Massie, revised by Allen) |
| 47, 17, 14, and 14 in crafts | Saxony 1750 (Weiss) |
| 34, 12, 54 | Artois, late 18th century, craftsmen and traders left out (Jessenne; reckoned here) |
| 10 to 20, 20, 60 to 70 | Cambrésis before 1789 (Lefebvre) |
| 48 full peasants, and by 1800 seldom over 33 | Westphalia, from 1705 on (Pfister) |
| under 40 | Brandenburg about 1750 (Pfister) |
| 80 with a farm, owned or rented | Sweden 1750 (Winberg) |
| 70 with a farm | south-east Pennsylvania 1782 (Lemon, excerpt) |

England's 31 leaves out 243,170 servants who lived on the farms. With them there were 1.6 hired
hands to each farmer in the whole country (reckoned here), 2.5 to 2.8 in the south-east, 0.8 in the
north-west.

`FIRST_ON_LAND` of 0.78 can stand. Country people who lived mainly from the land were about 60 in a
hundred in Groningen and Artois, 85 in Saxony.

**2. Let the largest family farm come out, between 12 and 24 ha.** *(Corrected.)* The page said that
1.5 men at 2,576 hours over 331 hours a hectare give 11.7 ha, and that Shaw-Taylor's 12 ha agrees.
The agreement is chance. Allen's 331 hours count women's and children's days too, and his farm family
of 1750 worked 564 days a year, not 386. That gives 17 ha of ploughland, or 23 ha when half is grass
and common (reckoned here), close to Allen's own 60 acres (24 ha). Shaw-Taylor's 30 acres is a line he
draws by hand. In the census of 1851 farms of 20 to 30 acres in the south Midlands already had 0.9
hired men beside 1.5 of the family. No limit has to be written down, but the family's women and
children must count as hands.

**3. A great farm saves hands and does not grow more.** *(Corrected.)* On Young's farms of about 1770,
wages for an acre are a third lower at 60 to 80 ha than below 20 ha, and what is left for rent is
twice as much. The page said that nothing is gained beyond 80 ha. Wages go on falling: 1.50 below 20
ha, 0.96 at 60 to 80 ha, 0.76 at 80 to 140 ha, 0.62 at 140 to 280 ha
(£ an acre, reckoned here by number of farms). What is left for rent peaks near 80 ha by Allen's regression. In the bare means it does not. Only 37
farms are larger than that. Women and boys lose most of the work. Yields did not follow size, so the
saving belongs on hours and teams, never on the harvest.

**4. The numbers.**

| Number | Now | Take | Why |
|---|---|---|---|
| `GROUND_HOURS` | 200 h/ha | **255** (245 to 300); was 235 | Clark's £0.560 an acre with tithe in 1750-54, over the game's first wage. At a farm labourer's 11 pence a day it is 300, and East Flanders has 30 days, also 300 |
| `LET_SHARE` | 0.65 | 0.69 (0.65 to 0.90) | farmers who owned their land had 31 in 100 of England's rent in 1759; south of Ghent farmers owned a third; in Groningen 90% was rented |
| `CLEARING_HOURS` (people) | 700 for all wild ground | forest: 420 before the first crop, fence counted in, and about 450 for the stumps 7 to 12 years later. Grassland: 40, a hired team and a fence | Primack; Strickland's and Danhof's prices |
| `STUMP_HOURS` | 500 h/ha | keep, but ask it 7 to 12 years later | what Primack's 32 days leave over |
| `FELL_HOURS` x timber | 900 h/ha at 300 m3 | about 340 where the trees are burned | the other 560 belong to the timber, and only where somebody wants it |
| `BREAK_HOURS` (fields) | 150 h/ha | 40 on grass (12 to 40), none on burned forest; the fence by itself 60 to 120, up to 190 | Primack; Danhof |
| `FIRST_FOOD_WEEKS`, new land | 16 | 26 to 78 | first returns after 6 to 18 months; one party of settlers was fed for 18 |
| what a family clears | not limited | 2 ha a year at the most, 0.5 to 1.3 as a rule | Primack; Russell |

**5. A cow on the common** is worth 7 to 16 weeks of a labourer's wages, so 420 to 940 hours of hire
a year, before the family's own hours with her. *(Corrected: the page gave £4, which is money of
1794 to 1804. Take the weeks.)* She needs over two tons of hay for the winter, and the hay costs
fourteen times what the right to graze does. Most labourers had no such right. In the south and
east Midlands about one in seven had it.

**6. How much is common.** About 1750 a fifth of England's land had common rights of some sort (17 to 22%).
On four fifths of that the rights were counted and had owners. Only 3.8% of the land was open to all.

## Table of figures

"Itself" means that the work was opened. "Through" means that another work which gives the figure was
opened. "Excerpt" means that only what a search showed of it was seen. The last column is the second
reader's: "checked" is seen in the source named, "corrected" is seen and changed here, "not checked"
could not be opened again.

| What | Value | Range | Unit | When and where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| Families of freeholders and tenant farmers | 244,848, 31% of the four country classes | freeholders 140,871, tenants 103,977 | families | England and Wales 1759 | Allen, Class structure (2017), App. table 2, revising Massie: [NYUAD 2017-0002](https://nyuad.nyu.edu/content/dam/nyuad/academics/divisions/social-science/working-papers/2017/0002.pdf) | itself | checked |
| Husbandmen | 134,160, 17% | Massie himself 200,000 | families | same | same, p. 10 | itself | checked |
| Labourers and outservants | 240,000, 30% | 64% of their work on farms, which Allen assumes | families | same | same | itself | checked |
| Cottagers and paupers | 178,892, 22% | | families | same | same | itself | checked |
| Farm servants living in | 243,170 | Allen's rule: every head above 4.5 in a farmer's family | persons | same | same | itself | checked, added |
| Family income: husbandman, labourer, cottager, tenant farmer | 18, 20, 7, 53 | | £ a year, net | same | same | itself | checked |
| Rent that went to farmers who owned their land | 31 | 35 in 1688, 28 in 1798 | % | England | same, p. 11 | itself | checked |
| Farm workers for each farmer, south-east | 2.8 | 2.5 without Bedfordshire, which is two thirds of the sample; 0.8 to 6.7 by parish | ratio | 1695-1720 | Shaw-Taylor, [paper 7](https://www.campop.geog.cam.ac.uk/research/occupations/outputs/preliminary/paper7.pdf), tables 7, 8 | itself | corrected (range) |
| The same, north-west | 0.8 | 0.6 by his table 10 | ratio | Cheshire 1660, West Riding 1699-1730 | same, pp. 16-17, table 12 | itself | checked |
| Land in farms under 60, 60 to 100, over 100 acres; open fields | 25, 22, 54 | enclosed: 13, 15, 72 | % of land | south Midlands, early 18th c. | Allen 1992, table 4-4 | through Shaw-Taylor, table 1 | checked |
| Largest farm a family works mainly itself | 12, a line drawn by hand | Allen 24 | ha | south Midlands, 1851 | Shaw-Taylor, section IV | itself | corrected (what it is) |
| Hired men on farms of 20-30, 30-40, 40-50, 50-74 acres, beside 1.5 of the family | 0.9, 1.2, 1.6, 2.1 | eightfold between counties | men on 31 March | south Midlands 1851 | same, p. 9 | itself | checked, added |
| Days that a farm family worked | 564 | 457 in 1700, 535 in 1800 | days a year, all hands | England and Wales 1750 | Allen 2005, [table 3](https://www.nuffield.ox.ac.uk/media/2161/allen-eandw.pdf) | itself | checked, added |
| Days to an acre of ploughland; of pasture, meadow and common | 13.4; 6.5 | 11.1 and 5.7 in 1700 | days, women's among them | same | same, table 4 | itself | checked, added |
| Mean farm | 46.5 | about 69 south Midlands, often under 28 north-west | ha | England 1851 | Shaw-Taylor, p. 8 | itself | checked |
| Wages for an acre at 0-50, 50-100, 100-150, 150-200, 200-250 acres | 1.50, 1.30, 1.02, 0.96, 0.62 | 200-350: 0.76 (20 farms); 350-700: 0.62 (17 farms), reckoned here | £ an acre | England about 1770; 8, 45, 16, 22 and 4 farms | Allen 1988, table 8 | through [Munro](https://www.economics.utoronto.ca/munro5/06agrarrev.pdf), p. 61 | corrected (large farms) |
| Left for rent and profit, same sizes | 0.98, 1.19, 1.34, 2.08, 1.53 | 200-350: 1.67; 350-700: 2.30 | £ an acre | same | same; peak near 200 acres by regression: [Boyer's review](https://ecommons.cornell.edu/server/api/core/bitstreams/3279a0ed-fc4f-455d-b590-3001b15b4251/content) | through | corrected (large farms) |
| Rent and tithe | 0.560 | 0.536 north to 0.594 south-west; 0.618 in 1755-59 | £ an acre | England 1750-54 | Clark 2002, [draft](https://faculty.econ.ucdavis.edu/faculty/gclark/papers/rentereh.pdf), table 8 | itself | corrected: 0.52 was the row of 1735-39 |
| Rent, tithe and local tax in net farm output | 44 | wages 40, capital 14 | % | England 1750-59 | same, second table 8 | itself | checked |
| Rent of a plot ten times smaller | 1.5 times as much | 1.47 to 1.57 | times, for each acre | England 1817-37 | same, table 4 (reckoned from -0.166 and -0.031) | itself | checked; houses on the plots are not taken out, and small plots lie near the village |
| Common fields and common waste beside fenced ground | 25 and 47 less | | % of rent | England 1500-1912 | same, p. 24 | itself | checked |
| Rent | 30 | over 60 in the 1820s | days' wages a ha | East Flanders 1750 | Vanhaute 2001, [p. 34](https://www.ccc.ugent.be/file/85) | itself | checked |
| Rent | 33 | | % of the rye crop | East Flanders 1750-1900 | same, p. 34 | itself | checked |
| Rent in all that the farms grew | 10 to 12, reckoned here | 20 to 25 in the 19th c., which he puts at double that of 1750-75 | % of gross output | East Flanders 1750-75 | same, p. 35 | itself | checked, added |
| Rent under métayage | 50 | | % of the harvest, for land, stock and seed | France south of the Loire | [Munro](https://www.economics.utoronto.ca/munro5/18FRENAG.pdf), pp. 4, 8 | itself, a lecture | checked |
| Holdings under 1 ha | 40 to 50 | 30 to 35 in the 16th c., 55 to 65 by 1850 | % of holdings | inner Flanders, 18th c. | Vanhaute, p. 27 | itself | checked |
| Ground that farmers owned | 33 | 50 in the 16th c. | % | south of Ghent, 18th c. | same, p. 27 | itself | checked, added |
| Families with any farm; with over 2 ha | 64; 19 | | % of all families | Belgium 1846 | same, table 1 | itself | checked |
| Occupants with under 1 ha; with less than 5 | 60 to 70; a fifth more | | % | Cambrésis, before 1789 | Lefebvre, in [Sée 1925](https://www.herodote.net/Textes/see_france_economie_XVIII.pdf), pp. 12-13 | through | checked; Sée may mean owned ground only, without what they rented |
| Land needed to live from | 5 | | ha | northern France | same, p. 13 | itself | checked |
| Large tenants, self-sufficient, some land, by hire, servants; craftsmen, traders, workers, professions | 5, 15, 7, 25, 7; 15, 8, 14, 3 | | % of country people | Artois, late 18th c. | [review of Jessenne](https://www.persee.fr/doc/rbph_0035-0818_1990_num_68_4_5787_t1_1012_0000_1) | through | corrected: the rest is told |
| Landless; without enough land | 20; nearly 70 | | % of peasants | France, late 18th c. | [Gauthier](https://revolution-francaise.net/2011/09/11/448-une-revolution-paysanne) | itself | checked; no method given |
| Peasants, smallholders, cottars, craftsmen | 47, 17, 14, 14 | 1565: 84, 8, 1, 2; 1840: 27, 12, 24, 27 | % of country people | Saxony 1750 | [Weiss](https://d-nb.info/122583564X/34), table 2 | itself | checked |
| Peasants; gardeners and cottars; village labour | 39; 48; 13 | | % | same | Blaschke 1967 | through [Tilly](https://backend.production.deepblue-documents.lib.umich.edu/server/api/core/bitstreams/4d6fadc0-0040-4ccc-ab3a-9feced33d835/content), p. 4 | checked |
| Full peasants | 48 | seldom over 33 by 1800, when cottage tenants were half or more in Ravensberg and Osnabrück | % of households | county of Mark 1705; Westphalia | Lange, Mooser, in [Pfister's lecture notes](https://www.wiwi.uni-muenster.de/wisoge/sites/wisoge/files/downloads/skripte/landwirtschaft_neu/s06_agrarverfassung_ii.pdf) | through | checked, added |
| Households below the peasants; mean farm | over 60; 25 | | %; ha | Brandenburg, middle of the 18th c. | Melton, in [Pfister's lecture notes](https://www.wiwi.uni-muenster.de/wisoge/sites/wisoge/files/downloads/skripte/landwirtschaft_neu/s07_agrarverfassung_iii.pdf) | through | checked, added |
| Families with a farm, owned or rented | 80 | 50 in 1870 | % of country families | Sweden 1750 | Winberg 1975, in [Bengtsson and Svensson 2019](https://www.cambridge.org/core/product/608A547240E24E4AB60482B2335B4E09/core-reader) | through | checked, added |
| Usual farm | 10 to 50 | 5 to 60 | ha | Groningen, 18th c. | [Paping 2012](https://www.rug.nl/staff/r.f.j.paping/makingalivingglasgow2012.pdf), pp. 2, 5-6 | itself | checked; 90% of the land rented, 40% of people outside farming |
| Typical farm | 50 to 53 | up to 59 in Chester County; 36 by a later estimate (excerpt, not checked) | ha | south-east Pennsylvania 1760 | Lemon | through [Goshorn](https://www.tehistory.org/hqda/html/v30/v30n2p053.html), pp. 54-55 | checked |
| Of it in corn, pasture, meadow | 11, 8, 6 | fallow or wood 22 to 24 | ha | same | same | through | checked |
| People without land, many of them tenants with a farm | 30 | | % | eastern Lancaster and Chester 1782 | Lemon | excerpt, twice | not checked |
| Median farm, improved land | 8 | | ha | Massachusetts 1771 | Pruitt 1984 | through [Colonial Society](https://www.colonialsociety.org/node/2744) | checked |
| Labourers without access to a common | 85 | over 80 in Weston Turville 1798 | % | south and east Midlands, ten villages, late 18th c. | Shaw-Taylor, [Campop](https://www.campop.geog.cam.ac.uk/blog/2025/02/06/common-land/) | itself | checked |
| Right that went with a cottage | 2 cows, 6 to 10 sheep | in open fields one cow for each 30 acres | beasts | same | same | itself | checked |
| Land with any common right | 19.5 | 17.3 to 21.7; 26.6 about 1600 | % of land | England 1725-74 | Clark and Clark, [draft](https://faculty.econ.ucdavis.edu/faculty/gclark/papers/commons.pdf), table 6 | itself | checked, added |
| Waste open to everybody | 3.8 | at most 5; 27 in fens and marshes, 15 above 250 m | % of land | England before 1750 | same, table 9 | itself | checked |
| Clear gain from a common-field cow | 2.48 | 0.94 to 5.86 | £ a year | England 1794-1804 | Tan 2002, [table 1](https://www.nuff.ox.ac.uk/Economics/History/paper46/46tan.pdf) | itself | checked; one cow in three barren is a rule of thumb from modern herds |
| The same as people then reckoned it | 5.55 | 3.25 to 10.6 | £ a year | same | same | itself | checked |
| The same | 4.33 | | £ a year | Rutland 1796; 70 to 80 labourers with 1 to 4 cows each | Winchilsea | through [Slater](https://www.gutenberg.org/files/55643/55643-h/55643-h.htm), p. 134 | checked; he means the good managers among them |
| Hay for her winter; right to graze | 3.5; 0.25 | right 0.1 to 0.4 | £ a year | England, late 18th c. | Tan, p. 10 | itself | checked |
| Digging nine roods | 558 | 613 h/ha | hours | a plan, 1801 | Sinclair, [Phil. Mag. 10](https://zenodo.org/records/1836190), p. 232 | itself | checked |
| Other field work; days left for hire | 20; 285 | | days | same, on 1.3 ha | same | itself | checked |
| Income: ground, his hire, wife and children | 21.1; 21.4; 4 | rent of the ground, some 4.25, not taken off | £ a year | same | same, pp. 231-233 | itself | checked |
| To clear an acre of forest | 32 | 26 in 1900 | man-days | United States 1860 | Primack, thesis, table 6 | through [Vandenbroucke](https://economics.ucr.edu/wp-content/uploads/2019/11/Vandenbroucke12-4-06.pdf), table 1 | checked; fences are not in it |
| To break an acre of prairie | 1.5 | 0.5 in 1900; a team does 2 to 3 acres a day (Danhof, note 67) | man-days, with 4 to 8 oxen | same | same | through | checked |
| The same by a hired team | 2.50 | 1.50 to over 5 | $ an acre; a day's wage was under 1 | United States 1850s | Danhof 1941, [p. 343](https://www.ditext.com/danhof/farm.html) | itself | checked, added |
| A rod of wooden fence | 0.31 | 0.20 boards to 0.40 rails; by price 0.35 to 0.70 $ a rod | man-days | United States 1850-1900 | Primack, table 25; Danhof, pp. 345-346 | through | checked; 61 h/ha round 16 ha, 123 round 4 ha |
| Forest a farm family can clear beside its crops | 5, a limit | 5 to 10 as Atack and Margo read him | acres a year | United States, 19th c. | Primack 1962, [extract](https://www.cambridge.org/core/journals/journal-of-economic-history/article/land-clearing-under-nineteenthcentury-techniques-some-preliminary-calculations/B4206F7511C1FACD578653E74A11C095); [Atack and Margo 2011](https://jtlu.org/index.php/jtlu/article/view/188/174) | a summary | checked |
| Cleared in fact | 1.5 to 3.2 | 1.2 to 1.5 by McCalla's reading (excerpt) | acres a year | Upper Canada 1822-39 | Russell | through [Wikipedia](https://en.wikipedia.org/wiki/Agriculture_in_Upper_Canada) | corrected (1.5 is the low end) |
| Chopping an acre; logging it | 8; about 5 | | man-days | Upper Canada, 1820s-50s | Strickland, [chs. 13, 8](https://www.gutenberg.org/files/15245/15245-h/15245-h.htm) | itself | checked |
| Chop, log, burn and fence, stumps left | 11 to 12 | 12 to 14 in evergreen woods; Traill paid 14 | $ an acre | same | same, ch. 7; [Traill](https://www.gutenberg.org/cache/epub/13559/pg13559-images.html), letter 8 | itself | checked |
| Chop and burn, stumps left, no fence | 10 to 15 | 5 to 8 when the trees are ringed and left to die for 4 to 6 years | $ an acre | United States 1850s | Danhof, pp. 339-340 | itself | checked, added |
| Stumps rot in | 10 to 12 | 7 to 10 (Traill); pine longer | years | Upper Canada | Strickland, ch. 3; Traill, letter 8 | itself | checked |
| Least capital for a prairie farm of 40 broken acres, without the land | 1,000 | 277 to 3,000 asked for whole farms of 40 and 80 acres | $ | United States 1850s | Danhof, p. 354 and table 1 | itself | corrected (range) |
| Until the first returns; the family's keep | 6 to 18 or more; 100 | | months; $ for the first year | same | same, pp. 350-352 | itself | checked |

## Shapes and causes

**Two forces pull at the size of a farm.** A great farm spends fewer hours on an acre. A small
family counts its own hours cheaper than hired ones and so can offer more rent: a plot ten times
smaller paid half as much again, though part of that is for lying near the village and for houses.
Where there is a wheel or a loom for the slack weeks, the small family wins. Vanhaute has Flemish
landlords letting their land in pieces for more rent. Where there is only hire, and corn sells well,
the great farm wins. The game can have both from one rule: whoever can leave most for the ground
gets it.

**Enough land depends on how it is worked.** Two hectares in Flanders with spade and dung (Vanhaute's
line), five in northern France. Six in England (15 acres, Bennett) and sixteen improved ones in New
England (Grant) were seen only as excerpts and are not checked. A farm that keeps its own plough team
wants 10 to 40 ha (Hagen, [European yeomanries](https://hagen.faculty.ucdavis.edu/wp-content/uploads/sites/529/2022/07/Hagen-Euroopean-Yeomanries-AgrHistRev-2011.pdf), a model without a count). Ask whether the harvest feeds the house after
rent and seed, not how many hectares there are.

**A small family's year.** Sinclair's cottager with 1.3 ha gives his ground some 760 hours and
hires out 2,850: a fifth of his time, for almost half of the family's income, or 40 in a hundred when
the rent of the ground is paid. The digging goes into spare hours. He was selling a plan, so take the
hours and doubt the money. That his wife and children keep the cow is our reading, not in his sum.

**Families were pushed down by numbers.** In Saxony the people on full farms stayed between 202,000
and 239,000 for three centuries (reckoned here from Weiss). Sons without a farm became smallholders,
cottars and weavers. Inherited land must be able to run out.

**Clearing comes in two parts.** Chop, burn and fence: about 17 days an acre by Strickland's
prices (reckoned here from $5.50 for eight days' chopping), 420 h/ha, and corn is sown among the
stumps. His days for each task add up to about the same, and Danhof's prices give 10 to 20 days. The
stumps wait seven to twelve years. The first crop therefore costs about half of the whole. Pine is
worse.

**Settlers did not live from their land at first.** They came with savings, hired out for a year
or more, farmed on shares, or were fed. *(Corrected: on shares the owner of bare land took a third of
the crop, and a half when he gave team, tools and house. The settler kept the rest.)*

**Rent in the crop depends on what is counted.** 44% of England's net output with tithe and taxes, a
third of the rye crop in East Flanders, but only a tenth of all that its farms grew. Hold `leaves_m2`
against the first.

## Where the game asks the wrong question

- **One farm for each town, shared by heads.** In the south-east of England seven men in ten on
  the land or more owned no part of a farm. The harvest's profit must not go to them, and their wage
  must. In Sweden four families in five had one, so the share has to differ by country.
- **"Free to all" as the opposite of fenced.** With `law.common` open, everybody's beasts crowd
  every common up to twice over. Most commons had a fixed number of beasts, tied to a cottage or a
  holding. Only the waste, some 4% of the land and the worst of it, was open to all. The question
  is who holds rights and how many, and the crowding belongs on waste.
- **Fencing takes from everybody alike.** It took little from most labourers, who had nothing
  there, and much from the one in seven with a cow and from small farmers.
- **Wild ground is one thing.** `frontier.rs` asks the same hours for forest and for grass. They
  differ twentyfold, and grass asks for a team and a fence, so for coin.
- **The two crates disagree.** `people` clears a hectare of forest for 700 hours, `fields` for
  some 1,550. One number should serve both: 420 now and 450 later, and timber's own hours apart.

## What could not be found

- How a small family's hours fell through the months. Sinclair's plan is the nearest.
- Primack's, Humphries', Lemon's, Pruitt's, Russell's and Lefebvre's own pages, and Bogue's and
  Atack and Bateman's figures: closed or not online.
- Whether Primack's 32 days count the stumps. No page says so. Prices for clearing without stumps come
  to 10 to 20 days, so we take it that they do.
- Virginia and the Carolinas, Denmark, and Holland beyond Groningen.
- Any share of families with a garden only. The tables count classes by name, not by land.
- Farm sizes about 1750 for a whole country. Shaw-Taylor says that no sound figures exist, and a
  project to gather them had no results to show yet.

## Who disagrees about what

- **How large a family farm is.** Allen: up to 60 acres, at all times. Shaw-Taylor: 30 in the south
  Midlands, because larger ones hired. The gap is whether some hired help spoils a family farm.
- **How early the great farm won.** Allen gives the family farm a quarter of the open fields after
  1700. Shaw-Taylor, with his own line, gives it 9 in 100, and doubts whether Allen's surveys show farms or
  holdings. Rhodes (2018, excerpt) finds so much letting on by tenants that holdings mislead.
- **What a cow was worth.** Humphries (1990) is quoted for half of a man's yearly wage or more; her
  own figure could not be opened. Tan takes her sources, allows for hay and for one cow in three
  without a calf, and gets seven weeks. She lets a barren cow bring nothing at all, which is hard, so
  hers is the low end. Take 7 to 16 weeks.
- **How many labourers had one.** Shaw-Taylor: one in seven. Clark and Clark find too little open
  waste, about 0.2 ha a head, for the landless to keep cows on. Neeson finds more in Northamptonshire
  (excerpt, not checked). Take Shaw-Taylor's count, for the south and east only.
- **How high rents were.** Clark's charity land pays far more than the great estates of Turner,
  Beckett and Afton before 1800. Clark's agrees with Young, the land tax and Allen. Take Clark's.
- **Whether fencing raised output.** Clark: hardly, since most land was enclosed by 1600. Allen: rents
  rose, yields by less than a tenth.
- **Who was a peasant in Saxony.** Weiss 47 in a hundred, Blaschke 39, for the same year. Weiss
  counts many gardeners as smallholders with a real piece of land. Take Weiss.
- **How fast forest fell.** Older writers took 4 to 5 acres a year (excerpt), Primack makes 5 the limit, Russell's
  count gives 1.5 to 3.2. Take Russell for what happens and Primack for the limit.

*How it was read: web pages were read through a tool that reports what it finds, so their figures rest
on its report. PDFs were read as text from the copies that this tool keeps for itself; nothing else was
saved.*
