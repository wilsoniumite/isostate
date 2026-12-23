# Herds, grass and dung

Read on 23 December 2026 and checked against the sources the same day by a second reader. An acre
is 0.405 ha, a hundredweight (cwt) 50.8 kg, a gallon of milk 4.7 kg. Sums marked "reckoned here" are
ours and stand in no source.

## What the game should take

**1. The dairy cow of 1750 is right.** Her 1.3 t of milk lies between England's 1.2 t about 1700
and 1.6 t in 1865. Cheese in Gloucestershire and butter in Ireland lead to 1.0 to 1.8 t. Her feed is
right too: half a year of it is 1.5 t of hay, and nineteen places that Young visited gave 1.6 on
average. So is her land when she is alone: 1.0 ha in the game, 1.0 to 1.2 in Young and Caird.

**2. Give the farmer the choice to kill a calf.** The code makes every dairy cow rear her 0.8 calves
for three years at half feed. That takes her land from 1.0 to 2.2 ha. The land is not lost, since the
grown beasts are counted among what she gives, but nobody can keep a dairy without being a breeder
too. Real dairies did not do this: in Ireland the dairyman might rear half the calves, one to two
cows, or one in ten. On Young's average farms stood 1.2 and 1.7 young cattle to a cow, where the
game has 2.4. With half reared, and the rest killed at a few weeks for 30 kg of veal, a cow takes 1.6
ha (reckoned here). In the country as a whole more were reared than that, by other farmers.

**3. Fishing is far too easy.** The game asks 85 hours for a tonne from boats and 27.5 from a steam
trawler. The sources lie at about 160 to 540 and 105 to 160. This is the largest error we found, and
three more sources, one of them of 1750, make it larger still: a Dutch herring boat of 14 men
brought home 50 to 60 t in 100 to 150 days at sea, so 230 to 500 hours a tonne, with the salting
done on board.

**4. Better breeds improve the wrong things.** `herd.gives` multiplies milk and wool and leaves the
carcass alone, although the source line of `selective_breeding` speaks of heavier beasts at market.

**5. Beans leave nothing, clover leaves much.** Rothamsted compared both with bare fallow in one
field for fifty years. After beans the wheat was 2 to 11 in 100 worse than after fallow, after good
clover 7 to 23 better, though the hay had been carted away.

**6. Dung works too fast.** See "Shapes".

| Number | Now | Take | Why |
|---|---|---|---|
| `dairy_cows`, share of calves reared | all | half in a dairy, the farmer's choice | point 2 |
| `fish.boats` | 75 + 10 h/t | 270 + 30 (200 to 450) | Dutch busses about 1750, Grimsby smacks, Shetland; Lofoten and the fleet of 1905, partly steam, were quicker |
| `fish.shore` | 170 + 40 h/t | more than boats | nothing found; the 350 of the first reading had no source |
| `fish.steam_trawler` | 26 + 1.5 h/t, 700 to 900 t a ship | 115 + 5, some 200 t a ship in 1885 and 260 in 1905 | Garstang; landings of 1905 |
| `field_beans` nitrogen | -20 kg/t | 0 | Agdell field; two modern studies agree |
| `clover` nitrogen | -12 kg/t (48 kg/ha) | keep | 34 kg/ha more in the next barley alone, and the gain lasts three years |
| `LOST_N`, once dung is a slow store | 0.25 a year | more than half of what is set free never reaches a crop | mangels took back a third of dung's nitrogen |
| `pigs`, meat | 0.064 t | keep | it lies between England's 38 kg for every pig killed about 1700 and the 100 kg of a well fattened one in Ireland |
| `WALK_THINS` | 0.006 a day | keep; fat sheep about 0.008 | Hudson of Castle Acre, at the game's own walking speeds |
| `ox_team`, `horse_team` | 2 beasts to a plough | 3.3 in 1750, 2 as best practice | Young, both tours |
| `DUNG_K` | 5.5 kg/t | 6 to 10 | Rothamsted, modern bullocks |
| `herd.gives` | one number | milk, wool and meat apart | point 4 |

Leave alone: cattle, 0.19 to 0.20 t of meat; fleeces, 2.1 kg; `HA_A_PLOUGH`, 22 ha (Young's figures
make 14 to 27); `DUNG_N`, 6; `BACK_N`, 22; meadow hay, 2.6 t/ha; `PASTURE`, 3.0 t/ha (Young's cow had
2.8 to 3.0 from hers, reckoned here); a cow's 170 hours; horse care, 140 hours.

## Table of figures

"Itself" means that the work was opened; old books were opened as scanned text, with its misreadings.
"Through" means that another work gives the figure. "Excerpt" means that only what a search showed
was seen. "Checked" means that the second reader saw the figure in the source too, "corrected" that
he saw it and changed the row, "added" that he brought it. The short names are links below the table.

| What | Value | Range | Unit | When, where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| Milk of a cow | 100; 139; 172; 265 | | gallons a year | England, 1270s; 1450s; 1550s; 1690s | [Broadberry 2010], table 6, p. 38 | itself | checked |
| Milk of a cow | 1,590; 1,222; 1,938; 2,350; 1,553; 597 | | litres a year | UK, France, Switzerland, Holland, Denmark, Spain, about 1865 (France 1875-81, Denmark 1881, Spain 1865-91) | [Hernández Adell 2016], table 1, p. 6 | itself | checked |
| Milk of a cow | 2,603; 1,694; 2,877; 3,239; 3,216; 1,278 | | litres a year | the same, about 1930 | the same | itself | checked |
| Milk of a cow | 2,500; 3,400; 8,900 | | litres a year | Netherlands, 1910; 1934-38; now | [CBS 2023] | itself | checked |
| Milk of a cow while she gives | 5; 4 | 2 to 9 | gallons a day | north of England 1768; east 1770; not a yearly mean | [Young, North], p. 167; [Young, East], p. 294 | itself | added |
| Cheese of a cow | 3.5 to 3.75; 3 to 3.5, on good land up to 5 | | cwt a year | Gloucestershire; Leicestershire, 1850 | [Caird 1852], pp. 44, 218 | itself | checked, fractions unclear |
| Butter of a cow | 1 | 0.5 to 1 | cwt a season | Munster, 1776 | [Young, Ireland], pp. 26, 137 | itself | checked, the 0.5 not seen |
| Milk for a pound of butter; of cheese | 19 to 30; a little over 10 | | lb | England, 1886-1900, show cows and a cheese school | [Britannica 1911, Dairy] | itself | checked |
| Land for a cow, grass and hay | 2.7; 2.5 | | acres | east of England 1770; north 1768, the hay land is in both | [Young, East], p. 294; [Young, North], pp. 166-167 | itself | corrected |
| Land for a cow, whole year | 3; 3; 2.5 to 3 | | acres | Buckinghamshire; Gloucestershire; Wiltshire, 1850 | [Caird 1852], pp. 5, 44, 77 | itself | corrected |
| Grass and hay land for a cow with her young stock | 3.7 | 3, 3.5 and 4 by quality of land | acres | 36 Cheshire farms, 1,176 cows on 4,400 acres, 1850 | Caird, p. 258 | itself | corrected |
| Calves reared in a dairy | half; one to two cows; one in ten | | share | Limerick; Cork; Waterford, 1776 | [Young, Ireland], pp. 137, 26, 192 | itself | added |
| Calves killed for veal | 21 | | % of all calves | England about 1700, an assumption | [Broadberry 2010], table 5, p. 38, after Clark and Ecclestone | through | added |
| Young cattle to a cow | 1.7; 1.2 | | head | average farm, north 1768; east 1770 | [Young, North], p. 195; [Young, East], p. 378 | itself | added |
| Hay to winter a cow | 1.6 | 0.6 to 2.5 | tons, mean of 19 places | north of England, 1768 | [Young, North], pp. 150-160, reckoned here | itself | corrected |
| Hay for a horse not on a farm | 2.4 | | tons a year | England before 1700, assumed | Allen 2005, in [Broadberry 2010], p. 12 | through | checked |
| Horse: roughage; grain; days of pasture | 4.3, 1.2, 34; 3.0, 1.5, 68; 1.9, 2.0, 148 | | t a year | New York; Ohio; Illinois, 1911-14 | [USDA 560], table 4 | itself | checked |
| Care of a horse | 127; 165; 85 | | man hours a year | the same | [USDA 560], table 7 | itself | checked |
| Hay from old meadow | 29.3 | 23.9 to 34.3 | cwt an acre (3.7 t/ha) | UK, mean of 1895-1904 | [Britannica 1911, Agriculture], table IX | itself | checked |
| Hay from clover and sown grass | 32.1 | 28.0 to 36.5 | cwt an acre (4.0 t/ha) | the same | the same | itself | checked |
| Hay, usual span | | 10 to 40 | cwt an acre | Buckinghamshire, 1850 | [Caird 1852], p. 5 | itself | checked |
| Meadow never manured, both cuts | 3.1 | 1.8 to 4.0 | t dry/ha | Rothamsted, 2012-16 | [Rothamsted 2019], table 4 | itself | checked |
| The same with P and K, rich in clover | 6.7 where limed | 4.4 to 7.2 | t dry/ha | the same; equal to 96 kg of nitrogen | the same | itself | checked |
| Fattening on the best grass | 1 | 0.57 with hay for a whole year | bullock an acre | Limerick, 1776; the acre may be the Irish one, 1.6 times as large | [Young, Ireland], pp. 2, 136, 155 | itself | checked |
| Sheep over a whole farm: uplands; downs | 1; 0.7 to 0.8 | | sheep; ewes an acre | Cotswolds; Hampshire and Sussex, 1850 | [Caird 1852], pp. 35, 128 | itself | corrected |
| Right that went with a cottage | 2 cows, perhaps 6 to 10 sheep | | beasts | English common fields | [Shaw-Taylor 2025] | itself | checked |
| Average farm: draught, cows, fattening, young, sheep | 12; 13; 9; 16; 389 | | head on 237 acres arable, 279 grass and waste | east of England, 1770 | [Young, East], p. 378 | itself | checked |
| The same | 10.5; 12; 9; 20; 260 | | head on 149 acres arable, 148 grass | north of England, 1768 | [Young, North], pp. 195, 203 | itself | added |
| Draught beasts, mean of what each place said | 9.3; 6.5 | 4 to 5 on good Essex farms | to 100 acres arable (23; 16 to 100 ha) | north 1768; east 1770 | [Young, North], p. 142; [Young, East], pp. 260-261 | itself | checked |
| Draught beasts, counted on the farms | 7.0; 5.1 | | to 100 acres arable (17; 13 to 100 ha) | the same | the two rows of average farms, reckoned here | itself | added |
| Ploughland to a draught beast, by size of farm | 8; 11; 15 | | acres (31; 22; 16 beasts to 100 ha) | farms to 200, to 500, above 500 acres; north 1768 | [Young, North], p. 224 | itself | added |
| Horses in a plough | 3.3 | 2 to 6 | head | both tours | [Young, East], p. 255 | itself | checked |
| Ploughland to a horse | 17 to 22; 15 to 18; 17 to 20 | | acres of crops | Illinois; Ohio; New York, 1911-14 | [USDA 560], table 15 | itself | checked |
| Village almost without grass | 85 cattle, 5 horses, 77 sheep, 42 pigs | | on 135 ha of fields, 7 of grass, 79 of wood; 17 farms | Theyern, Lower Austria, 1829 | [Cunfer 2009], table S5 | itself | checked |
| Nitrogen brought back to the fields | over 90; 21 to 68 | | % of what crops took | Theyern 1829; a Kansas township 1895-1935 | the same, p. 32, table S3 | itself | checked |
| Work with a cow | 114; 165 | | hours a year | Nebraska; Louisiana, 1917-20; how they were milked is not said | [USDA 972], table 2; [USDA 955], table 2 | itself | corrected |
| Feed and milk of those cows | 1.9 t hay and stover, 0.7 grain, 1.6 silage: 2.6 t milk; 0.2 hay, 0.9 meal, 0.5 silage: 1.4 t | | t a year, pasture beside | the same | the same | itself | checked |
| Dung gathered from a cow | 3.5; 1.4 | | t a year | the same | the same | itself | checked |
| Nitrogen in farmyard dung | 6.4; 6.9 | | kg/t (P 1.3, K 10 in the second) | Rothamsted | [Broadbalk page]; [Rothamsted 2019], table 3 | itself | checked |
| Nitrogen of dung found again in the crop | 32 | | % | mangels dunged every year, Rothamsted, about 1880-1900 | [Hall 1905], table XLII | itself | added |
| Nitrogen lost from a heap in a year | 14; 30; 64 | | % | under a roof; open heap; spread thin; England | Voelcker, in [USDA 21], pp. 16-17 | through | checked |
| Dung from a ton of straw | 4 | | tons | Scotland, about 1815, stock fed on turnips | [Sinclair 1821], p. 215 | itself | checked |
| Wheat, never manured; dunged each year | 1.1 to 0.7; 2.1 to 2.8 | | t/ha | Rothamsted, 1852-1914, read off a graph | [Rothamsted 2019], fig. 1 | itself | checked |
| Barley dunged since 1852; since 2001; never fed; P and K only | 6.4; 4.7; 1.1; 1.7 | | t/ha | Rothamsted, 2008-15, read off a graph | [Rothamsted 2019], fig. 8 | itself | checked |
| Barley dunged 1852-71 only, beside barley dunged every year | 94; 79; 71; 68; 65; 54; 53; 50; 48; 42 | never dunged: 21 to 26 | % of it, grain and straw | 1872 to 1876 year by year, then by fives to 1901 | [Hall 1905], table XXXII | itself | added; it replaces a reading off a graph |
| Nitrogen in that soil | 0.33; 0.13; 0.10 | | % | dunged since 1852; 1852-71 only; never; measured in 2008 | [Hoosfield soils] | itself | added |
| Wheat after clover, beside wheat after fallow | +7; +12; -17 | +23 after the best clover | %, grain and straw | Agdell field, Rothamsted, minerals; full manure; unmanured, 5 crops 1875-1903, hay carted | [Hall 1905], table LXVII | itself | added |
| Wheat after beans, beside wheat after fallow | -2; -3; -11 | -13 to -27 after the largest crop | %, grain and straw | the same plots, 8 crops 1855-99 | the same | itself | added |
| Nitrogen in barley after clover; after barley | 78; 44 | | kg/ha; the clover hay itself held 170 | Little Hoos field, 1873-74 | [Hall 1905], table IV | itself | added |
| Nitrogen spared to wheat after beans | 30 | 30 to 40 after peas, 30 after rape and after fallow | kg/ha | Rothamsted, 1986-89 | [McEwen 1990], abstract | summary | added |
| Nitrogen fixed; carried off | 67 and 75; 116 and 116 | | kg/ha a year | beans and peas; grass with clover, cut and partly fertilised; eight sites in Europe, 1991-2012 | [Iannetta 2016], table 3, found through PubMed | itself | checked |
| Nitrogen that clover ploughed in is worth to the next crop | 25; 67 to 82 | | kg/ha | oats, Manitoba; maize, Ontario, modern | [Manitoba] | itself | checked |
| Gain from a year's fallow | 0.6, then 0.14 | | t/ha of wheat | Rothamsted, first 10 years from 1856, next 60 | [Rothamsted, fallow] | itself | checked |
| Unmanured wheat after wheat; after fallow; in four courses with fallow | 0.83; 1.22; 1.59 | | t/ha | Rothamsted, every fourth year 1855-99 | [Hall 1905], table XXVI | itself | added |
| Gain from fallow after a dry autumn; a wet one | 52; 8 | | % of grain and straw | Rothamsted, 1870-1902 | [Hall 1905], table XXV | itself | added |
| Dead weight: ox; sheep; pig; calf | 170; 21; 38; 30 | | kg | England, 1690s | [Broadberry 2010], table 6 | itself | checked |
| Fat pig | 2 | | cwt (102 kg), mean of one large farm | Tipperary, 1776 | [Young, Ireland], p. 168 | itself | added |
| Ox at Smithfield | 370 | Winchester College 575, about 1650 | lb dressed (168; 261 kg) | 1710 | [Curtler 1909], ch. XII | through | corrected |
| Fleece | 1.1; 2.3; 2.5 | 0.9 (moors) to 3.6 (New Leicester) | kg | England 1690s; north 1768; east 1770 | Broadberry, table 6; Young, North, p. 189; East, p. 276; Curtler, ch. XVI | itself | corrected |
| Dead weight lost on the road to London | 28 of a bullock; 7, and 3 of inside fat, of a sheep | | lb | Norfolk, before the railway, "several days" | [Caird 1852], p. 169 | itself | checked |
| Weight lost by driven sheep | under 4 | | % in 20 to 25 days | Wales to London | [Wikipedia, Droving], after a book on drovers' dogs | through | checked, weak |
| Weight lost by driven cattle | 29 | | kg in 300 km, dry season | Ethiopia, 1985 | [Banjaw 1987], abstract | summary | checked |
| Cattle of labourers' households | 2.9; 1.1; 0.7 | | head, mean | southern Sweden, late 1600s; 1780s; 1860s | [Falk 2025], table 4 | itself | checked |
| Poor families with a cow | all; under 1 in 5 | | share | Kenmare; coast south of Cork, 1776 | [Young, Ireland], pp. 87, 79 | itself | checked |
| Labourers with a right to common | 15 | | % | south-east Midlands, end of the 18th century | [Shaw-Taylor 2025] | itself | corrected |
| Farms with milk cows | 73; 77 | | % | United States, 1930; 1940 | US census of agriculture | excerpt | not checked |
| Fish landed; men | 575,000 t; 34,318 always, 8,132 at times | | 14 to 17 t a man | England and Wales, 1905 | [Britannica 1911, Fisheries], table IX and yields, reckoned here | itself | checked |
| The same | 386,000 t; 29,064 and 10,487 | | 10 to 13 t a man | Scotland, 1906 | the same | itself | checked |
| The same | 51,000 t; 8,744 and 17,079 | | 2 to 6 t a man | Ireland, 1905 | the same | itself | checked |
| Landings of a steam trawler | 259 | 213 to 286 | t a year | east coast of England, 1903-05 | the same, reckoned here | itself | checked |
| The same | 200; 193; 266 | | t a year | Grimsby 1883-85; small Scottish ones 1893-94; with the otter trawl 1896-97 | [Garstang 1900], tables IX and XII | itself | added |
| Landings of a sailing trawler | 62; 50; 41; 40 | at least 66 in the 1860s | t a year | Grimsby, 1875-79; 1880-84; 1885-89; 1890-92 | [Garstang 1900], table V, p. 24 | itself | added |
| Catch of a Dutch herring boat | 60, later 50 | 30 to 40 after 1815 | t of fresh fish a year | 1600-1780; later 18th century | [Poulsen 2008], p. 143 | itself | added |
| Its days at sea; its catch a day on the first trip | 100 to 150; 500 to 700 | 200 to 1,200 | days; kg | 1700-60 | [Poulsen 2008], p. 147 | itself | added |
| Its crew | 14 | | men | Vlaardingen, 17th century | [Boelmans Kranenburg 1979], p. 70 | itself | added |
| Cod to a man | 900 to 1,000 | 550 to 1,310 | fish of 10 lb a season (4.3 t) | Lofoten, 1877-96 | [Norway 1900] | itself | checked |
| Wet fish to a boat of six | 200 to 300 | up to 500 | cwt in 13 weeks, "a good catch" | Shetland, about 1870 | [Shetland], ch. 23 | itself | checked |
| River fisher's catch | 3.9 | up to 10 | t a year where fishers are few; 38 kg/ha of flood plain, 40 to 60 where well fished | tropics, 1970s | [Welcomme], fig. 1 and 3 | itself | checked |

[Broadberry 2010]: https://warwick.ac.uk/fac/soc/economics/research/centres/cage/manage/publications/21.2010_broadberry_complete.pdf
[Hernández Adell 2016]: https://ddd.uab.cat/pub/artpub/2016/166292/14740656a2016m10v27n2p187.pdf
[CBS 2023]: https://longreads.cbs.nl/the-netherlands-in-numbers-2023/how-much-milk-does-a-cow-produce
[Caird 1852]: https://archive.org/stream/englishagricultu00cairuoft/englishagricultu00cairuoft_djvu.txt
[Young, Ireland]: https://archive.org/stream/tourinireland02youniala/tourinireland02youniala_djvu.txt
[Young, North]: https://archive.org/stream/sixmonthstourthr04youn/sixmonthstourthr04youn_djvu.txt
[Young, East]: https://archive.org/stream/farmerstourthrou04youn/farmerstourthrou04youn_djvu.txt
[Britannica 1911, Dairy]: https://en.wikisource.org/wiki/1911_Encyclop%C3%A6dia_Britannica/Dairy_and_Dairy-farming
[Britannica 1911, Agriculture]: https://en.wikisource.org/wiki/Page:EB1911_-_Volume_01.djvu/439
[Britannica 1911, Fisheries]: https://en.wikisource.org/wiki/1911_Encyclop%C3%A6dia_Britannica/Fisheries
[Garstang 1900]: https://archive.org/stream/journalofmarineb06mari/journalofmarineb06mari_djvu.txt
[Poulsen 2008]: https://vbn.aau.dk/ws/files/223698126/PoulsenB_Dutch_Herring_An_Environmental_History1600_1860_2008.pdf
[Boelmans Kranenburg 1979]: https://hvv-vlaardingen.nl/wp-content/uploads/2021/12/JB-1979-Vlaardingens-visserij-van-1750-tot-1795-H.-Boelmans-Kranenburg.pdf
[Hall 1905]: https://archive.org/stream/bookofrothamsted00hallrich/bookofrothamsted00hallrich_djvu.txt
[Hoosfield soils]: https://www.era.rothamsted.ac.uk/info/rhb2/hfsoils
[McEwen 1990]: https://www.cambridge.org/core/product/identifier/S0021859600075146/type/journal_article
[USDA 560]: https://archive.org/stream/costofkeepingfar560coop/costofkeepingfar560coop_djvu.txt
[USDA 955]: https://archive.org/stream/unitrequirements955bain/unitrequirements955bain_djvu.txt
[USDA 972]: https://archive.org/stream/unitrequirements972bain/unitrequirements972bain_djvu.txt
[USDA 21]: https://archive.org/stream/CAT87201444/farmbul0021_djvu.txt
[Rothamsted 2019]: https://www.rothamsted.ac.uk/sites/default/files/national-capability/long-term-experiments/Web_LTE%20Guidebook_2019%20Final2.pdf
[Broadbalk page]: https://www.era.rothamsted.ac.uk/experiment/rbk1
[Rothamsted, fallow]: https://era.rothamsted.ac.uk/experiment/rwf3
[Shaw-Taylor 2025]: https://www.campop.geog.cam.ac.uk/blog/2025/02/06/common-land/
[Cunfer 2009]: https://www.environmentandsociety.org/sites/default/files/key_docs/cunfer_krausmann_2009_4.pdf
[Sinclair 1821]: https://archive.org/stream/codeofagricultur00sinc/codeofagricultur00sinc_djvu.txt
[Iannetta 2016]: https://doi.org/10.3389/fpls.2016.01700
[Manitoba]: https://gov.mb.ca/agriculture/crops/soil-fertility/underseeded-red-clover-in-winter-wheat.html
[Curtler 1909]: https://www.gutenberg.org/files/16594/16594.txt
[Wikipedia, Droving]: https://en.wikipedia.org/wiki/Droving
[Banjaw 1987]: https://agris.fao.org/search/en/records/6472522753aa8c8963061d72
[Falk 2025]: https://www.cambridge.org/core/product/1B59BB3ACA4C859C092EC29D2299FCB1/core-reader
[Norway 1900]: https://runeberg.org/norparis/0373.html
[Shetland]: https://electricscotland.com/History/shetland/part2chapter23.htm
[Welcomme]: https://www.fao.org/4/AC673B/AC673B09.htm

## Shapes and causes

**Dung is a savings bank and not a wage.** Two plots of barley at Rothamsted get the same 35 t a
year. The one dunged since 1852 bore 6.4 t/ha about 2010, the one dunged since 2001 bore 4.7. A third
was dunged for twenty years and then no more. Half of what it had gained was gone after about six
years, and a quarter was still there after thirty. In 2008 its soil still held a third more nitrogen
than soil that was never dunged. Allen (2008,
[abstract](https://ideas.repec.org/a/cup/jechis/v68y2008i01p182-210_00.html)) holds this slowness to be
why England's harvests rose so gradually, and gives legumes about half of the rise. In the game all
the nitrogen in dung can be reached at once and a quarter of what lies in reach is lost each year.

We would add one number to each field, its mould: a third of the nitrogen in dung and clover roots
feeds the next crop, the rest goes into the mould, and the mould gives back about 4 in 100 a year.
Put through the game's own law for a hungry crop, this follows the thirty measured years closely
(reckoned here; 4 to 6 in 100 fit about equally well). **It does so only if more than half of what
is set free is lost before a crop takes it.** With nothing lost, the same numbers leave the soil far
too rich: 57 in 100 of the dunged crop after 28 years, where 42 was measured. So the mould and a
larger `LOST_N` belong together.

**Milk follows feed before it follows breed.** In 1865 a Dutch cow gave four times as much as a
Spanish one. From the 1930s to now the Dutch yield grew 2.6 times. The game's
ideas multiply to 2.6 over three centuries, or 3.4 t, where the Dutch cow gives 9.2. Up to 1930
the game keeps pace: 2.2 t, where the six countries had 1.3 to 3.3.

**A fat beast loses, a lean one hardly.** From Castle Acre to London is about 160 km. At the game's
own speeds that is 8 days for cattle and 11 for sheep. Then Hudson's bullock lost some 0.5 in 100 a
day and his sheep 0.7 to 1.0 (reckoned here, with a dead weight of 320 kg and of 41 kg, which are
guesses). Welsh sheep grazed their way to London and lost less than 4 in 100 in over three weeks. The
railway saved Hudson 600 pounds a year, so fattening far from town should begin with it.

**Herds can live without grass.** Theyern kept five cattle to a farm on straw, stubble, fallow and
the woods, for their dung. A farm of ploughland is held back by straw: a ton of it makes four of
dung.

**A small farm keeps twice the horses for its land.** Below 80 ha Young found a horse to 3.2 ha of
ploughland, above 200 ha one to 6. This is the clearest gain of a large farm in his books.

**Fallow pays in dry autumns.** Over 32 years at Rothamsted it raised the next wheat by half when
the autumn had been dry and by a twelfth when it had been wet, because rain washes out what the
resting ground has set free. In a wet country fallow is for weeds only.

**A crowded water pays each man less.** With each further fisher on a square kilometre of flood plain
the catch of every one falls by 9 in 100. In the North Sea a sailing trawler brought home 66 t a year
or more in the 1860s and 40 about 1890; a steam trawler's voyage brought 8.3 t in 1903 and 7.1 in 1905
(reckoned here).

## Where the game asks the wrong question

- **"How much does a breed add to what a herd gives?"** It should ask for milk, wool and carcass
  apart: milk grew sevenfold since 1750, and fleeces and carcasses nothing like it.
- **"How long does a herd keep its young?"** It should ask first which of them are kept at all.
- **"How much nitrogen do beans leave?"** About none. In a modern trial wheat after beans needed 30
  kg less nitrogen than wheat after wheat, but so did wheat after rape and after fallow, which fix
  none. They help because they break the run of corn, which `SAME_AGAIN` already rewards. As it
  stands the game pays for them twice.
- **"What does fallow put into the ground?"** Something, if the autumn is dry, and little otherwise.
  Its steady work is on weeds. Broadbalk sank after the First World War when hands for weeding were
  short, and recovered once parts of it lay fallow. `REST_SHARE` has this right, so `soil.rest` should
  be about weeds and hands first.
- **"How many beasts pull a plough?"** The game gives every farmer of 1750 the two that Young had to
  preach. The third and fourth horse were the slack that better farming took out. But the slack in
  the whole herd was smaller than in the plough: counted farm by farm, 13 to 17 beasts stood on 100 ha
  of ploughland, against 9 in the game.
- **`DUNG_KEPT` stands beside a dung that is already counted as spread.** Six kilograms a tonne is
  what reaches the field at Rothamsted. The product, 18 kg of nitrogen a cow and year, is
  still sound, since 5 t gathered is generous. Mend both or neither.

## What could not be found

- Hours at sea. Ours are guesses laid over catch and season: 10 to 12 hours a day for the Dutch, 3,000
  to 3,500 hours a year for smacks of five men and trawlers of nine (both crews are guesses too), 60 to
  70 hours a week in Shetland, 700 to 1,000 a season in Lofoten, 2,600 to 3,000 a year for the British
  fleet. Fish carried to London from the trawlers' fleets is missing from the landings of 1905; the sum
  over all fishermen, 14 to 17 t a man, does not hang on it.
- Any hours or catch for nets from the beach; catch by the hour from English rivers; a motor trawler's
  landings.
- Hay for an ox or a sheep in the 18th century.
- Allen's and Chorley's own nitrogen tables, Bateman's American milk yields, Krausmann's Austrian
  herds: behind payment.
- Share of English farms with a cow. Milk and draught in China, India and Africa.
- Meat from a hectare of pasture before 1900.

Struck by the second reader, because no source shows it: that soil needs about sixty years to settle;
the 350 hours for `fish.shore`; milk cows on 68 in 100 American farms in 1950.
Struck because better evidence speaks against it: that clover should leave less than it does now;
that a pig should give only 0.045 t; that fat sheep should lose 0.012 a day, which took the way to
London for a week, where the game's own sheep need eleven days.

## Who disagrees about what

- **How much a herring boat caught.** Tobias Gentleman (1614), in `numbers/goods.csv`, reckons with 100
  lasts a summer, 24 men and a last of a tonne, which made 200 hours a tonne. Poulsen counted real
  landings: about 30 lasts a year, of nearly two tonnes each, and the crew was 14. Take Poulsen.
  Gentleman wrote to raise money.
- **What clover leaves.** Iannetta finds that cut grass with clover fixes no more than is carried off. Hall's
  own fields grew richer although the hay was carted: the soil gained nitrogen, and wheat, roots
  and barley all bore more. Take Hall, whose clover stood alone and got no nitrogen.
- **What fallow is worth.** Rothamsted's page says 0.6 t/ha and later 0.14. Hall, for every fourth year
  of 1855 to 1899, has 0.4, and 0.8 where the fallow stood in a rotation. They compare different
  fields and years, and the rain of the autumn decides most of it.
- **How long dung lasts.** In Hoosfield a quarter of the gain was left after thirty years. On the
  Exhaustion Land next to it what was left did very little until fresh nitrogen was given. Take
  Hoosfield for nitrogen and the other as a warning for phosphorus and potassium.
- **How many calves were reared.** Broadberry and his colleagues let only 21 in 100 be killed for veal.
  Young's dairymen reared half or fewer. Both can be true: the calves of the dairies went to other
  farmers. Take half for a dairy and four in five for the country.
- **How heavy a pig was.** Broadberry's 38 kg counts every pig killed, Young's 100 kg the fat ones of one
  good farm. The game's 64 kg may stand.
- **How heavy cattle were.** Broadberry's 375 lb about 1700 and Smithfield's 370 in 1710 agree. Curtler,
  who gives the second, doubts it, since Winchester College bought oxen of 575. Take 0.19 to 0.20 t
  for a usual beast; a college bought the best.
- **How heavy a fleece was.** Broadberry has 2.45 lb about 1700, Young 5 and 5.5 about 1770. Young asked
  large farmers, so 2 kg is a fair middle.
- **How many draught beasts there were.** Young disagrees with himself: 9.3 and 6.5 to 100 acres by
  asking each place, 7.0 and 5.1 by counting the farms. Take the count.
- **How much medieval England grew.** Clark thinks far more than Broadberry allows. The first reader
  saw [the answer](https://kar.kent.ac.uk/id/document/267456) and not Clark; the second saw neither.
  Nothing above hangs on it. Broadberry's yields of beasts are drawn between few points, with prices
  to fill the gaps, and the authors call them provisional.

*How it was read: web pages through a tool that reports what it finds, old books as text and PDFs by eye
in a browser pane. The tool keeps a copy of any PDF it is given in the session's own folder; that
happened to the European milk paper. One link, Van Bochove on the Dutch herring fishery (tseg.nl),
started a download instead of opening; it was not read.*
