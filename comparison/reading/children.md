# Births: what moved them, and what a child cost

Read on 23 December 2026, and checked the same day by a second reader, who opened the sources again. "Born" is children to a woman who lives through her bearing years. "My sum" marks what was worked out here. Papers marked PubMed were reached through PubMed, with their DOI.

The game's own rule was also worked through by hand for five moments, with guessed purses. The program was not run, so take those results to a quarter of a child.

## What the game should take from it

**1. Children are too cheap, so births never fall far enough.** Now, and with the changes of point 2:

| By hand | now | point 2 | and points 3 and 4 | real |
|---|---|---|---|---|
| Labourer 1750 | 5.2 | 5.1 | 5.1 | 4.7 |
| Worker 1880 | 5.1 | 4.5 | 4.4 | 4.5 to 4.75 |
| 1900 | 4.6 | 4.0 | 3.6 | 3.6, on a line between 4.1 in 1890 and 3.0 in 1911 |
| 1930 | 3.6 | 3.1 | 2.5 | about 2 (not checked) |
| Couple 2000 | 2.8 | 2.6 | 2.0 | 1.9 over a life |

In the fourth column a seventh, two fifths and then all of the people hold the idea of point 4, still at 0.8 and with an eighth of her pay in point 3. With 0.75 and a tenth, 2000 comes to about 1.9. The check changed the third and fourth columns: the first reading had `CHILD_LIVES` at 1.0, and 4.8, 4.2, 3.7, 2.9 and 2.4.

**2. Two numbers, of which the first went too far.**

- `CHILD_LIVES` from 0.6 to **0.8**, not 1.0. The rule does count a child down twice, as 0.6 of a mouth and by this 0.6, so it gets 0.36 of a grown share. But the American 0.64 to 0.70 has the child's part of the home, its school and its care in it, and the game adds `bed`, `fees` and `hours` on their own. Without school and care, 0.16 of what a child costs, and without the game's small `bed`, I get 0.8 to 0.9. The half basket that historians give a child of 1750 has its roof in it too and leads to 0.77. The rule takes the part from income before tax: against that, 2015 would give 0.65. So reckon from `net()`.
- `CHILD_EARNS` from 0.45 to **0.3**, for another reason than first given. The number is a share of a *labourer's* pay. The 0.29 and 0.25 of the mills are shares of a mill man's, who had about twice as much. Beside a farm labourer, English children at work had **0.42** on the mean from 1750 to 1840. But the rule gives the earnings to every child, and in 1851 only about 55 in 100 of those from 10 to 19 had an occupation. 0.42 times 0.55 is 0.23, and mill pay by age times those at work gives 0.29 to 0.34. So 0.3 is right for all children together. Better: 0.42, times the share of children who find work in the town.

Two things hang on it. `learning.rs` multiplies `CHILD_EARNS` by the curve of ages once more, so with 0.3 a school year at 14 costs 0.21 of a man's pay, where a mill boy had 0.37 to 0.45. And the children who really work in the game follow `works`, which gives 0.72 of a man at 14. A curve from **8 to 22** instead of 8 to 18 gives 0.24, 0.45, 0.66 and 0.84 at 12, 14, 16 and 18, close to the mills.

`CHILD_WEIGHS` of 0.42 has **no** check after all. The American laws lowered births by 9 to 12 in 100, but they took only 5 more of every hundred children from work, while the game takes away all earnings from 10 to 14 to get the same 12. The Prussian schools say the same: 8 fewer births where the game, by the first reader's hand, gives 3. The game answers too weakly, so if births stay too high, lower this number first.

**3. A mother's loss grows with the kind of work.** The game charges about a twenty-fifth of her pay for a child, in every century. On farms children cost her almost no work. In mills and offices they cost her much. Charge nothing where she works at home or on the land, and about a tenth of her pay for each child where she works for hire. The first reading said an eighth and gave no sum. Mine: a third of her work lost in Britain today, for two children, through half of a working life, is a twelfth each. About 1960 it was more.

**4. Add an idea: planned families.** The pill comes too late and does too much. American women born in 1910 had 2.3 children without it. Give the pill 0.95 and add an idea first seen in France about 1760, taken up elsewhere from 1877, times **0.75** once everybody has it (0.8 before the check, but costs now do less). It is what a hand sum leaves over. Nobody measured it. By 1930 more than two fifths must hold it.

**5. Aim for no difference between rich and poor about 1750.** A third source, missed at first, makes this firm: with the single and the childless counted, an English labourer's daughter had 2.14 children who lived to 15 and an upper-class one 2.01, with traders and farmers at 2.2. The rich had more in each marriage, but a third of their daughters never married. By wills the rich had the lead until 1780. By parish registers it was gone by 1700. What a child costs grows in step with income in the game, and in fact with about the root of it. Take `CHILD_LIVES` times the root of (the town's mean living / the family's own). After 1880 the rich did have fewer, through school and the mother's pay.

**6. Hunger is too sharp, and the births come back.** Below 0.55 of the least the game has no births. In the Dutch cities official rations stood under 0.37 of it for half a year, with perhaps a fifth more from elsewhere, and births conceived then were 56 in 100 of before. Set `BARREN` to **0** and `FERTILE` to **0.9**. Before the famine rations of about 1,800 kilocalories, 0.88 of the game's least, did not hold births down. With a fifth from elsewhere that is 1.05, so 0.9 to 1.05 would all fit. In Leningrad in 1942, where hunger was worse, births a month fell to a fortieth, though many people had died or left.

The next year brought 162 in 100 in the starved cities and 121 where nobody had starved, so a third more came from the hunger itself. That is more births than were lost. China had the same after 1961. Ireland had not. Let every lost birth come back within two years, unless people leave.

**7. Free land calls more.** `LAND_CALLS` from 0.25 to **0.35**. Before the decline about four children lived to grow up in the settler countries, against three in Europe.

**8. No work weighs more.** `IDLE_WEIGHS` from 0.5 to **0.8**. Each point of unemployment takes 0.8 in 100 off births in that year. For women in their early twenties it is never made up.

**9. Living better than as children is a sound question.** Of 44 American studies that tested it, 30 found it at work. `HOPE_BENDS` of 0.5 can stay, but rests on less than the page said. The American coal towns of the 1970s give 0.5. The English 0.6 was the chance of conceiving in a year. Births inside marriage follow it with about 0.4 (my sum), as an answer to that year's pay and not to a lasting change, and two groups of scholars dispute the method. Marriages answered with 1.4, though one study finds nothing for 1701 to 1800.

**10. Smaller things.** Leave `CHILDREN_AT_MOST` at 9 and `LIVED_BEFORE` at 0.62. `CHILD_HOURS` of 1.0 fits 1965 and should double by 2012. `GENERATION` could be **18** years instead of 25. The curve of ages in `town.rs` has its mean at 30.2: right for England before 1850 (29.8) and for 2020, four years late for 1975.

## Figures

Opened: S the source itself, A its abstract or summary, Q a work that quotes it, N not opened. Checked: a second reader opened it again on the same day.

| What | Value | Range | Unit | When and where | Source | Opened | Checked |
|---|---|---|---|---|---|---|---|
| **How many** | | | | | | | |
| Girls born to a woman | 2.0, then almost 3.0 | | girls; times 2.05 for all children | England, about 1680 and about 1820 | Wrigley 1985, ReFRESH 1, p. 3, [text](https://files.ehs.org.uk/wp-content/uploads/2020/07/29061004/Wrigley1a.pdf) | S | checked |
| Born | 4.5, 3.0, 1.7, 1.8 | | children | England and Wales 1881, 1911, 1941, 1980s | Reid 2024, Campop, [text](https://www.campop.geog.cam.ac.uk/blog/2024/11/28/timing-of-motherhood/) | S | checked |
| Born | 4.73, 4.97, 5.40, 4.85, 4.88, 4.75, 4.06 |  | children | United Kingdom 1750, 1800, 1820, 1850, 1870, 1880, 1890 | Our World in Data, in [Wikipedia](https://en.wikipedia.org/wiki/Demographics_of_the_United_Kingdom) | Q | corrected: 1750 added |
| Born, whites | 7.04, 5.42, 3.56, 2.22, 3.53, 2.05 | Hacker has 6.1 for 1850 and 4.5 for 1880, Haines 4.24 | children | United States 1800, 1850, 1900, 1940, 1960, 2000 | Haines, table 1, [EH.net](https://eh.net/encyclopedia/fertility-and-mortality-in-the-united-states/); Hacker 2016, [DOI](https://doi.org/10.1007/s13524-016-0513-7), PubMed | S | checked |
| Born | 4.5, then 3.5 | | children | France, about 1760 and about 1800 | Blanc 2023, p. 14 and 24, [text](https://hummedia.manchester.ac.uk/schools/soss/economics/discussionpapers/EDP-2309.pdf) | S | checked |
| Born | 4.07, 4.45, 4.02, 1.96 |  | children | Sweden 1800, 1850, 1900, 1930 | Our World in Data and Gapminder to 1850, then Statistics Sweden, in [Wikipedia](https://en.wikipedia.org/wiki/Demographics_of_Sweden) | Q | corrected: only 1900 and 1930 are from Statistics Sweden |
| Born, 1950 and 2020 | Korea 6.1, 0.8; China 5.8, 1.2; India 5.7, 2.0; Nigeria 6.4, 4.7; Iran 7.0, 1.7; world 4.9, 2.3 | | children | | [Our World in Data](https://ourworldindata.org/grapher/children-born-per-woman) | S | checked, but the world not |
| Living to grow up, before the decline | 3 | 2 France and Ireland, 4 settler countries | children to a woman | 25 countries | Sánchez-Barricarte 2018, p. 56, [text](https://www.demographic-research.org/volumes/vol38/2/38-2.pdf) | S | checked |
| Most a people ever had | 8.9 | 10.6 for those married from 20 to 44 | children | Hutterites, 20th century | Reid 2024, [Campop](https://www.campop.geog.cam.ac.uk/blog/2024/07/18/high-family-size/); Clark, ch. 4 draft, [text](https://faculty.econ.ucdavis.edu/faculty/gclark/papers/book2003-4.doc) | S | checked |
| Childless | 23, 17, 18 | | in 100 women | United States, born 1910, 1950, 1969 | Bailey, Guldi, Hershbein 2014, p. 16 and 17, [text](https://www.irp.wisc.edu/newsevents/workshops/2014/participants/papers/18-Bailey_Guldi_Hershbein_IRP.pdf) | S | checked |
| Wives who never had a child | labourers 8, husbandmen and craftsmen 9, farmers and upper class 13 | 15 of the whole sample | in 100 wives | England, 26 parishes, 1541-1851 | de la Croix, Schneider, Weisdorf 2018, table D.1, [text](https://www.lse.ac.uk/asset-library/information/wp276.pdf) | S | added |
| **Marriage** | | | | | | | |
| Women's first marriage | 26.5, then 23.5 | | years | England, late 17th and early 19th century | Wrigley 1985, p. 3 | S | checked |
| The same, 13 parishes | 25.4, then 24.0; men 27.2, 25.7 | | years | England 1700-49, 1750-99 | Wrigley and Schofield 1983, p. 162, in Clark, table 6 | Q | checked in Clark |
| Elsewhere | France 24.6, Germany 26.4, Scandinavia 26.7; Liaoning, China 19.4 | | years | before 1750; China 1774-98 | Flinn 1981; Lee and Campbell 1996, in Clark, table 3 and text | Q | checked in Clark |
| Never married | 15, then 7 | up to 27; mean of all generations 13.5 | in 100 women | England, born late 17th, later 18th century | Wrigley 1985, p. 3; Reid 2024 | S | corrected: the mean added |
| Born to a woman married from 20 to 44 | England 7.6, France 9.0, Germany 8.1, Scandinavia 8.3 | | children | 17th century | Flinn 1981, p. 28 and 31, in Clark, table 3 | Q | checked in Clark; his text has 6.8 for England |
| Births a year to a wife of 20 to 24, and of 35 to 39 | western Europe 0.45, 0.30; Liaoning 0.27, 0.18; Hutterites 0.55, 0.41 | | children | before 1800; China 1774-1873 | Lee and Campbell 1996, p. 89, in Clark, table 7 | Q | checked in Clark |
| Mother's mean age at a birth | 28.3, 26.4, 30.7 | | years | England and Wales 1949, 1975, 2020 | [ONS](https://www.ons.gov.uk/peoplepopulationandcommunity/birthsdeathsandmarriages/conceptionandfertilityrates/bulletins/childbearingforwomenbornindifferentyearsenglandandwales/2020) | S | checked |
| The same | 29.8 |  | years | England 1540-1850, wives at the birth before the next one | Cinnirella and others 2017, table 1 | S | added |
| **Food and pay** | | | | | | | |
| Real wage up by 17 in 100, that year | chance of the next child up 10, of marriage up 23 | births in marriage up about 7 (my sum) | in 100 | England 1540-1850, 15,845 families | Cinnirella, Klemp, Weisdorf 2017, tables 2 and 3, [DOI](https://doi.org/10.1007/s13524-017-0556-4), PubMed | S | corrected: it is the chance in a year, and disputed |
| Lasting income up by 6 in 100 | 3 | | in 100 more children in a life | coal districts, United States, 1970s | Black and others, in Currie and Schwandt 2015, p. 17, [text](https://docs.iza.org/dp9299.pdf) | Q | checked in Currie and Schwandt |
| Rye half as dear again (my sum, if the price is a logarithm, which the paper does not say) | landless -23, half-landless -23, freeholders -6 (not certain) | all -17 | in 100 births, same year; wives with one child or more | Scania 1766-1865 | Bengtsson and Dribe 2002, tables 14 and 15, [text](https://lup.lub.lu.se/search/files/4506806/4407081.pdf) | S | corrected: half-landless and all added |
| Births conceived in famine (my sum) | cities 56, small towns and country 69, rest of the land 98 | | in 100 of before, boys | western Netherlands, born Aug 1945 to Jan 1946 | Overweight and obesity at age 19 after pre-natal famine exposure, 2021, table 2, [DOI](https://doi.org/10.1038/s41366-021-00824-3), PubMed | S | checked, sum done again |
| Official rations then | under 750, lowest about 500 | mothers got 731 in February | kcal a day | the same, from late Nov 1944 | Infant and child mortality in the Netherlands 1935-47, 2023, [DOI](https://doi.org/10.1080/00324728.2023.2243913), PubMed | S | checked |
| Rations before the famine | about 1,800 |  | kcal a day | Netherlands, most of the occupation | Conti and others 2018, p. 4, [text](https://conference.nber.org/conf_papers/f117638.pdf) | S | added |
| Births in Feb to Dec 1946 | cities 162, small towns 128, rest of the land 121 | in 1947: 116, 93, 96 | in 100 of Jan to Oct 1944, by month, boys (my sum) | Netherlands | as for the births conceived in famine | S | added |
| Food and conceptions in the famine | below a certain ration they fall with it (r 0.92), above it not at all; two months late; back at once after |  |  | Netherlands 1944-45 | Stein and Susser 1975, [abstract](https://digitalcommons.wayne.edu/humbiol/vol47/iss1/11) | A | added |
| Births in a siege | about 4,200 in January, about 100 a month from September |  | a month, read off a chart; many had died or left | Leningrad 1942 | Ó Gráda 2011, WP11/28, figure 4, [record](http://hdl.handle.net/10197/3682) | Q | added |
| A point more unemployment | 0.48 of 62.2; over a life 0.7 in 100 for those then 20 to 24 | | conceptions to 1,000 women a year | United States 1975-2010 | Currie and Schwandt 2015, p. 9 and 10 | S | checked |
| Homes dearer by 10,000 dollars | owners +5, others -2.4, all +0.8 | | in 100 births | United States, metropolitan areas | Dettling and Kearney 2011, [abstract](https://econpapers.repec.org/RePEc:nbr:nberwo:17485) | A | checked |
| Studies in which living relative to one's youth moved births | 30 of 44 | | studies | North America, to 1998 | Macunovich 1998, [abstract](https://econpapers.repec.org/RePEc:spr:jopoec:v:11:y:1998:i:1:p:53-111) | A | checked |
| Marriages, real wage up by 1 in 100 | 1.4 | nothing sure for 1701-1800 | in 100 | England 1541-1700 | Kelly 2007, in Sharp and Weisdorf 2007, p. 14, [text](https://www.nuff.ox.ac.uk/Economics/History/Paper67/67sharp.pdf) | Q | checked in Sharp and Weisdorf |
| **Death of children** | | | | | | | |
| Births made up for a child's death | 60 to 80 | | in 100 | United States 1900 and 1910 | Haines 1988, in Doepke 2005, p. 354, [text](https://faculty.wcas.northwestern.edu/~mdo738/research/Doepke_JPopEc_05.pdf) | Q | checked in Doepke |
| From fewer children dying alone | born 5.0 to 4.2, living 3.7 to 4.0 | born to 4.0, living to 3.9; where parents wait and see, born 5.2 to 5.0, living 3.8 to 4.8 | children | a model of England, deaths of 1861 and 1951 | Doepke 2005, p. 345 | S | corrected: a third version added |
| Years between the date at which deaths under 25 had fallen by a tenth and that for births in marriage | 18.5 | 0 to 37, median 18 | years | mean of the countries with both dates | Sánchez-Barricarte 2018, table 2 | S | corrected: what is dated |
| **Cost and gain** | | | | | | | |
| Spending on children, their part of the home, school and child care counted | one 26, two 39, three 49 | 21 to 57 | in 100 of family spending | United States, married couples | USDA 2017, table 9, [text](https://fns-prod.azureedge.us/sites/default/files/crc2015_March2017.pdf) | S | corrected: roof and school are in it |
| Spending on one of two children, by income | poor 27, middle 16, rich 11 | of it the home 33, 29, 26 in 100 and child care and school 12, 16, 23 | in 100 of income before tax | United States 2015 | the same, p. 10 and 11 | S | corrected: parts added |
| A child beside a man, food and goods | 0-3: 0.15; 4-6: 0.4; 7-10: 0.75; 11-14: 0.9 | | man = 1 | United States, late 19th century | Higgs 1893, in Horrell and Humphries 1997, p. 38, [text](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/C5D42E9BA2C056B5BF2CD074A26A2D8A/S0020859000114786a.pdf/origins_and_expansion_of_the_male_breadwinner_family_the_case_of_nineteenthcentury_britain.pdf) | Q | checked in Horrell and Humphries |
| Boys' pay (my sum) | at 10: 0.12; 12: 0.17; 14: 0.22; 16: 0.33; 18: 0.56 | girls 0.14, 0.17, 0.23, 0.28, 0.35 | of a **mill man** of 25 to 39, who had about twice a farm labourer's pay if the data are pence a week, which they do not say | Lancashire cotton mills 1833 | Boot 1995, as [data](https://vincentarelbundock.github.io/Rdatasets/csv/DAAG/wages1833.csv) | Q | corrected: beside whom |
| A child's pay for a day, board counted | 5.2, 5.2, 5.0, 7.3, 8.6, 7.9 | 0.48, 0.42, 0.37, 0.38, 0.43, 0.39 of a farm labourer's day, read off a chart; mean 0.42 | pence | England 1750s, 1770s, 1780s, 1800s, 1820s, 1830s; all ages of children together | Horrell and Humphries 2018, table A.3 and figure 4, [text](https://ora.ox.ac.uk/objects/uuid:4aa7d166-457d-4502-8ede-384bef253a9e/files/s736665072) | S | added |
| Children with an occupation | boys of 10 to 14: 42, of 15 to 19: 91; girls 24 and 65 | of 5 to 9: 3 and 2 | in 100 | England and Wales outside London, census of 1851 | [Revue française de civilisation britannique](https://journals.openedition.org/rfcb/1606), table 1 | Q | added |
| The same | boys of 10 to 15: 32.5, girls 12.2 | 1900: 26.1 and 6.4 | in 100 | United States 1880 | Whaples, [EH.net](https://eh.net/encyclopedia/child-labor-in-the-united-states/) | S | added |
| What a child added on a farm | under 7: less than nothing; 7-12: 16; girls 22; boys 58 | 16 is 7 in 100 of a man's | dollars a year | northern United States, about 1860 | Craig 1993, in [EH.net](https://eh.net/encyclopedia/child-labor-in-the-united-states/) | Q | checked in EH.net |
| Children's part of family income | about a third while the father is in middle life | more in mills, mines and outwork; a father's part 55 to 83 on the mean, and 39 to 66 in factory families | in 100 | Lancashire and Cheshire 1816-17; fathers Britain 1787-1865 | Horrell and Humphries 1997, table 1, p. 31 and 33 | S | corrected: whose third |
| The same | 23 | | in 100, homes with a working child | United States 1917-19 | EH.net, as above | Q | checked |
| Upkeep earned before leaving home | girls 76, boys 82 | | in 100 | Maya farmers, Mexico; they left at 19 and 22 | Lee and Kramer 2002, [abstract](https://econpapers.repec.org/RePEc:bla:popdev:v:28:y:2002:i:3:p:475-499) | A | checked |
| Age at which it makes what it eats | girls 10, boys 11 | | years | Bangladesh, 1970s | Counting Women's Labour 2008, [DOI](https://doi.org/10.1080/00324720701788590), PubMed | A | checked; it is Robinson, Lee and Kramer |
| Women's work lost to a first child | 0 to 7; 47; now Denmark 14, UK 34, China 4, Latin America 38 | | points of employment; now in 100 of it | six countries before 1911; United States 1960; now | Kleven, Landais, Leite-Mariante 2024, p. 2 to 25, [text](https://restud.com/wp-content/uploads/2024/10/CPA-Manuscript.pdf) | S | checked |
| Care of children | mothers 54, then 104; fathers 16, then 59 | | minutes a day | 11 western countries 1965, 2012 | Dotti Sani and Treas 2016, [UCI](https://news.uci.edu/?p=26161) | A | checked |
| **School, laws, ideas** | | | | | | | |
| Ten more of every hundred children at school | -8 (5 on 64) | -3 without the causal method | in 100 small children to a woman | Prussia 1849, 334 counties | Becker, Cinnirella, Woessmann 2009, p. 12, [text](https://storre.stir.ac.uk/bitstream/1893/1598/1/SEDP-2009-17-Becker-Cinnirella-Woessmann.pdf) | S | corrected: points, not parts |
| Laws against children's work | -12; leaving school at 14 against none, -9 | the laws took only 5 more of every hundred children from work | in 100 births of ten years | United States, early 20th century | Shanan 2018, p. 11 and 12, [draft](https://econ.tau.ac.il/sites/economy.tau.ac.il/files/media_server/Economics/PDF/seminars%202017-18/Shanan_01042018%20optm1.pdf) | S | corrected: how much the laws did |
| A mother's extra year at school | -0.6; -0.26 by age 25; none | Norway's reform added only 0.1 of a year | children | Israel's Arabs 1963; Nigeria 1976; Norway 1960s | Kim 2016, p. 3, [text](https://wol.iza.org/uploads/articles/228/pdfs/female-education-and-its-impact-on-fertility.pdf?v=1) | Q | corrected: the reform gave a tenth of a year |
| Spending on school and health for a child | falls by 1.05 in 100 for each 1 in 100 more births | 3.7 years of a grown wage on the mean | | 19 countries, rich and poor, about 2000 | Lee and Mason 2010, figure 1, [DOI](https://doi.org/10.1007/s10680-009-9186-x), PubMed | S | checked |
| Districts with more than the middle number of articles on the 1877 trial over birth control | -4.5 | -2.4 with regions allowed for, -1.5 with marriage too (my sums) | in 100 births within five years | England and Wales | Beach and Hanlon 2019, p. 19, [text](https://conference.nber.org/conf_papers/f143530/f143530.pdf) | S | corrected: districts, and a third figure |
| Birth control allowed again | -30 | | in 100, within six months | Romania 1989 | Kim 2016, p. 8 | Q | checked in Kim |
| **Rich and poor** | | | | | | | |
| Living children, poorest and richest third | 2.54 and 3.86; after 1780, 2.99 and 3.10 | | children | England, men with wills, married 1500-1779 and 1780-1879 | Clark and Cummins 2013, table 7, [text](https://faculty.econ.ucdavis.edu/faculty/gclark/papers/Malthus%20to%20Modernity%202013%20NOV.pdf) | S | checked |
| The same, labourers and the well-to-do | 2.57 and 3.17 before 1750; no difference 1675-1774; well-to-do 0.6 fewer 1775-1824 | | children living to 15 | England, 26 parishes | Boberg-Fazlic, Sharp, Weisdorf 2011, tables 4 and 5, [text](https://www.economics.ku.dk/research/publications/wp/dp_2011/1102.pdf) | S | checked |
| Children living to 15 to a woman, the single and the childless counted | labourers 2.14, traders 2.24, farmers 2.21, upper class 2.01 | only middle and upper certainly differ; never married by 45: labourers 20, upper class 32 in 100 | children | England, 26 parishes, 1541-1851 | de la Croix, Schneider, Weisdorf 2018, table D.1, [text](https://www.lse.ac.uk/asset-library/information/wp276.pdf) | S | added |
| 10 in 100 more income | -3.8 | | in 100 children | United States, women born 1826-1960 | Jones and Tertilt 2006, [abstract](https://econpapers.repec.org/RePEc:nbr:nberwo:12796) | A | checked |

## Shapes and causes

- **Marriage first, then choice within marriage.** From 1680 to 1820 English births rose by nearly half, and most of that came from marriage: women married three years sooner and more of them married. Births within marriage rose a little too. Wrigley wrote in 1985 that they had not changed at all, and took it back in 1997 and 1998. Later it turned round: American women went from 3.4 children (born 1875) to 2.3 (born 1915) while they kept marrying at 22. Hacker sees the same order in America before 1860 and after.
- **Two roads to five children.** Europe married late and then had a child about every two and a half years. In Liaoning they married at 19, had far fewer within marriage, and came to 5.2. A game that starts elsewhere than in Europe needs the second road as well.
- **A death is not wholly made good.** When fewer children die, fewer are born, and still more grow up. The game does this: by hand, living children go from 3.0 to 3.2. Keep it. Doepke and Galor both conclude that fewer deaths alone cannot explain the fall in *living* children. Sánchez-Barricarte gives them more weight, because births followed deaths by some 18 years.
- **When a child pays for itself.** In a mill about 15 or 16 (my sum from the table), on a poor farm 10 or 11 by the day, over its whole childhood hardly ever. So their earnings made children cheap, and seldom a gain.
- **Riches did not set it off.** England had 3,190 dollars a head in 1870 and Germany 1,840, and Galor dates the fall in both to the same ten years (2012, [DOI](https://doi.org/10.1007/s11698-011-0062-7), PubMed; checked).
- **Women's wages.** Schultz finds that butter growing dearer than grain raised women's pay in Sweden after 1880 and lowered births ([abstract](https://econpapers.repec.org/RePEc:ucp:jpolec:v:93:y:1985:i:6:p:1126-54), seen in a search). ~~A quarter of Sweden's fall~~: struck, found in no source.
- **Dear years.** The landless put births off within months of a bad harvest, before anybody starved. Those with land hardly did.

## Where the game asks the wrong question

1. **There is no marriage.** Every woman bears by one curve of ages (mean 30.2), and the wish moves the whole curve at once. History moved who had a partner, and from when. Let a group carry the share of its women who live in a couple, made when they leave home, by pay, room and land. Couples then have as many as come, about seven, until the idea of planned families arrives. After it they have what they wish. Births then answer pay slowly before 1850, through who marries, and quickly after 1900. ~~Historians put the delay at 15 to 40 years~~: struck, seen only in search summaries. Let it come out of the rule.
2. **"How many children?" hides "how good a childhood?"** Spending on school and health times the number of children is nearly the same share of income everywhere. School and births should be one choice from one purse. Now school is planned first and births take its bill.
3. **Not every child finds work.** The game lets every child earn from ten. In 1851 two boys in five and a quarter of the girls from 10 to 14 had an occupation. Where a town has mills, children are cheap. Where it has none, they are not.
4. **Prices alone do not explain today.** A child of a fixed standard cost about as much beside grown people's goods in 2023 as in 1990 ([Patterson and Sarsons 2026](https://conference.nber.org/conf_papers/f245751.pdf)). The standard rose, and the parents' hours.
5. **Empty rooms are the wrong sign.** What counts is the rent for a tenant and the worth of the house for an owner, and they pull opposite ways.

## What could not be found

- Guinnane's survey, Schultz, and Kelly and Ó Gráda in full: closed or refused, twice. Haines on family budgets of 1890 and Galloway's price tables for nine countries: closed at the first reading, not tried again.
- By how much births within marriage rose in England before 1820. The book of 1997 should have it.
- The ration below which Dutch births began to fall. The paper has a threshold, but its summary leaves out the number.
- Any price of a child before 1890 that covers bed, clothes and care together.
- What the thought of planning a family did by itself, in children.
- The share of children at work before 1851. A search summary gives more than 75 in 100 of those from 10 to 14 in poor families about 1830, from Horrell and Humphries 1995. The paper could not be opened.
- Africa before 1950, and Japan and India before 1900, from a source we would trust.
- Whether rooms held back marriage in 1750. Everybody says so, and there is no measure.

## Who disagrees about what

- **Did English couples space their births before 1850?** Cinnirella, Klemp and Weisdorf (2017) say yes, and by pay. Clark and Cummins (2019, [DOI](https://doi.org/10.1007/s13524-019-00786-2), PubMed) call the control by number of children an artefact and the link with pay perhaps only thin food. The three answered in the same issue ([DOI](https://doi.org/10.1007/s13524-019-00787-1), PubMed). A paper on the same registers says they kept families that should be left out, which bends such results ([DOI](https://doi.org/10.51964/hlcs9311), PubMed). Take that births fell in bad years, and leave open why.
- **Was it planned?** In Scania Bengtsson and Dribe say yes: births fell within months of a dear harvest, too soon for hunger.
- **Did births within marriage rise in England?** Wrigley said no in 1985 and yes from 1997. Ruggles ([text](https://users.pop.umn.edu/~ruggl001/Articles/reconstitution.pdf)) finds the rise plausible and not proven, since those who moved away are missing. Take a small rise.
- **Who had more children, rich or poor?** Clark and Cummins (2013): the rich until 1780, by wills. Boberg-Fazlic, Sharp and Weisdorf: until 1700, by registers. De la Croix, Schneider and Weisdorf: neither, once the single are counted, and the middle had most. Take the last, since the game counts all women.
- **Did pay move marriages in the 18th century?** Kelly (2007) finds nothing in yearly totals for 1701-1800. Kelly and Ó Gráda (2012) find an answer in parish data, by their abstract. Take the parishes.
- **When did American births begin to fall?** Haines and older writers: about 1800. Hacker: until 1860 only fewer marriages and more deaths of children did it, and births in marriage fell from the Civil War on (the first reading had 1840, which is not there). Take Hacker from 1850 to 1880.
- **How much do children's deaths explain?** Doepke and Galor: births, not living children. Sánchez-Barricarte gives them a larger part, after a delay. The game stands between them.
- **What does a child cost?** Seven American estimates for two children run from 31 to 47 in 100 of spending, by method.
