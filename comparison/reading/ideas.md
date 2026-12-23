# Ideas: how a new way of making spreads

Read on 23 December 2026, and checked the same evening by a second reader, who opened the sources again. "Read" means we had the text of the source itself. "Digest" means an abstract, or a search tool's or page's summary. "Quoted" means another work gives the figure. "My sum" is a sum of one of ours. What is recommended here is judgement, not a reading.

One lucky fit: an English county is about as large as one town's country in the game (`TOY.md`: some 2,000 km²). So counts by county can be set beside the game's towns.

## What the game should take from it

There are two waits, and the game has only one of them. The first is until somebody in a place has the new thing. The second is until most of those who could use it do. The second is usually the longer. In the game it is nearly nothing: once the town knows the loom, every works for which it pays orders one at its next reckoning.

The plainest case is older than machines. By the 1710s over half of Norfolk's farmers grew turnips, so every town there knew them. They stood on 7 in 100 of the sown land. It took another century to bring them to 24.

1. **`PASSES`: keep 0.15, and give it a better reason.** I put the game's formula on a grid of 28 towns 45 km apart, with 40 in 100 of their trade among each other. Half of them know a thing 10 years after the first, nine in ten after 17 (my sum, done twice, not a run). Where no town masters a kindred craft it is 25 and 42. Watt's engine took 3 and 14 years over fourteen counties, Newcomen's 8 and 52 over thirty. But these are only the counties that came to four engines or more: the paper works with 84. In the other 54 fewer than four Newcomen engines ever stood, or none. Strike both reasons in the note. Inoculation came to England in the 1720s and stayed rare for forty years, until a simpler and cheaper way was found.

2. **Let the gain hurry it, and let nothing come where it would not pay.** Multiply what a town hears by what the thing would save there. A range of 0.3 to 3, as the first reading had it, is too narrow: spread over the towns it gives 10 and 19 years (my sum). With 3 for six towns in ten and 0.1 for the rest it gives 8 and 40, and the last after some 70. That is Newcomen's engine. So take 0.1 where it barely pays, 3 where it pays three times over, 0 where it does not pay. The town's cost sheet already holds the saving.

3. **Add the second wait: `TAKES_UP`, 0.2 a year, times `idea.spread`; 0.05 at the slow end, 1.1 at the quick end.** It is the *b* of the S-curve: from a tenth of the users to nine tenths takes 4.4 / *b* years. Before 1900 the middle of six cases is 0.19, after 1900 the middle of seven is 0.46 (my sums; the first reading had 0.3 for all times). The game's own `idea.spread` doubles by 1995 and does most of that. No new table is needed. When a works looks at itself, once a year, it gives the new way a thought with the chance *b* times the share of its trade in reach that has it already, plus a little. Farms need the same, by share of the work and not by whole towns.

4. **Size says when, more than how fast.** German farms took up the threshing machine at the same speed in every class of size, *b* about 0.1. But half of those with 20 to 100 ha used one by 1883, of those with 5 to 20 ha by 1898, and of those with 2 to 5 ha by about 1916 (my sums). So give *b* to users of a like size, and let the cost sheet say from which size on it pays. The slow S of a whole country then comes out by itself.

5. **Work *b* out from the gain, as Mansfield did:** *b* = 0.53 × (years in which a thing has to pay for itself / years in which this one does) − 0.027 × (its price in hundredths of what the buyer owns) − 0.5. It was fitted to twelve machines in large American firms, so it is far from 1750. Twelve points and six numbers fit too well to be proof of anything. A thing that just pays gets 0.03, a third better than needed 0.2, twice better 0.6, three times 1.1. Hold it between 0.05 and 1.1.

6. **Leave the `idea.spread` effects as they are.** Together they come to 1.96 by 1995. From 1820 to 2000 they come to 1.7, and schooling adds another 1.7 if 30 in 100 were schooled at the start: 2.9 in all. Over those years the delay before a rich country took up a new thing fell from 39 years to 12, which is 3.4 times. Without the telephone networks after 1990 it is 2.8.

7. **`COMES` 0.2 makes the region as quick as the quickest.** It waits five years on average. The tenth of countries that was quickest waited 12 in the usual technique, half of all cases 36. That is right for a region that stands for England. For another rich one `CALENDAR_LATE` would be about 40 in 1820 and 12 in 2000, for the usual country 77 and 11 (my sums), so one setting for all years does not fit. German works puddled iron steadily 40 years after Cort.

8. **Two years look wrong, one of them less than was said.** The combine is dated 1935, but American farms had 61,000 in 1930, nearly all in the dry west, and by a USDA summary combines cut 63 in 100 of the small grain by 1945. If that idea stands for all combines, it should be about 1917: the USDA has them come into use on the plains during the first war. The power loom is dated 1822 because Roberts's was "the first that paid". Allen gives that to Horrocks (1802, with the dressing machine of 1803), and by 1820 power looms wove a tenth of the cotton cloth. But he calls it only just worth having, and only at the high pay of 1800 to 1817. 1803 fits the game's own rule, if the loom begins poor: 35 picks a minute, against 65 by a good hand weaver.

9. **`TALK_TRADE`, `TALK_MOVERS`, `TALK_ROAD` weigh about right.** In a usual town, by the first reader's sum, trade carries six tenths of the talk, the road three and movers one. Keller found two thirds for trade in the rich countries of 1970 to 1995. For skilled trades before 1870 movers did more than that: British puddlers and Belgian smelters brought the new iron to Germany.

10. **`YOUNG_IN_1750` keeps its number and needs another reason.** Coke iron was not "made in a dozen places". King says a handful of furnaces made it until 1755, and names some eight places.

## Figures

"Tenth, half, nine tenths" are years after the first use, which stands under "Unit". Where a reading lies between two counts we drew a straight line (my sum). "Checked" means the second reader saw it in the source named, "corrected" that the row was changed.

| What | Value | Range or more | Unit | When and where | Source | Seen | Check |
|---|---|---|---|---|---|---|---|
| **From place to place** | | | | | | | |
| Newcomen engine: half and nine tenths of 30 counties have one | 8, 52 | last 75 | years from 1712 | Britain; only counties that came to 4 engines or more by 1800, out of 84; three had one before 1712 and count as nought | Nuvolari, Verspagen, von Tunzelmann 2003, table 2 (my sum), [Eindhoven](https://pure.tue.nl/ws/files/2315016/585749.pdf) | read | corrected (the 84) |
| Watt engine: a tenth, half, nine tenths of 14 counties | 1, 3, 14 | last 16 | years from 1775 | Britain; the same limit | same, table 3 (my sum) | read | checked |
| Hybrid corn: first to last districts to reach a tenth | 12 or more | Iowa and north Illinois 1936, parts of Alabama and Georgia after 1948 | years | United States | Griliches 1960, Science 132, figure 3, p. 277, [course copy](https://eclass-b.uoa.gr/modules/document/file.php/ECON284/9.%20Productivity%20and%20technological%20policy/hybrid%20corn%201960-science.pdf) | read | checked |
| Tractor: half of the farms, by region | 1942 and 1960 | tenth 1921 and 1946 | year | United States, Minnesota to Kansas and Kentucky to Mississippi | Olmstead and Rhode 2001, table 1 (my sum) | read | checked |
| Container port: a tenth, half, nine tenths of countries | 12, 21, 26 | from 1966, when ships first took them abroad: 2, 11, 16 | years from 1956 | world, though the sheet is filed under American homes | [Our World in Data](https://ourworldindata.org/grapher/technology-adoption-by-households-in-the-united-states.csv); Rua 2014 lists the countries, pp. 43-44, and has nearly 90% by 1983 | read | checked |
| Coke for iron, puddling: from Britain to Germany | about 140, 40 | a few coke furnaces in Upper Silesia before 1800 | years | coke 1709, in numbers on the Ruhr in the 1850s; puddling 1784, steadily 1824 | Fremdling 2017, pp. 12-13, [Groningen](https://www.rug.nl/ggdc/html_publications/memorandum/gd168.pdf) | read | checked |
| Delay from invention to use in a country | 41 | tenth of the cases 7, half 36, nine tenths 81; quickest tenth of countries 12 in the usual technique (my sum) | years | 31 techniques of 1779-2009, 139 countries | Fink and others, WIPO paper 91, p. 16, [WIPO](https://www.wipo.int/edocs/pubdocs/en/wipo-pub-econstat-wp-91-en-how-do-new-technologies-diffuse.pdf) | read | corrected |
| How that delay shrinks | -1.1 all, -0.7 rich | rich: 39 for 1820, 12 for 2000; without inventions after 1990: -0.6, from 37 to 14 in 1990 (my sums) | % for each later year of invention | same | same, tables 4 and 5, pp. 23-24 | read | corrected |
| Chance to meet a user, by distance | -73 | half every 530 km (my sum); the mean of the techniques is nearly twice as steep | % for 1,000 km | 20 techniques, 161 countries, 140 years; the middle technique | Comin, Dmitriev, Rossi-Hansberg 2012, p. 32, [Princeton](https://www.princeton.edu/~erossi/SDT.pdf) | read | checked |
| Half of the good of others' research is gone | 1,200 | 1,600 in one form | km | seven rich countries 1970-95 | Keller 2001, summary and p. 25, [EconStor](https://www.econstor.eu/bitstream/10419/19428/1/123.pdf) | read | checked |
| What carries it: trade, owners abroad, language | 69, 15, 16 | the summary says "circa 15%" for each of the last two | % | same | same, p. 35 | read | corrected (page) |
| Steam engines by travel from the first one | -2.9 | -2.7 to -3.8; a third left after 2.4 days (my sum). By km a third is left after 110 to 480, by what else is counted | log points a week of travel | France 1839-47, first engine 1732 | Franck and Galor 2015, tables 1 and 3, [Brown](https://economics.brown.edu/sites/default/files/papers/2015-3.pdf) | read | checked |
| Trade partners with containers when most countries followed | over 60 | | % | world, from 1966 | Rua 2014, note 20, p. 7, [Federal Reserve](https://www.federalreserve.gov/econresdata/feds/2014/files/201488pap.pdf) | read | checked |
| Skilled settlers, 1 in 100 more in 1700 | +1.5 | small beside other differences: 0.04 of the usual spread for a usual step in settlers | % output of cloth works for what goes in, 1802 | Prussia, Huguenots | Hornung 2014, [Cologne](https://wigesch.uni-koeln.de/sites/wigesch/files/Papers/Hornung-Huguenots-2014-AER.pdf) | read | checked |
| Inoculation against smallpox | rare for some 40 years | then common in villages and small towns, little in Manchester and London | | England, from the 1720s to the 1760s | Davenport, Boulton and Schwarz 2016, through PubMed, [DOI](https://doi.org/10.1111/ehr.12112) | read | checked |
| **Within a place or a trade** | | | | | | | |
| Turnips: farmers who grew them | over half by the 1710s | one or two farms in the 1630s; quick from the 1660s. With Suffolk: 1620s to 1720s (Overton 1985, two search extracts) | | Norfolk, wills' lists of goods | Campbell and Overton 1993, Past and Present 141, p. 60, [copy](http://www.brockwell-bake.org.uk/docs/A%20New%20Perspective%20on%20Medieval%20and%20Early%20Modern%20Agriculture_Six%20Centuries%20of%20Norfolk%20Farming%201250-1850.pdf) | read | corrected |
| Turnips; clover: part of the sown land | 0, 7, 24; 0, 2, 25 | clover on at most 15 in 100 of large farms in 1660-1739 | % | Norfolk, 1584-1640, 1660-1739, about 1836 | same, table 2 and p. 59 | read | checked |
| Fallow in the ploughland | 20, 12, 4 | | % | England, 1690s, 1830s, 1870s | Overton, p. 255, [text](https://www.iatp.org/sites/default/files/2021-03/agronomy-history-england.pdf) | read | checked |
| Newcomen engines in a county, a tenth to nine tenths | 80 | half of them 67-116; 78 without the 11 counties still early on the curve | years | Britain, 30 counties | Nuvolari and others, table 2 (middle: my sum) | read | checked |
| Watt engines, the same | 21 | half of them 15-24; 17 without 4 early ones | years | Britain, 14 counties | table 3 | read | checked |
| Coke's part of pig iron | 77 | 48,200 of 62,400 tons (my sum); 73 by King's other total of 66,000 | % | Great Britain 1788, 79 years after Darby | King 2004, ch. 6, pp. 211-13, [thesis](https://archaeologydataservice.ac.uk/catalogue/adsdata/arch-405-1/dissemination/pdf/thesis_text/6_Production_of_the_Iron_Industry.pdf) | read | checked |
| Coke furnaces | a handful, about 50, almost 90 of 104, all but some dozen | nine tenths about 90 years after 1709 (my sum) | furnaces | before 1755, 1788, 1796 (England and Wales), 1810 | King 2004, ch. 3, pp. 58-59, [thesis](https://archaeologydataservice.ac.uk/catalogue/adsdata/arch-405-1/dissemination/pdf/thesis_text/3_Technology.pdf) | read | checked |
| Pig iron still made with charcoal | 43, 30, 20, 13, 9 | the rest with hard coal or coke; so half within 16 years, nine tenths after about 45 | % | United States 1855, 60, 70, 80, 85; first hard-coal furnace 1839 | Taussig, table (my sum), [Econlib](https://www.econlib.org/library/Taussig/tsgSTQ9.html) | read | checked |
| The same | about a third | first coke iron at Le Creusot 1785 | | France 1860 | [Universalis](https://www.universalis.fr/encyclopedie/fer-fonte-et-acier-reperes-chronologiques/) | digest | checked |
| Spinning jennies at work | 20,070 and 900 | both "reportedly" | machines | Britain 1788, France 1790 | Allen 2007, p. 7, [Oxford](https://ora.ox.ac.uk/objects/uuid:d72e2251-6011-4c06-bf13-e746b3b4b5dc/files/m1096d8598ae96f4375ef7aa8bb8b9f8a) | read | checked |
| Mule: tenth, half, nine tenths of machine spindles | 9, 16 to 18, 32 | 1% 1784, 3% 1787, 29% 1789, 90% 1811; in advertisements it passed the jenny about 1795 | years from 1779 | Britain | Maw and others 2022, table 1 and p. 36, [White Rose](https://eprints.whiterose.ac.uk/id/eprint/175067/11/The%20Economic%20History%20Review%20-%202021%20-%20Maw%20-%20After%20the%20great%20inventions%20technological%20change%20in%20UK%20cotton%20spinning%201780.pdf) | read | corrected |
| Power loom: the same, of cotton cloth | 20, 31, 43 | 1% 1812, 10% 1820, 55% 1832, 71% 1835, 95% 1845 | years from 1800 | Britain | Allen 2017, table 1, [New York Abu Dhabi](https://nyuad.nyu.edu/content/dam/nyuad/academics/divisions/social-science/working-papers/2017/0004.pdf) | read | checked |
| Speed of a power loom | 35, 65, 76, 100, 130, 200 | a good hand weaver 65, for fewer hours | picks a minute, stops counted | Britain 1802, about 1820, after 1822, 1836, 1842, 1860 | same, pp. 8-9 | read | corrected |
| Threshing machine: nearly all corn | about 95 | hardly named in the county surveys of the 1790s, a chapter in each by the 1810s | years from 1786 | Britain | Collins 1972 for the 1880s (search extract); Caprettini and Voth, [draft](https://www.cemfi.es/ftp/pdf/papers/pew/Caprettini%20Voth%20-%20Swing.pdf) | digest, read | surveys checked, the 95 not checked |
| Threshing machine: farms that used one | 7, 15, 25 | 2 to 5 ha: 3, 12, 29. 5 to 20 ha: 19, 43, 70. 20 to 100 ha: 47, 81, 99 | % at the most: a farm with a steam one and another counts twice | Germany 1882, 1895, 1907 | official census (my sum): 1882 in the [Yearbook 1886](https://digi.bib.uni-mannheim.de/fileadmin/statjahrb/514401303_1886/pdf/514401303_0028.pdf), p. 18; sizes and [1895](https://www.marxists.org/archive/lenin/works/1916/naq/german-agrarian-statistics.htm), [1907](https://www.marxists.org/archive/lenin/works/1916/naq/german-statistics-1907.htm) as Lenin copied them | read, quoted | checked |
| Mowing machine: farms that used one | 0.4, 0.6, 5 | 20 to 100 ha: 4, 7, 52. Over 100 ha: 29, 32, 82 | % | same | same | read, quoted | checked |
| Hot blast: half the furnaces | 14 | 42 of 80 in 1843 | years from 1829 | south Staffordshire; slower in south Wales | [Wikipedia](https://en.wikipedia.org/wiki/Hot_blast) | digest | checked |
| Steam: hands in works that had it | 18, 24, 41, 51 | works: 7, 15, 20, 21; of the hands, water had 27 in 1850 and 5 in 1880 | % | United States 1850, 60, 70, 80 | Atack, Bateman, Margo 2008, table 1, [Boston](https://people.bu.edu/margora/YEXEH931.pdf) | read | checked |
| Open hearth: half and nine tenths of steel | 41, about 70 | 28% 1899, 60% 1909, 91% 1937 | years from 1865 | United States | Bureau's table, [NBER](https://www.nber.org/system/files/chapters/c6424/c6424.pdf) (two search extracts agree) | digest | not checked |
| Electric motors: tenth and half of driving power | 17, 34 | under 5% 1899, 25% 1909, 53% 1919, 78% 1929 | years from 1884 | United States, works | Devine 1983, pp. 349, 359, 369, [copy](https://gwern.net/doc/economics/automation/1983-devine.pdf) | read | checked |
| Twelve machines: half of the large firms | 10 in the middle | 1 to 17; four of them over 16 | years from the first firm | United States 1892-1958, coal, steel, railways, beer | Mansfield 1961, off a small graph in Hondap and Kydes 1979, p. 3, [OSTI](https://osti.gov/servlets/purl/6003087) | quoted | corrected (was 8 to 9) |
| By-product coke oven, continuous coal cutter: half of the firms | 15 and 3 | "frequently" ten or more | years | United States | Mansfield 1982, section 7, [ERIC](https://files.eric.ed.gov/fulltext/ED229517.pdf) | read | checked |
| Diesel for steam inside one railway, a tenth to nine tenths | 9 | a fifth in 3-4, a tenth over 14 | years | United States | Mansfield, in [Popp's lecture 17](https://dcpopp.expressions.syr.edu/wp-content/uploads/PAI776_lecture17.pdf) | quoted | checked |
| Oxygen steel: part of output | 65 in 1967; 53 in 1971 | West Germany 30 in 1967 | % | Japan; United States; process of 1952 | Minerals Yearbook and others (two search extracts agree) | digest | not checked |
| From hearing of hybrid corn to sowing it | often 5 | | years | Iowa, 1930s | Ryan and Gross 1943, in Beaman and others 2020, p. 4 | quoted | checked |
| Hybrid corn: tenth, half, nine tenths of acres | 11, 13, 15 Iowa; 12, 18, 30 all | 0.1% in 1933, 96% in 1960; seed at three and a half times the price of the old | years from first sale, 1925 | United States | Sutch 2008, figures 1 and 2, [Riverside](https://economics.ucr.edu/papers/papers08/08-07.pdf); price: Meyers and Rhode, [draft](https://conference.nber.org/conf_papers/f119442/f119442.pdf), p. 9 | read | checked |
| Tractors: tenth and half of farms | 17, 41 | 47% 1950, 60% 1954, 81% 1969 | years from 1910 | United States | Olmstead and Rhode 2001, table 1, [Davis](https://faculty.econ.ucdavis.edu/faculty/alolmstead/Recent_Publications/Reshaping_the_Landscape.pdf) | read | checked |
| Tractors: tenth, half, nine tenths of draught power | 9, 24, 43 | 11% 1920, 40% 1930, 65% 1940, 88% 1950, 97% 1960 | years from 1910 | same | same, table 3 | read | checked |
| Bred wheat; bred rice: part of the fields | 19, 49, 74, 86; 10, 35, 55, 65 | all crops: Asia 13, 43, 63, 82; Africa south of the Sahara 1, 4, 13, 27 | % | Asia 1970, 80, 90, 98 | Evenson and Gollin, table 2, [FAO](https://www.fao.org/4/Y4344E/y4344e06.htm) | read | checked |
| Telephone: tenth, half, nine tenths of homes | 27, 70, 93 | fell from 41 to 31% in the slump | years from 1876 | United States | Our World in Data | read | checked |
| Electric light | 26, 43, 67 | | years from 1882 | same | same | read | checked |
| Farms with electricity | 13, 33 | with their own plants. From the mains: 11 in 1935, 42 in January 1944 (search extract) | % | United States 1930, 1940 | Historical Statistics, chronology, [Cambridge](https://hsus.cambridge.org/HSUSWeb/essay/pdf/Da.ESS.01.pdf) | read | corrected |
| Farms with a car; with a telephone | 58; 34 | all homes: 59; 40 | % | United States 1930 | same; homes: Our World in Data | read | checked |
| Motor car | 29, 40, 103 | half was lost again from 1943 to 1946 | years from 1886 | United States | Our World in Data | read | checked |
| Wireless; refrigerator | 5, 11, 27; 4, 15, 27 | another count of refrigerators has 2, 11, 26 | years from 1920; 1927 | same | same | read | checked |
| Washing machine: tenth and half | 22, 57 | never above 81%; any washer: 39% in 1920 | years from 1908 | same | same | read | checked |
| Mobile telephone; home computer | 13, 21, 32; 8, 23, not yet | computer 78% in 2016, 89% if pocket ones count | years from 1981; 1977 | same | same | read | checked |
| Hands who use a computer at work | 25, 37, 46, 50 | labourers and machine hands 17 in 1997 | % | United States 1984, 89, 93, 97 | [Education digest, table 424](https://nces.ed.gov/programs/digest/d98/d98t424.asp); first two from search extracts | read, digest | last two checked, first two not checked |
| Cowpox: children treated | over 73 | after the law of 1816 | % | Sweden 1816-20, 15 years after the start | Sköld 1996, in [Munich paper 57650](https://mpra.ub.uni-muenchen.de/57650/1/MPRA_paper_57650.pdf), p. 9 | quoted | checked |
| Containers: use from 20 to 80 in 100 | 6 | goods fit for them, by sea | years | trade of Britain 1967-73, Japan 1970-76 | Bernhofen and others 2013, p. 11, [Nottingham](https://www.nottingham.ac.uk/gep/documents/papers/2013/2013-02.pdf) | read | checked |
| Combines on farms | 1, 4, 61, 190, 711 | 1950 by the census in table 10: 714; 96 in 100 of those of 1930 in the west (search extract) | thousands | United States 1910, 20, 30, 40, 50 | Brodell and others 1953, table 1, [Internet Archive](https://archive.org/details/farmpowerfarmmac101brod) | read | checked, but for 1910 |
| Small grain cut by combines | 63, 84 | | % of acres | United States 1945, 1950 | USDA, Agriculture 1954, a graphic summary (search extract; the page refuses readers) | digest | not checked |
| **How many never do** | | | | | | | |
| Counties with four Newcomen engines or more; five Watt engines or more | 30; 14 | out of 84 | counties | Britain 1800 | Nuvolari and others, tables 2 to 4 | read | checked |
| Roads under a turnpike trust at the most | 17 | half of those miles came in the 1750s and 60s; they were the busiest | % of miles | England and Wales, 1830s | Bogart 2004, p. 1, [Irvine](https://www.economics.uci.edu/files/docs/workingpapers/2004-05/Bogart-02.pdf) | read | checked |
| Parishes with a railway station | 11, 28 | 9,489 parishes and joined parishes; the usual distance to one fell from 10 km to 3.5 | % | England and Wales 1851, 1891 | Bogart and others 2021, pp. 13-14, [Irvine](https://sites.socsci.uci.edu/~dbogart/railwayspopulation_aug102021.pdf) | read | checked |
| Hybrid corn where it had paused | 30-60 dry west, 70-80 south | nearly 100 in the Corn Belt; later nearly 100 almost everywhere (Dixon 1980, in Meyers and Rhode, p. 5) | % of acres | United States 1959 | Griliches 1960, p. 279 | read | corrected: not an end |
| Countries without containers | 35 of 157 | some with no coast; 6 or 7 by 2008 (Rua) | countries | 1990 | Bernhofen and others, p. 10 | read | checked |
| How much a poor country uses a thing it has | 54 | half of the cases under 67, a tenth under 17 | % of the rich | 31 techniques | WIPO paper 91, pp. 19-20 | read | checked |
| Villages where nobody copied | 45 | after 3 years | % | Malawi, planting in pits, +44% yield | Beaman and others 2020, p. 3, [Northwestern](https://faculty.wcas.northwestern.edu/~lab823/BBMM_Feb2020.pdf) | read | checked |
| **What gain it takes** | | | | | | | |
| What a jenny gave back in a year | 38, 2.5, -5.2 | England 12 to 59; other investments 15 | % | England, France, India about 1780 | Allen 2007, pp. 10-11 | read | checked, but disputed (see the foot) |
| Speed of hybrid corn | under 4 where best, over 13 where worst | goes with bushels an acre and acres a farm | years from 12 to 88% | United States | Griliches 1960, figure 7 | read | checked |
| Yield gained when Iowa began | 7 to 9 | Griliches says 15 to 20 | % | Iowa 1926-33 | Sutch 2008, p. 9 | read | checked |
| Mansfield's speed | 0.53 × gain − 0.027 × size − 0.29 (beer), 0.52 (steel), 0.57 (coal), 0.59 (railways) | mean 0.47 | a year | as above | Hondap and Kydes, p. 4 | quoted | checked |
| **Learning and years** | | | | | | | |
| Cotton spinning by machine, gain in output for what goes in | +82 | mostly because the worst closed | % | France 1806-40 | Juhász and others, [summary](https://nber.org/papers/w27503) (two search extracts agree) | digest | not checked |
| Bosses with 10% more schooling | +0.02 | | chance to use numbered machine tools by 1970 | United States, 104 firms | Mansfield 1982, section 7 | read | checked |

## The speed of taking up, side by side

*b* a year, all my sums from the table. Tenth to nine tenths takes 4.4 / *b* years.

| Before 1900 | *b* | After 1900 | *b* |
|---|---|---|---|
| Newcomen's engine, middle county | 0.055 | Electric motors in works | 0.12 |
| Threshing machine, German farms of one size | 0.10 | Tractor, by draught power | 0.13 |
| Mule | 0.19 | Hybrid corn, United States | 0.24 |
| Power loom | 0.19 | Containers, Britain and Japan | 0.46 |
| Watt's engine, middle county | 0.21 | Twelve machines, large firms, mean | 0.47 |
| Mowing machine, German farms of 20 to 100 ha after 1895 | 0.22 | Diesel inside one railway | 0.49 |
| | | Hybrid corn, Iowa | 1.1 |

## Shapes and causes

- **Slow, quick, slow.** Nearly every count makes an S. It starts slowly because few can be copied.
- **Speed and end level go with the gain, and with the size of whoever gains.** Where corn yielded most, on the largest fields, hybrid seed went quickest. The jenny was taken up in England and hardly in France, where people knew it well and the state pushed it. Ulster wove linen by hand while cotton looms ran next door in Britain, until the famine made wages rise.
- **Large ones first, for machines.** In 1880 a fifth of American works had steam, but half of the hands worked in them. In 1950 under half of the farms had a tractor, and tractors gave nearly nine tenths of the draught power.
- **The other way round for crops.** Half of Norfolk's farmers grew turnips when turnips had 7 in 100 of the land. So count by work done, not by heads, in both cases.
- **Old and new side by side, also with one owner.** A railway took nine years over its own engines. Iowa farmers first tried hybrid seed on some 15 to 30 in 100 of their corn land, and half the farmers had tried it one or two years before half the land had it.
- **The new thing is poor at first.** Looms went from 35 picks a minute to 65 in twenty years and to 200 by 1860. Much slowness is waiting for a better one. The game's later ideas do this for some machines.
- **A shock tips it, or helps:** the wars with France for threshing, a law for cowpox, a standard box for containers. The drought of 1936 helped corn (see the foot).
- **Distance matters most at the start,** then fades. Seed went faster east and west than north and south, because it was bred for a length of summer.
- **Latecomers are quicker.** Coal took some 90 years to win nine tenths of England's iron, and 45 of America's.
- **Town before country where a wire has to be laid.** In 1930 two thirds of American homes had electric light and one farm in eight. Farms had as many cars as homes at large, and nearly as many telephones. The first reading said this of all things.
- **Who carries it.** Newcomen's engines were built by local millwrights and stood in clusters. Boulton and Watt sold to the whole country, and theirs did not. Sellers went first where the market was.

## Where the game asks the wrong question

1. It asks *when does the town know?* Every source asks *what share of those who could use it do?* People often knew for years.
2. An idea travels blind. It should come sooner where it would pay, since sellers and copiers go there.
3. Sooner or later every town knows everything. That does no harm if use is counted apart. Then "never" comes out by itself: too small, too dry, too cheap in hands. But do not set an end level by hand from hybrid corn: what looked like an end in 1959 was a pause, until better seed came.
4. A town has one skill for each idea. French cotton mills differed widely among themselves for a generation, and the trade got better mostly because the worst closed. A mill of a hundred hands that has learnt nearly all in three years (`LEARNT_BY_HANDS`) looks too quick for a new trade. The loom doubled its speed in some twenty years, by a whole trade's work.

## What could not be found

- Any count from one market town to the next. Counties are the closest. Collins, in a search extract, has a threshing machine in almost every parish of Fife by 1800, fourteen years after the first. His paper stands behind a gate for readers like us.
- Mansfield's table of 1961 and Griliches's of 1957, by machine and by state. We had a graph, a quoted equation and Griliches's shorter article.
- The reaper by share of the harvest (David, Olmstead), and coke's part of iron, in tons, between 1750 and 1788.
- Threshing machines by share of farms in Britain. Germany has it.
- The end of the threshing story (nearly all corn by the 1880s), open hearth, oxygen steel, small grain by combine and the French mills were seen in search extracts only. The pages refuse automatic readers, as do IIASA (Grübler's many diffusion times) and most of Cambridge. We left it at that.
- Before 1900 nearly all is Britain, the United States and Germany. France, Prussia and Sweden have one or two figures each, Asia and Africa begin about 1970.
- The game's own pace. Short runs with only two years lived beforehand starved in the first years, so they show nothing about ideas.

Struck because no source could be opened for it: oxygen steel at 41 in 100 in Japan in 1964, and farms with electricity "over 80" in 1950. Struck because it is wrong: looms at 65 picks "early on", hybrid corn's end level, town before country in all things, and the gain as a factor of 0.3 to 3. The turnip's hundred years counts from the very first field in two counties. From the start of the quick spread in Norfolk it was some fifty.

## Who disagrees about what

- **When did the power loom pay?** Allen: from 1803, with the dressing machine and high pay. The game's note: Roberts, 1822. Von Tunzelmann, quoted by Allen, still finds hand weaving of fine cloth holding its own in the mid-1830s; Lyons and Allen answer that he gives a weaver one loom where she had two. I take 1803 for the year and let the cost sheet decide the rest.
- **Did the jenny pay in France?** Allen says no, 2.5 in 100. Gragnolati, Moschella and Pugliese (2011, [abstract](https://www.lem.sssup.it/WPLem/2010-09.html)) say yes: he lets the spinner make no more yarn than before, only in fewer hours. Humphries and Schneider also dispute his wages for spinners (title only seen). The count of jennies stands; the 38, 2.5 and −5.2 should not be used to set a number.
- **How much more did hybrid corn yield at first?** Griliches 15 to 20 in 100, everywhere alike. Sutch, who went back to Iowa's trials, 7 to 9 before 1934. I take Sutch.
- **Was it the drought?** Sutch: that of 1936 set it off. Meyers and Rhode (draft): that of 1934 more than that of 1936, and only where some hybrids stood already; a dry year slows sowing the year after, many dry years hasten it. Griliches does not speak of weather.
- **Do poor districts stop short?** Griliches in 1960: yes, at 30 to 80. Dixon in 1980, with later years: nearly all went to nearly 100. I take Dixon.
- **Does language carry technique?** Keller: about a sixth of it, among seven rich countries. Caselli and Coleman (2001, abstract): nothing once trade and schooling are counted, for computers. I would leave it out.
- **How far does it reach?** By country the good of a neighbour halves in 530 km (Comin and others) or 1,200 (Keller). By French department a third is left after 110 to 480 km. None of them measures one hop between towns, so `VISIT_HOURS` stays a guess.
- **How early was coke iron common?** King's two chapters give 62,400 and 66,000 tons for 1788, and he calls the list of that year exceptional. The furnaces tell the same story without the tons.
- **How good are the counts of spindles?** Colquhoun has the mule's go from 50,000 to 700,000 in two years, and Crompton counted for his own claim. Maw and his colleagues doubt both, but their own count of advertisements agrees on the turn, about 1795.
- **Did inoculation spread to large towns?** Razzell says yes, Davenport and her colleagues find no sign of it before 1800.
- **How many countries lacked containers?** Bernhofen: 35 of 157 in 1990. Rua: nearly 90 in 100 had a port by 1983. The first list has countries without a coast and asks for international trade.
