# What households buy, how long they work, what they are paid

Read on 23 December 2026 and checked the same evening by a second reader, who opened the sources again. For `facts/people/wants.toml`, `facts/people/trades.toml` and `crates/people`. "My sum" is one of us reckoning from a source's figures. Papers were searched for their tables, not read from end to end.

**What the check changed.** Nearly every figure stood. These did not:

- **Housework in 1900.** The game's 7.5 hours is about right. The 12 to 14 hours come from mothers of many children, half of them in London.
- **The young.** Mill boys were set beside grown spinners, who were skilled men. Beside a common labourer their share was half as large again, or twice as large.
- **Learning.** The rate of 0.11 rests on the game's own guess that a mason learns for four years. He was bound for seven, and over seven it is 0.06.
- **The American figures from 1996 on** stand on a wider base than those before. On one base food is 15 and not 13, and travel went on growing.
- **Single budgets.** Eden's labourer spent 66 on food and not 71: his clogs had been counted in.

## What the game should take from it

**1. Put a read table at the head of `wants.toml`.** The one there was reckoned from memory. In hundredths of all spending:

| | food | drink | fuel, light, soap | room | clothes | things | travel | care | the rest |
|---|---|---|---|---|---|---|---|---|---|
| England, decent family, 1750 (pieced together) | 55 | 11 | 9 | 7 | 11 | 6 | 0 | under 1, with school and clubs | 0 |
| The same, 1840 to 1854 | 55 | 6 | 9 | 10 | 11 | 6 | 0 | under 3, with school and clubs | 1 |
| Germany, workers, 1907 | 52 | not said | 4 | 17 | 11 | in the rest | in the rest | in the rest | 16 |
| United States, 1950 | 30 | 2 | in room | 27, with fuel and furniture | 12 | in room | 13 | 5 | 11 |
| United States, all, 2002, on the same base (my sum) | 15 | 1 | in room | 38, the same | 5 | in room | 22 | 7 | 13 |

For 1750 the aim of 55 for food is the low end. It belongs to a family that Horrell herself calls respectable, and her clothes, furniture and beer come from other sources than budgets. In budgets found from the 1790s, a dear time, food alone took 66 to 78. I would aim at 65 to 70 for food and beer together, 5 to 7 for room (12 is too much) and next to nothing for travel. Clothes at 8 can stay: found budgets have 5 to 7 (`comparison/numbers/world.csv`), Horrell 11. In late years clothes at 2 are too low: take 4 to 5.

**The row of 1900 is wrong in its prices and its purse, not only in its weights.** It gives a grown person 1,400 hours to spend and food at 300 hours a unit. A town family of 1904 spent 22s 6d a week on food. At a labourer's 57 pence a day (`world.csv`) that is 560 to 590 hours a year for each grown body, out of a purse of about 900, a child counted as 0.6 (my sum). At 550 and 900 the game's own formula gives food 46 as it is, and 56 with a weight of 80. Workers then really gave it 50 to 63.

**2. Let the poor eat better when they earn more.** See "the wrong question". It matters more than any weight. The check made this stronger: among English labourers of the 1790s food rose as fast as the purse, or a little faster (1.07).

**3. The working year should rise before it falls, but how much is disputed.** `YEAR_HOURS` is 2,576 for ever, and only two laws shorten it, to 2,453 in 1847 and 1,963 in 1919 (my sum). For a man in full work I would take:

| 1750 | 1800 to 1856 | 1873 | 1900 | 1930 | 1950 | 1980 | 2000 | 2019 |
|---|---|---|---|---|---|---|---|---|
| 2,700 | 3,200 | 2,750 | 2,650 | 2,250 | 2,050 | 1,700 | 1,600 | 1,545 |

Voth's own figures, weighted by how many men worked on the land and off it, are 2,668, then 3,293, then 3,196. For 1856 there is 3,185, and 2,744 for 1873, so the great fall came in those few years. The rise before 1800 is the weak part. It leans on 19 to 35 farm workers a date, and Clark thinks farm hands may have worked 3,300 hours all along. From 1950 the figures are for all workers, part-time ones too, and two series lie up to 105 hours apart; I take the middle.

This is the year of a man who has work. London builders of 1700 to 1710 found perhaps 180 to 220 days. That belongs to finding work in the game, not to `YEAR_HOURS`.

**4. Housework grew before 1900, by less than the first reading said.** Take `HOUSE_HOURS` 5 in 1750 and 7.5 from about 1900, with `CHILD_HOURS` on top as now. Real homes then had about 6 a day in 1750, children counted, and 8 to 9 in 1900. Two readings meet there. An American man and woman of 25 to 54 together did 54 hours a week in 1900, which is 7.7 a day. And in the British study London alone adds 3.2 hours, so that its family of five elsewhere, with a wife at home, has 8 to 9 hours in 1900 and 10 in the 1930s (my sum). `HOUSE_LEAST` (0.3) is too low: the American pair still did 48 hours in 2005. Take 0.7. `HOUSE_BY_WOMEN` (0.85 always) was 0.93 in 1900 and 0.64 in 2005.

**5. The young do less than the game thinks up to about 17, and no less from 20.** Its curve gives a boy of 14 0.65 of a man's work, one of 16 0.90 and one of 18 all of it. What counts is his pay beside a common labourer's, since learning a trade is reckoned apart (`LEARNER`, `work_years`). In the mills of 1833 it was 0.31 to 0.41 at 14, 0.46 to 0.60 at 16, 0.78 to 1.02 at 18 and about 1 at 20 (my sum). On farms a boy earned half a man's pay or less until about 16. Let the curve in `Ages::new` run from 10 to 20 instead of 8 to 18: that gives 0.35, 0.65, 0.90 and 1. Pay also fell with age. In the mills it was 0.93 at 37 to 44, 0.74 at 45 to 50 and 0.67 at 51 to 60. On farms it was highest at 30 to 35. `TIRES_FROM` (54) is late for work that needs strength.

**6. Learning.** Settle the mason's years before the rate. A craftsman had half as much again as his labourer from 1755 to 1913. Over the game's four years that is 0.11 a year, over the seven he was bound for 0.06, and many left early. In 1949 he had a quarter more. The number matters little: it prices only trades nobody has been hired for yet. `LEARNING` can stay at 0.06.

**7. `HER_YEAR` (0.5) is too high for wives.** Take 0.3 in 1750. If wives in steady work had a full year it comes to 0.43, and if they had the one or two days a week that the authors assume, to about 0.2 (my sum). Even fewer worked for pay in 1900: about one wife in ten by the census, which overlooked many.

**8. The rich.** Houses with £150 to £200 a year and more, about 1900, gave 5 to 9 in a hundred to servants' wages. From £700 up, 9 to 11 went to dress. Above £800 they kept back 6 to 10. Food and all the housekeeping fell to 13 at £10,000. Rent weighs less as the purse grows: a London writer of 1913 reckoned a third at 24 shillings a week, a sixth at £500 a year and an eighth at £2,000.

## Figures

Opened: **S** the source itself, **Q** another work that quotes it, **A** an abstract or a search result only. Check: "checked" means the second reader saw the figure in the source and worked the sum again.

| What | Value | Range | Unit | When, where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| Food without beer | 55.5; 62.1; 55.5 | 55 to 62 | % of spending | 1750; 1787-96; 1840-54, respectable rural and market-town families in England | Horrell 2023, table 1, my sum of its rows, [LSE](https://researchonline.lse.ac.uk/id/eprint/117518/3/Horrell_household_consumption_published.pdf) | S | corrected (a tenth, twice); put together by the author, food as in 1650 |
| Beer and ale | 11.0; 8.4; 6.0 | 6 to 11 | % of spending | the same | the same | S | checked |
| Fuel | 6.6; 4.8; 4.1 | 4 to 8 | % of spending | the same | the same | S | checked |
| Candles and soap | 2.1; 3.6; 4.4 | 2 to 4.4 | % of spending | the same | the same | S | checked |
| Rent | 7.0; 5.5; 9.6 | 3 to 10 | % of spending | the same | the same | S | checked; 1750 is reckoned from what a house cost to build, not from rents paid |
| Clothes | 11.1; 9.5; 10.9 | 5.5 to 11.5 | % of spending | the same | the same | S | checked |
| Furniture and household goods | 6.1; 5.7; 6.5 | 4 to 6.5 | % of spending | the same | the same | S | checked |
| School, clubs, other services | 0.6; 0.1; 2.6 | 0 to 2.6 | % of spending | the same | the same | S | checked |
| Food, single families | 75; 78; 66; 69; 77 | 66 to 78 | % of spending | 1795, Cumberland: two miners on £44 and £48, a labourer on £21, weavers on £58 and £29 | Eden 1797, vol. 2, Alston and Wetheral, my sum, [text](https://archive.org/stream/b28773135_0002/b28773135_0002_djvu.txt) | S | corrected: the labourer had 71 with his clogs in it, the first weaver 72 with candles; the miners were not poor |
| Rent, the two miners | 6.8; 6.3 | two families | % of spending | the same | the same | S | checked |
| Food: on relief; poor; comfortable | 70.9; 67.4; 62.4 | 62 to 71 | % of spending | Belgian workmen, 1853 | Engel 1857, table 6, in Chai and Moneta, table 1, [paper](https://www.db-thueringen.de/servlets/MCRFileNodeServlet/dbt_derivate_00020549/0802%20Chai%20Moneta.pdf) | Q | checked |
| Clothes; housing; heating, the same three | 11.7, 13.2, 14.0; 8.7, 8.3, 9.0; 5.6, 5.5, 5.4 | as given | % of spending | the same | the same | Q | checked |
| Health; schooling, the same three | 1.7, 2.8, 4.3; 0.4, 1.1, 1.2 | as given | % of spending | the same | the same | Q | checked |
| Food | 63, the middle family 60 | 57 to 67 by income, from memory | % of income | 1904, 990 town workmen's families, United Kingdom | Board of Trade returns in Gazeley and Newell 2007, table 5, [IZA](https://repec.iza.org/dp3046.pdf); the 60 from a search result for [Gazeley and others 2022](https://onlinelibrary.wiley.com/doi/10.1111/ehr.13079) | S, A | checked; the 57 to 67 not |
| How food answers income, between families of 25-30s and 35-40s | 0.72 | 0.6 to 0.8 | % for 1% | the same | the same, table 3, my sum from the middles of the classes | S | checked; 0.63 from the 990 returns that survive |
| Food; housing; clothes; heat and light; the rest | 52.0; 17.0; 11.2; 4.3; 15.5 | unskilled 52.8; 18.4; 10.6; 4.1; 14.1 | % of spending | 1907-08, 522 workers' families, German towns | Reich Statistical Office 1909, [GHDI](https://germanhistorydocs.org/en/wilhelmine-germany-and-the-first-world-war-1890-1918/household-income-and-expenses-1909.pdf) | Q | checked |
| The same, teachers | 34.7; 21.0; 14.8; 3.7; 25.8 | as given | % of spending | the same, 79 families | the same | Q | checked |
| Food | 56 | other readers say 56.8 | % of spending | 1921-22, 2,473 workers' families, Bombay | Bombay Labour Office in the [Sussex report](https://www.sussex.ac.uk/globalincomeinequality/documents/india-report-for-gii.pdf) | Q | the 56 checked, the 56.8 not |
| A workman on 30s a week: food; rent; firing; clothes; beer and tobacco | 41; 23; 7; 7; 9 | one model budget | % of income | 1901, London | Morrison, Cornhill Magazine, [text](https://longhurst.ca/Longhurst/Longhurst_associations/squires_a_workman's_budget.html) | S | checked |
| Rent of labourers on 23 to 24s | 31 | 21 to 35 | % of the man's wage | about 1910-12, Lambeth, five families with 4 to 6 children | Pember Reeves 1913, ch. 6, my sum, [Gutenberg](https://gutenberg.org/ebooks/58691.txt.utf-8) | S | corrected: 33 is the author's round third |
| A clerk on £150: food; rent and rates; clothes; fuel and light; rail; papers and books | 32; 21; 17; 7; 5; 3 | one model budget | % of income | 1901, London | Layard, Cornhill, [collected](https://victorianlondon.org/finance/money.htm) | Q | checked |
| £700 a year: food; rent, rates and gas; dress; travel; servants' wages; doctor | 21; 21; 9; 9; 7; 5 | one real budget | % of income | 1888, London | Layard, Nineteenth Century, the same page | Q | checked |
| £800 a year: housekeeping; rent; clothes; servants' wages; savings | 26; 16; 11; 5; 6 | one model budget | % of income | 1901, London | Colmore, Cornhill, June, [text](https://archive.org/stream/sim_cornhill-magazine_1901-06_10_60/sim_cornhill-magazine_1901-06_10_60_djvu.txt) | S | checked |
| £10,000 a year: housekeeping; two houses; dress; stables; school and children; servants' wages; charity | 13; 33; 10; 7; 6; 4; 4 | one model budget | % of £9,000 spent | 1901 | Agnew, Cornhill, August, [text](https://archive.org/stream/sim_cornhill-magazine_1901-08_11_62/sim_cornhill-magazine_1901-08_11_62_djvu.txt) | S | checked; dress holds the couple's private spending too |
| Living-in servants' wages | 7 | 5 to 9 | % of income | 1888-1905, houses with £150-200 and more | Outram 2017, p. 16, [White Rose](https://eprints.whiterose.ac.uk/id/eprint/99036/3/Outram%20Domestic.pdf) | S | checked |
| Food | 42.5; 38.2; 33.6; 29.7; 24.3; 19.3; 13.8; 13.1 | on the base of 1950 the last two are 15.7; 15.1 (my sum) | % of spending | United States, 1901; 1918; 1934-36; 1950; 1960; 1972; 1996; 2002 (workers' families to 1936, towns only in 1960) | BLS 2006, tables 5, 8, 11, 14, 17, 20, 26, 29, [report](https://www.bls.gov/opub/100-years-of-u-s-consumer-spending.pdf) | S | checked, base differs, see below the table |
| Housing with fuel and furniture | 23.3; 23.3; 32.0; 27.2; 29.5; 30.8; 32.1; 32.8 | rent alone 13.0 in 1918; the last two 36.5; 37.7 on the base of 1950 | % of spending | the same | the same | S | checked, base differs |
| Clothes | 14.0; 16.6; 10.6; 11.5; 10.4; 7.8; 5.1; 4.2 | the last two 5.8; 4.8 on the base of 1950 | % of spending | the same | the same | S | checked, base differs |
| Travel | 8.3; 13.4; 14.7; 19.3; 18.7; 19.1 | the last two 21.3; 21.9 on the base of 1950 | % of spending | the same, from 1934-36 | the same | S | checked, base differs |
| Care, paid by the household | 5.2; 3.9; 5.2; 6.6; 6.4; 5.3; 5.9 | the last two 6.0; 6.7 on the base of 1950 | % of spending | the same without 1918 | the same | S | checked, base differs |
| Entertainment; reading and schooling | 1.6, 5.4, 4.4, 4.0, 8.6, 5.3, 5.1; 1.1, 0.5, 1.5, 2.0, 1.9, 2.1, 2.1 | as given | % of spending | the same without 1918 | the same | S | checked, base differs |
| Food, all consumers | 32.7; 33.9; 31.0; 24.9; 19.1 | the first three count meals in hotels and may be up to 5 off | % of spending | United Kingdom, 1900; 1920; 1940; 1960; 1976 | Stone and Rowe, and official, in [Hansard, 1 Feb 1978](https://api.parliament.uk/historic-hansard/written-answers/1978/feb/01/food-household-expenditure) | Q | checked; the source says the two series may lie 5 apart, not which is higher |
| Food; housing; clothes; tobacco; alcohol | 33, 16; 9, 18; 10, 5; 6, 1; 3, 3 | as given | % of spending | United Kingdom, 1957 and 2017 | [ONS](https://blog.ons.gov.uk/2018/01/18/celebrating-60-years-of-family-spending/) | S | checked |
| Travel; housing and fuel; recreation | 14.4; 13.4; 13.0 | housing 16.9 with mortgage interest | % of spending | United Kingdom, 2018-19 | [ONS, corrected version](https://www.ons.gov.uk/peoplepopulationandcommunity/personalandhouseholdfinances/expenditure/bulletins/familyspendingintheuk/april2018tomarch2019), my sum | S | corrected: the office replaced its first version in 2021 |
| Poorest and richest tenth: food; housing; recreation | 14, 7; 28, 18; 10, 14 | as given | % of spending | the same | the same | S | corrected with it |
| Food, housing and fuel, couples on relief and on average pay | 62, 50; 60, 48 | 60 to 66; 44 to 52 | % of spending | United Kingdom, 1953 and 1976 | [Hansard, 24 Feb 1978](https://api.parliament.uk/historic-hansard/written-answers/1978/feb/24/personal-incomes) | S | checked |
| How wants answer spending: grain; meat and dairy; other food and drink; clothes; housing; furnishings; care; travel; recreation and school | 0.29; 0.42; 0.56; 0.81; 1.20; 1.04; 1.32; 1.16; 1.24 | second set of data: grain 0.34 in Tanzania, 0.65 in middling countries, 0.1 in the richest; meat and dairy 1.63, falling to 0.6 | % for 1% | 114 countries, 1996 | Reimer and Hertel 2003, tables 1 and D-1, [GTAP](https://www.gtap.agecon.purdue.edu/resources/res_download.asp?D_ID=2872) | S | checked |
| How heating; journeys; light answer income, at their peaks | 2.3; 3.0; 4.0 | about 1 by 1950, 0.5 since; light 0.2 to 0.3 | % for 1% | United Kingdom, about 1830; 1860s-70s; later 19th century | Fouquet 2014, [LSE](https://researchonline.lse.ac.uk/id/eprint/59070) | S | checked; heating fell to 0.5 before 1950 and rose again |
| How journeys and light answer their price | -1.5; -1.0; -0.5 | -0.1 to -1.5 | % for 1% | United Kingdom, 1870s-80s; 1900; 1950 | the same, and [Fouquet 2015](https://www.cccep.ac.uk/wp-content/uploads/2015/10/Working-Paper-209-Fouquet.pdf) | S | checked |
| How cereals; meat answer their price | -0.61, -0.43; -0.78, -0.60 | 0.36 to 0.83 | % for 1% | poor and rich countries, 162 of them | Green and others 2013, BMJ, [abstract](https://researchonline.lshtm.ac.uk/id/eprint/989908) | A | checked in the abstract; the higher figure is the poor countries' |
| Working year, mostly men | 2,576; 3,328; 3,356 | weighted by trade 2,668; 3,293; 3,196; bounds 2,284-2,868; 3,060-3,596; 2,784-3,928 | hours | 1760; 1800; 1830, London and the North | Voth 2001, tables 5 to 7, [CREI](https://www.crei.cat/wp-content/uploads/users/working-papers/voth_longestyears.pdf) | S | checked |
| Days worked | 286; 280 | 257 to 286 from 1560 | days a year | 1700-32; 1771, England | Clark and van der Werf 1998 in Allen and Weisdorf 2010, table 2, [paper](https://www.economics.ku.dk/research/publications/wp/dp_2010/1014.pdf/) | Q | checked |
| Days a day-labourer needed to earn a yearly man's pay | 289; 327; 339; 316 | as given | days a year | 1750s; 1790s; 1810s; 1840s, England | Humphries and Weisdorf 2016, table A1, my sum, [Oxford](https://ora.ox.ac.uk/objects/uuid:f2ac0a5a-d887-4f41-9878-cea22072fcd4/files/swd375w785) | S | checked; working paper, the version printed in 2019 was not opened |
| Working year, full-time to 1938, all workers after | 2,755; 2,656; 2,656; 2,257; 2,112; 1,919; 1,758; 1,653 | as given | hours | United Kingdom, 1870; 1900; 1913; 1929; 1950; 1973; 1980; 2000 | Huberman and Minns 2007, table 3, [LSE](https://personal.lse.ac.uk/minns/Huberman_Minns_EEH_2007.pdf) | S | checked |
| The same elsewhere in 1870; 1913; 1950; 2000 | 3,284, 2,723, 2,372, 1,463; 3,168, 2,933, 2,045, 1,443; 3,096, 2,900, 2,008, 1,878 | as given | hours | Germany; France; United States | the same | S | checked |
| Days off, holidays and vacation, Sundays apart | 14; 20; 30; 28; 32.5 | United States 4 to 23 | days a year | United Kingdom, 1870; 1900; 1938; 1980; 2000 | the same, table 2 | S | checked |
| Working year, all workers | 1,545; 1,797; 1,963; 2,580; 2,383 | Korea 2,919 in 1970 | hours | United Kingdom, United States, Korea 2019; India, China 2017 | [Our World in Data](https://ourworldindata.org/grapher/annual-working-hours-per-worker) | Q | checked |
| Women's paid; unpaid hours | 3,070; 1,086 | without witnesses close to the crime 2,298; 1,275 | hours a year | London, 1748-61 | Sheng 2023, tables 10, 11, 13, [Cambridge](https://www.cambridge.org/core/product/9060491EF8CA09D4819A9BE537D44A47/core-reader) | S | checked; the author calls the levels unreliable |
| Wives in paid work: steady; now and then; none | 35; 25; 40 | when they work, 48 to 124 days a year; by census 25 in 1851, 10 in the 1900s | % of wives | 1750-1850, English budgets | Horrell, Humphries and Weisdorf 2022, pp. 5-6, [LSE](https://researchonline.lse.ac.uk/id/eprint/110503/3/Horrell_beyond_the_male_breadwinner_published.pdf); the census in the next row's paper, p. 16 | S | checked |
| Housework of a woman | 6; 12 to 14 | 8 to 9 and 2 for children in 1948 | hours a day | 1720-1850; 1850-1933, Britain, 46 cases | Horrell and Humphries 2026, pp. 12-16, [Oxford](https://ora.ox.ac.uk/objects/uuid:142e0421-b004-404d-8b9d-1e8991782b2a/files/rmg74qp87n) | S | checked; half the cases from London, which adds 3.2 hours; paid work takes 6.3 off, each member adds 0.3 |
| Housework at 25 to 54, women; men | 50.4, 45.9, 42.4, 31.1; 3.7, 5.8, 11.0, 17.3 | as given | hours a week | United States, 1900; 1930; 1960; 2005 | Ramey and Francis 2009, table 4, [paper](https://econweb.ucsd.edu/~vramey/research/Century_Published.pdf) | S | corrected: men in 1960 did 11.0; 12.0 is 1970 |
| Pay beside a town labourer: farm labourer; collier; builder; fitter; printer; clerk; doctor; schoolmaster; engineer | 0.83; 1.11; 1.47; 2.10; 2.23; 3.07; 2.99; 0.77; 6.6 | in 1851: 0.65; 1.24; 1.48; 1.87; 1.67; 5.3; 4.5; 1.8; 10.7 | times | men, England and Wales, 1755 | Williamson 1982 in Lindert and Williamson 1983, in [Munro's notes](https://www.economics.utoronto.ca/munro5/3STANDLV2.pdf), table 3, my sum | Q | checked |
| Skilled over unskilled: building; engineering | 1.60, 1.58, 1.50, 1.16, 1.33, 1.24; 1.89, 1.80, 1.86, 1.31, 1.34, 1.16 | railway and pig iron 2.4 in 1886 | times | Britain, 1886; 1906; 1913; 1920; 1938; 1949 | Knowles and Robertson in Gazeley and others 2023, table 4, [Stirling](https://storre.stir.ac.uk/bitstream/1893/34825/1/inequkFeb23.pdf) | Q | checked |
| Pay beside a hand mover of goods: cook; clerk; mason; machinist; teacher; nurse; manager; engineer; doctor | 0.81; 1.21; 1.29; 1.40; 1.68; 1.93; 2.33; 2.56; 3.62 | maid 0.77, truck driver 1.33, mine machine hand 1.73 | times | United States, 2019, full time | [BLS](https://www.bls.gov/cps/aa2019/cpsaat39.htm), table 39, my sum | S | checked; the clerk keeps books (an office clerk had 1.08), the manager is the mean of all managers |
| A woman's middle pay over a man's | 0.51; 0.46; 0.47; 0.53; 0.54; 0.64; 0.69; 0.75; 0.81 | as given | share | Britain, 1886; 1906; 1938; 1960; 1970; 1980; 1990; 2000; 2010 | Gazeley, [Sussex table 7](https://www.sussex.ac.uk/britishlivingstandards/documents/t07-changes-in-gender-inequality-1886-2010.pdf) | S | checked |
| A man's pay by age, 31 to 36 being 1: 13; 14; 16; 18; 20; 25; 30; 37-44; 45-50; 51-60 | 0.18; 0.21; 0.30; 0.51; 0.59; 0.83; 0.93; 0.93; 0.74; 0.67 | few above 50 | share | cotton mills, Lancashire, 1833 | Factory returns after Boot 1995, my sum, [data](https://vincentarelbundock.github.io/Rdatasets/csv/DAAG/wages1833.csv) | Q | checked; beside a labourer see the new row |
| A girl's pay over a boy's: 14; 16; 18; 25; 30 | 1.04; 0.86; 0.64; 0.47; 0.43 | as given | share | the same | the same | Q | checked |
| Food, better-paid workers' families | 47; 50 | the top twentieth above 67 | % of income; of spending | about 1890, Britain, chosen trades, small families | US Commissioner of Labor, in Gazeley and Newell 2007, table 5, and [Gazeley, Newell and Bezabih, IZA 7275](https://repec.iza.org/dp7275.pdf), p. 16 | Q | added |
| How food answers spending, poor labourers | 1.07 | 193 budgets | % for 1% | 1787-96, England, Eden's and Davies's families | Shammas 1983, note 12, [Cambridge](https://www.cambridge.org/core/journals/journal-of-economic-history/article/food-expenditures-and-economic-wellbeing-in-early-modern-england/AB3209893D6AC0CA2D97A319AFF26B8A) | S, a note only | added |
| Food in the same budgets | 72.2; 74.3 | | % of spending | 1787-93; 1794-96 | Shammas 1983, reprinted in Petersen 1995, ch. 18 | a search result only | added, not checked |
| Food at home; rent, the five Lambeth families | 37; 31 | food 24 to 45 | % of the man's wage | about 1910-12; his dinners at work stand apart | Pember Reeves 1913, ch. 6, my sum | S | added |
| Rent and rates by income | 33; 17; 12.5 | the author's examples | % of income | London, 1913, at 24s a week; £500; £2,000 a year | Pember Reeves 1913, ch. 3 | S | added |
| Working year, full-time | 3,185; 2,744; 2,753 | | hours | Britain, 1856; 1873; 1913 | Matthews, Feinstein and Odling-Smee; the first in Voth 2001, p. 1080, the others in a search result | Q, A | added |
| Days with work, London builders | 180, or 200 to 220 | 5.2 days in a week on site | days a year | 1700-10, masons at St Paul's | Stephenson, [working paper of 2018](https://mpra.ub.uni-muenchen.de/84828/1/MPRA_paper_84828.pdf) and [her summary](https://ehs.org.uk/how-many-days-a-year-did-people-work-in-england-before-the-industrial-revolution/) | S | added |
| Days with work, labourers on the same site | 145; 200 | over 300 for the few kept after 1711 | days a year at this one place | 1672-1748, all; those there over two years | [Paker, Stephenson and Wallis 2023](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/E7593739FE3F57B9900E813D7D160175/S0022050723000347a.pdf) | S | added |
| A mill boy's pay over a common labourer's: 14; 16; 18; 20 | 0.31 to 0.41; 0.46 to 0.60; 0.78 to 1.02; 0.89 to 1.16 | town labourer 181d, farm labourer 139d a week | share | Lancashire 1833 over England 1835 | the wages of 1833 above, over Williamson's of 1835 in Munro's table 3, my sum | Q | added |
| Age until which a farm boy had half a man's pay or less; age of the best pay | about 16; 30 to 35 | two farms | years | England, 1830s and 1840s | Burnette 2006, [abstract](https://ehs.org.uk/article/how-skilled-were-english-agricultural-labourers-in-the-early-nineteenth-century1), and [her paper on children](https://econpapers.repec.org/RePEc:ehs:wpaper:6011) | A | added |
| Bed and board for a journeyman | 5 | of 15 on the mean of 178 trades; 9 in clothing, 21 for goldsmiths | shillings a week | London 1747 | Campbell, *The London Tradesman*, in K. van der Beek and M. Justman 2013, table 1 and pages 12 and 13 of the file, [chicago](https://humcap.uchicago.edu/RePEc/hka/wpaper/vanderBeek_Justman_2013_market-forces-18th.pdf) | itself (their paper, 25 December 2026) | added |
| To set up as a master: shoemaker, baker, smith; tailor; carpenter; cooper; butcher; clock maker | 100 to 500; 0 to 500; 50 to 500; 200 to 500; 20 to 100; 50 to 100 | insured in 1775-87, middle one: shoemaker 200, baker, tailor, smith, carpenter, butcher 300, cooper 400 | £ | London 1747 | the same, table 3; insured values from L. Schwarz 1992 through them. "Usually implied dependence on credit" | itself | added. London is dear, and stock is in it |
| Years an apprentice was bound for | 7 in Bristol; 7 or 8 in London | in London under 40 in 100 lived with their master in year four | years | London and Bristol, late 17th century | [Minns and Wallis 2009](https://www.lse.ac.uk/asset-library/information/wp118.pdf), pp. 12-13 | S | added |

**The base of the American figures.** Gifts, insurance and pensions are left out of all spending in 1950, 1960 and 1972, and counted in 1996 and 2002, when they were 12 and 13 in a hundred. Without them the late shares are higher, as given under Range.

## Shapes and causes

- **Food falls late, and first in its cheap part.** Among Belgian workmen of 1853, of each franc more that a family spent, 53 in a hundred went to food, 17 to clothes, 9 to rent, 5 to fuel, 7 to health (my sum). Among England's poorest in the 1790s food kept its whole share of each further coin (1.07), so it begins to fall only above bare need. Across countries meat answers at 1.6 in the poorest and 0.6 in the richest, and grain is strongest in the middle.
- **The others change rank.** From workmen on relief to comfortable ones, clothes answered at 1.3, rent at 1.1, fuel at 0.9, health at 2.5 and schooling at 2.9 (my sum). In rich countries clothes have come down to 0.8, and care and pleasure stay above 1.
- **Heat, light and journeys climb and then flatten.** They answered income most strongly while networks spread, one after the other. By 2000 light hardly answered at all.
- **Cheaper is not always less spent.** Where a price fell and use rose more than it fell (light and trains before 1900), the share went up. The three together took most, about a tenth of income, around 1910.
- **A town makes rent, and the purse eases it.** In villages 5 to 10 in a hundred, in London 21 to 35 for a labourer about 1910. There a man with £500 a year gave a sixth and one with £2,000 an eighth. Among German townsfolk unskilled men and lower officials gave the same 18. In Britain today the poorest tenth gives half as much again as the richest.
- **Hours rose, Voth finds, when Monday and the old holy days became working days,** not because days grew longer. Clark accepts the holy days and doubts the Mondays. They fell by the shorter day (from the 1850s to 1919), the half Saturday, then holidays.
- **The skill gap closed in wars,** when whole trades got the same shillings more.
- **Girls earned what boys did until about 16.** The gap opened when boys rose to men's work and girls did not. That looks more like a closed trade than weakness, though how much was strength is disputed.

## Where the game asks the wrong question

1. **"What does the least cost, in its cheapest form?"** I worked the formula out with its own prices of 1750. A labourer then buys exactly the least of food, warmth and clothes, and of a further shilling none goes to them: it goes to room, travel and pleasure, which answer at 2.5 to 4. The second reader worked it again and found the same. The records say the reverse. Poor families put half of it into better food. *Mend:* let the least keep people alive, but let the wish for better food, clothes and fire begin below it. A higher weight on food does it: at 80 it answers at 0.7 in 1750 and takes 57 in a hundred. That is a trial of mine, not a sourced number. It holds on a second working, and it does not mend 1900, where food then takes 31 at the prices in the file. Those prices have to be put right first (point 1). Warmth and clothes still do not answer at all in 1750.
2. **"How many hours does a machine give back?"** Few, for a long time. Homes used pipes, soap and stoves to be cleaner and to eat hot dinners. Hours should fall only slowly, and what is saved should raise the standard, with health as its fruit (cleaner homes, fewer dead children).
3. **"How long is a day?"** The year changed by days as much as by hours. Three things are needed: days worked by custom, hours by law or agreement, and days off for rest.
4. **"How strong is a woman?"** `WEAKER` explains part of the gap in carrying. In the mills a girl of 14 earned what a boy did and a woman of 30 got 0.43 of a man. `KEPT_OUT` should carry more of it.
5. **Beer is a food in 1750.** It is seventh in the order, after things for the house, and yet took a ninth of the purse.

## What could not be found

- A budget of a landowner about 1750. The nearest are the £1,000 houses of the 1820s and 1901's £10,000.
- News and pleasure of the poor before 1900. Budgets leave them out, and beer halls stand under beer.
- British workers' budgets of 1937-38 and 1953-54 by want: only their existence. The British table by class of 1904 beyond food.
- How single wants answer their own price before 1900, apart from heat, light and journeys.
- China and Japan. Buck's and the Japanese surveys were named in searches and not reached. Africa: nothing.
- Pay by age for women past 45 and for clerks and doctors at any age.
- Davies's book of 1795, and Eden's appendix with the Bedfordshire families: the open text stops before it.
- The food shares of 1904 by income: still from memory. The report itself (Cd. 2337) was not found open.
- The food shares in Shammas and the reply by Komlos: only a search result and a note.
- Burnette's table of farm pay by age: closed.
- Four sources refused a reader: the USDA tables by country, Costa on American recreation, the OECD chapter on hours since 1820, the Glasgow study of cotton wages.

The papers were opened with the web reader, which keeps its own copies of PDFs in the session's folder outside the project. Nothing else was saved.

## Who disagrees about what

- **Food's share before 1800.** Shammas thought 50 to 60 in a hundred for labouring people in general. Komlos answered that it was about 75. (Both as another work reports them.) Horrell gets 55 to 62, by adding beer, clothes and furniture that the budgets pass over. Eden's families, added up again, spent 66 to 78 in a dear year. I would take 58 to 60 for food in an ordinary year, and beer on top.
- **Food about 1900.** The American survey of better-paid British workers has 47 to 50, the Board of Trade 63 of income, with more large families. All consumers together: 33. All three can be true. For the game's labourer take 60.
- **Did the working year rise after 1750?** Voth says by 23 to 30 in a hundred. Clark calls one of his two methods invalid, finds the farm sample too small, and says 8 is possible. He and van der Werf find some 280 days already before 1750. Humphries and Weisdorf find a rise from yearly and daily pay. Stephenson finds far fewer days for London builders than any of them. I would keep a rise, of about a fifth.
- **When Saint Monday ended.** Voth says by 1800. Others he cites say it lived on in Birmingham past 1850, and Sheng finds that London's women never kept it.
- **Housework.** Horrell and Humphries have 12 to 14 hours a day for British mothers after 1850, Ramey and Francis 50 a week for American women of 25 to 54, servants' work apart. The first is a mother of several in a poor town home, the second a mean over all women. Before 1850 the first pair has 6 hours a day and Sheng 3, who trusts the changes and not the levels.
- **Why women were paid less.** The mills show equal pay until about 16. Whether strength, skill or closed trades opened the gap is not settled, and spinning on the mule is said to have asked for strength.
- **Clerks, doctors and teachers in 1755.** Williamson's figures are mostly for public posts. That others dispute them is from memory. Do not set a wage by them.
