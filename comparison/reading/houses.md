# Houses: what is known, for `crates/towns`

Read on 23 December 2026, and checked the same day by somebody else, who opened the sources again. Both of us read pages and papers through a tool that answers questions about a text, PDFs through a public text reader (r.jina.ai). Neither saw a page with their own eyes. What was met only as a search result's extract is marked "extract". "My sum" is arithmetic on a source's figures; all of it was worked again.

The last column of the table says what the check found: **checked** (seen in the source), **corrected** (seen, and it said something else than this page did), **not checked** (the source would not open). What fell is listed under "Struck".

## What the game should take from it

**1. A house that is mended has no age at which it dies.** Give it a yearly chance to go. Where houses are kept it is small: 0.07 in a hundred a year in France, 0.08 in Britain, 0.13 in Germany, 0.15 in Switzerland, 0.17 to 0.28 in the Netherlands, all about 1995 to 2007. England lost 0.34 a year from 1911 to 2017, but slum clearance and bombs are in that. The game clears and rebuilds by its own decisions, so the chance beside them should be the small one, about 0.1. Put 0.35 there and slums are cleared twice.

**2. A shrinking town does not lose a few houses every year. It keeps them, half used, for generations, and then loses them in a wave.** This is the greatest change the check made. Hoorn lost a third of its people between 1622 and 1795 and hardly a house (2,715 in 1632, 2,706 in 1798). Then it lost a tenth of its houses or far more within twenty years. Enkhuizen lost 0.3 in a hundred a year up to 1796 and 1.6 a year after. What set the wave off was an owner's sum: the tax on the house went on, mending cost more than it brought, and the bricks and beams often sold for more than the house. So let owners do that sum each year. It needs no rate for falling.

**3. The numbers.**

| Number | Now | Take | Why |
|---|---|---|---|
| `EMPTY_USUAL` | 0.05 | 0.05, mark it read | England and Wales 2.8 to 7.4 in every count from 1801 to 1911; Scotland 8 in 1911. In 1901 two fifths of the "empty" houses were shops and offices with nobody asleep in them |
| `walls_last` for a kept house | 20 to 120 years, by material | no end; a yearly chance of 0.1 in 100 | see 1 |
| Mending (`keep`) | about 1 to 1.3 in 100 of the cost of building a year (my sum from the parts) | 1.5; anything from 1 to 2 can be defended | a tenth of the rent (London's council, new blocks, 1910) to a quarter (Amsterdam), where rent is about 7 in 100 of the price |
| What an owner of houses asks for waiting | `WAITING` 0.10, mixed with the bank's rate | 0.05, as `PUBLIC_WAITS` | see 4 |
| `ROOMS_A_HEAD` in 1750 | 0.9 | 0.9 for a country like England, still a guess; 0.5 for one like Scotland | England 1.05 in 1911; Scotland 0.56 in 1861 and 0.69 in 1911 |
| `room.least` | 0.2 | leave, mark it read | 19 in 100 Scots lived more than four to a room in 1861, so five to a room was common. The 0.26 this page first gave was the mean of London's crowded, not their worst |
| Rent aimed at, 1750 | 12 in 100 | 6 in the country, 18 in a great city | Eden's labourers 5 to 7 (`world.csv`, two families only); Amsterdam 18 |
| Rent aimed at, 1900 | 24 | 16, and about 20 in the largest city | England and Wales 16 (1904, Scots and Irish left out), Germany 17, Amsterdam 16, Paris 18; London 23 in 1904 from 41 families, 18 in 1925 |
| Rent aimed at, 2050 | 31 | 20 at the most | rich countries today 15 to 27, but fuel, water, furniture and repairs are in it, and the game counts warmth apart |
| `months` of all kinds | 5 to 22 | leave, mark it read | they fit: a house 5, flats 13, blocks of concrete 19. All from after 1945 |
| Earth walls | any month | March to September only | each lift dries for two to three weeks |

**4. Rents will come out about one and a half times too high for what a house costs.** At ten in the hundred a room must bring about 12 in 100 of its cost each year. Before 1914 houses brought about 7 of their price before costs: Britain 6.8, Paris 6 to 7, Copenhagen 6 to 8, Sweden 7 to 10, America 8 to 10. After costs that was 4 to 5. At five in the hundred, with 1.5 for mending and one room in twenty empty, the game's own formula gives 6.9 (my sum). So I would give whoever lives from rents a rate of their own near five. Ten is Stella's number for people in general, and I would leave it there.

**5. Let the ground near the middle be compared with this.** Its price halved with every 0.9 kilometres from the middle in Berlin in 1890, 1.3 in 1900, 1.6 in 1910 and 1.9 in 1936. That is a ruler for the curve in `worth.rs`. By 1936 distance explains only four tenths of the differences, against three quarters in 1890, so do not press the later curves onto it.

## Figures

| What | Value | Range | Unit | When, where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| Homes of 1911 still there | 70 | 66 to 71 | in 100, after 106 years | England, 1911 to 2017 (my sum) | 7.55 million houses, [census 1911, table 90](https://visionofireland.org/census/table/EW1911GEN_M90); 4.97 million homes older than 1919, [table 7](https://www.ageing-better.org.uk/sites/default/files/2020-03/Accompanying-data-reference-report.pdf). England taken as 94 in 100 of both countries | both; the 94 is from memory | checked. The next row, a second way to it, agrees |
| Houses known to have gone | 25 at the least | | in 100 of those of 1911 | England and Wales, 1914 to 1985 (my sum) | 1.5 million cleared 1955 to 1985, [Wikipedia on the ministry's figures](https://en.wikipedia.org/wiki/Slum_clearance_in_the_United_Kingdom); 218,215 by war, [Commons 1949](https://api.parliament.uk/historic-hansard/written-answers/1949/feb/03/war-destroyed-houses); 151,844 slums to 1937 and 60,000 others, [Commons 1938](https://api.parliament.uk/historic-hansard/commons/1938/mar/03/construction-and-demolitions) | yes | added. Clearances of 1938 and 1939 and for roads after 1955 are missing; some of these were only closed, and some of the bombed were built after 1911 |
| Homes pulled down | 0.15 | | in 100 a year | Switzerland, now | [Heeren and Hellweg 2019, table 1](https://www.research-collection.ethz.ch/server/api/core/bitstreams/66438732-a1ff-422e-8bd9-f1653e84fb3a/content) | yes; a model's base value | corrected: 0.3 is a thought experiment, no reading |
| The same | 0.17 to 0.28; 0.13; 0.08; 0.07 | Dutch social housing 0.3 to 0.7 | in 100 a year | Netherlands 1995 to 2007; Germany; Britain; France | [Thomsen and Van der Flier 2008](https://repository.tudelft.nl/file/File_db121fb2-95db-4c24-9f8a-706acd24f435?preview=1) | yes | added. The state of the building was the ground for 3 in 10 |
| Age of homes when pulled down | 81; 67; 32 | | years | Britain; USA; Japan, published 2020 | Japan's housing ministry, in [Housing Japan](https://housingjapan.com/blog/are-30-years-a-lifetime-why-the-japanese-prefer-brand-new-homes/) | quoted | checked in the page that quotes it |
| Life of a house, reckoned | 129; 227 | built since 1990: 77; 168 | years | Denmark, houses; blocks | [Andersen's thesis 2023](https://backend.orbit.dtu.dk/ws/files/336430606/Rune_Andersen_PhD_thesis.pdf), 124,084 cases, also in a [review, Buildings 2026](https://www.mdpi.com/2075-5309/16/11/2269) | yes | corrected: a curve's forecast for standing houses, not the age of those pulled down. Few blocks were, so 227 is weak |
| Age when pulled down, timber | 53; 80 | | years | South Korea; Minnesota | the same review | quoted | corrected: the first is a computer's estimate, the second the review's own fit to 148 cases |
| Life of a house, standing ones counted | 130 | | years | USA, surveys 1985 to 2009 | [Ianchenko and others 2020](https://research.be.uw.edu/publications/title-377/) | summary | checked in the summary; the 102 not found there |
| Sod house | 6.5 | 6 to 7 | years lived in | Nebraska | [state historical society, leaflet 3](https://usgennet.org/usa/ne/topic/resources/NSHS/EDLFT/edlft03.html) | yes | checked; it says a few are still lived in, and gives no age |
| Cob wall, coated and roofed | over 100 | a parsonage stood some 230 or more | years without repair | Devon | C. B. Allen, quoted in [Williams-Ellis 1920](https://gutenberg.org/ebooks/32048.html.images) | yes | corrected: the word is Allen's and not Williams-Ellis's |
| Mending | 26 | | in 100 of rent | Amsterdam orphanage, 1682 to 1806 | [Eichholtz and others 2018, note 5](https://www.landecon.cam.ac.uk/sites/default/files/2023-05/rerc-wp_19-01-lindenthal-et-al.pdf) | yes | checked |
| Mending and decay, taken off for tax | 25 | mills 33 | in 100 of rent | France, law of November 1790 | [Archives parlementaires, title II, articles 10 and 14](https://iiif.persee.fr/b0e2cf11-597c-427d-8ac7-68bcc0acf13b/b79c7314-5088-4bbf-bf78-b150b0636d60/res/pdf) | yes | checked |
| Mending, renewal, insurance, water, arrears | 27.4 | | in 100 of rent, middle house | Amsterdam, two owners of some 90 houses, 1889 to 1969 | [Eichholtz and others 2020, 3.3.2](https://www.landecon.cam.ac.uk/sites/default/files/2023-05/crerc-wp-2020-01-lindenthal.pdf) | yes | corrected: this page said Paris, 1809 to 1943. The authors had no costs for Paris and used Amsterdam's. One of the two owners is the orphanage of the row above |
| All costs but tax | 32.0 | 32.7 in an earlier version | in 100 of rent | homes of four Oxford and Cambridge colleges, 1901 to 1983 | [Chambers and others 2021, table 6](https://academic.oup.com/rfs/article/34/8/3572/6187963) | yes | checked |
| Set aside for repairs | 9.6 | 13 when rates and empties are taken off (my sum) | in 100 of gross rent, rates in it | London's council, workers' blocks, 1910 | [table E](https://wellcomelibrary.org/moh/report/b1825259x/277) | yes, a poor scan | added. New buildings. Rates and taxes took 17.6, empties 8.9 |
| Running costs and decay | 33 | | in 100 of rent | 16 rich countries | [Jordà and others 2017, note 12 and appendix](https://fraser.stlouisfed.org/files/docs/historical/frbsf/workingpapers/frbsf_wp2017-25.pdf) | yes; their assumption | checked; where a country has figures they use those |
| Rent before and after costs | 7.0; 4.3 | Amsterdam 1900 to 1979: 10.1; 5.9 | in 100 of price | Paris, 1809 to 1942 | Eichholtz and others 2020, table 2 | yes | checked. The 4.3 rests on Amsterdam's costs |
| Rent before costs | 6.8 | 5 after costs | in 100 of price | Britain, 1895 to 1913 | Cairncross, in Jordà and others, appendix | quoted | added |
| The same | 6.4; 6 to 7; 7 to 10; 8 to 10 | Paris by quarter 5.1 to 7.8 | in 100 of price | Paris 1906; Copenhagen 1912; Sweden 1892 to 1899; USA 1899 to 1938 | the same appendix | quoted | added. For Copenhagen 13 years' rent, which is 7.7 (my sum). One writer of 1903 gives Paris 4 |
| Rent before costs, homes | 5.3 | half of them 2.9 to 6.7; 3.2 in 1961 to 1983 | in 100 of price | the four colleges, 1901 to 1920 | Chambers and others 2021, table 5 | yes | corrected from 5, which was for all their property |
| Rent over cost of building | 5 to 6 in the country; about 8 in towns | towns 5 to 14 | in 100 a year | English cottages, 1860; manufacturing towns, 1842 | [Once a Week, 1860](https://en.wikisource.org/wiki/Once_a_Week_(magazine)/Series_1/Volume_2/The_cost_of_cottages) | yes; my sum | corrected: the towns' 8 is the middle of the costs against the one rent given, and was left out before. Nothing says if ground is in the cost |
| Houses being built on the day of the count | 0.88; 0.89; 0.95 | | in 100 of all that stood | England and Wales, 1811; 1821; 1831 | census 1911, table 90: 16,207, 19,274 and 24,759 houses being built, beside 1,797,504, 2,088,156 and 2,481,544 lived in and 51,020, 69,707 and 119,915 empty | extract; my sum | added 25 December 2026; the table itself did not open that day |
| Houses more than ten years before | 1.6; 1.9 | | in 100 a year | England and Wales, 1811 to 1821; 1821 to 1831, when the people grew by 1.5 a year | the same counts | extract; my sum | added. With those that fell it is some two a year, so a house was half a year in building. For 1750, when the people hardly grew, about one a year is a guess |
| Houses empty | 3.5; 4.5; 7.4; 5.4 | 2.8 to 7.4 | in 100 | England and Wales, 1801; 1851; 1881; 1911 | census 1911, table 90 | yes; my sum | checked. In 1901 3.9 without shops and offices |
| Houses empty | 8.0 | | in 100 | Scotland, 1911 | [census of Scotland 1911](https://www.visionofbritain.org.uk/census/S1911POP/9) | yes; my sum | added |
| Flats empty | 2.6; 6.85; 1.0; 5.0 | 3 was thought right | in 100 | Berlin, 1890; 1895; 1901; 1910 | [Pohle 1914](https://de.wikisource.org/wiki/Die_Wohnungsfrage) | yes | checked |
| Homes empty | 5.9; 8.0; 8.7; 10.2; 22.8 | 1960: 3.4 by table, 5.7 in the text; 2000: 7.9 by the second source | in 100 | Detroit, 1970; 1980; 1990; 2000; 2010 | [Goodman, tables 1 to 3](https://allengoodman.wayne.edu/Research/PUBS/Deep/S-Housing-JHEC.pdf); Hodge and others, table 2 | yes; my sum | checked. The two disagree about 2000 |
| Homes empty | 10; 20; 8 | 25,000 and 62,500 flats | in 100 | Leipzig, 1990; 2000; 2012 | [Power and others, p. 14, 31](https://eprints.lse.ac.uk/67845/1/casereport107.pdf) | yes | checked. The 8 counts buildings, and cannot be set beside the others |
| Houses in Leiden | 9,285; 8,567; 6,130 | 450 empty in 1749, 5 in 100 | houses | 1659; 1749; 1808 | Tjalsma 1985 in [Van Oosten, p. 26](https://www.sidestone.com/openaccess/9789088903144.pdf) | quoted | checked in the book that quotes it. A powder ship blew up in 1807 |
| People in Leiden | 55,000; 37,000; 31,000; 28,000 | about 1675 also over 70,000 | people | 1675; 1750; 1795; 1815 | Walda 2020, [article](https://bulletin.knob.nl/index.php/knob/en/article/view/663); 1750 from extracts, 36,000 to 37,000 | yes; 1750 an extract | checked but for 1750. The 65,000 given before was not found |
| Enkhuizen: houses | 3,615; 2,105; 1,026 | 300 of the 2,105 empty, 14 in 100 | houses | 1630; 1796; 1840 | [Walda 2016](https://bulletin.knob.nl/index.php/knob/article/download/93/94/99) | yes | corrected: 1796 and its empties added. 0.3 in 100 a year before it, 1.6 after (my sum) |
| Enkhuizen: people | 20,967; 6,803; 4,988 | | people | 1622; 1795; 1840 | the same, [notes](https://bulletin.knob.nl/index.php/knob/article/view/93) | yes | checked |
| Hoorn: houses | 2,715; 2,817; 2,706; 2,450 | | houses | 1632; 1732; 1798; 1812 | the same | yes | corrected: this page had 1,600 of 2,817 gone from 1732 to 1840. A chronicle has 1,600 buildings, warehouses too, gone from 1795 to 1816, and the count of 1812 does not bear it out |
| Hoorn: people | 14,139; 9,551; 7,418 | | people | 1622; 1795; 1829 | the same, notes | yes | added |
| Haarlem: houses gone | 1,214 of 7,963 | another estimate: a fifth in the French years alone | houses | 1732 or 1734 to 1807 | Walda 2020 | yes | checked. By 1801 a third of the newest quarter was gone |
| Haarlem: people | 45,000; 17,400 | | people | 1732; 1815 | the same | yes | added |
| Ground without a building inside Enkhuizen's walls | 73 | pasture 41, orchard 19, kitchen garden 10 | in 100 of all ground | 1832 | [Urban farming in the Netherlands, fig. 2.17](https://pure.uva.nl/ws/files/58925544/NAR_68_Urban_farming_and_ruralisation_in_the_Netherlands.pdf) | yes | checked. Its newest quarter was never filled |
| Homes in Detroit | 533,000; 529,000; 461,000 to 471,000; 349,000 | 186,800 permits to pull down, 1970 to 2014 | homes | 1960; 1970; 1980; 2010 | [Hodge and others 2015, table 2](https://www.lincolninst.edu/app/uploads/legacy-files/pubfiles/2532_1872_Hodges%20WP15TH1.pdf); Goodman | yes | checked; 1.0 in 100 a year from 1970 |
| House plots lying bare | 27 | over 90,000 | in 100 | Detroit, 2009 | Hodge and others | yes | checked |
| People after the pit shut | 863 to 331 | | people | Blackball, New Zealand, 1964 to 1971 | [Environmental Research 2025](https://iopscience.iop.org/article/10.1088/2753-3751/adafaa) | yes | checked. A second mine there shut in 1971 |
| People to a room | 0.95 | towns 0.97, country 0.89, London 1.14; Gateshead 1.40, Great Yarmouth 0.72 | people | England and Wales, 1911, homes under ten rooms, kitchen counted | [census 1911, report](https://www.visionofbritain.org.uk/census/EW1911GEN/6) | yes | checked |
| The same | 1.79; 1.59; 1.48; 1.44 | | people to a room with a window | Scotland, 1861; 1881; 1901; 1911 | census of Scotland 1911 | yes | added. The only count before 1891 |
| The same by size of home | 1.92; 1.71; 1.37; 1.19; 0.87; 0.59 | crowded homes of one room 3.8 in 1891, 3.6 in 1911 | people | London, 1911: homes of 1; 2; 3; 4; 6; 9 rooms | [table 75](https://www.visionofbritain.org.uk/census/table/EW1911GEN_M75) | yes | checked |
| More than two to a room | 9; 17; 31; 38; 54 | Leicester 1, Gateshead 34 | in 100 people | 1911: England and Wales; London; Edinburgh; Dublin; Glasgow | the report; [table 86](https://www.visionofbritain.org.uk/census/table/EW1911GEN_M86) | yes | checked. The report itself warns against setting the three countries side by side |
| More than two; more than four | 57; 19 | 44; 8 in 1911 | in 100 people | Scotland, 1861 | census of Scotland 1911 | yes | added |
| What a home was worth | 100; 90; 88 | 64 in 1600 to 1624 | index, for each home | England, 1750 to 1774; 1800 to 1824; 1850 to 1874 | Clark, in Eichholtz and others 2018, table 2 | quoted | corrected: for each home and not for each head |
| Rooms a head now | 1.7 | 1.0 Turkey, 1.1 Poland, 2.0 Britain, 2.6 Canada | rooms | rich countries | [OECD](https://oecd-better-life-index.truth-and-beauty.net/topics/housing/) | yes | checked; no year given |
| What homes take of income now | 20 | Korea 15, Slovakia 27; Britain 23, USA 18 | in 100, fuel, water, furniture and repairs in it | rich countries | the same | yes | checked |
| Rent over income by class | 18; 18; 29; 30; 22; 17 | a labourer 14 in 1561, 18 in 1734 and 1805 | in 100 | Amsterdam 1742: the 25th, 50th, 75th, 90th, 95th and 99th of 100 households | [Urban History, table 3](https://www.cambridge.org/core/journals/urban-history/article/canal-palaces-and-damp-basements-capitalism-housing-inequality-and-living-standards-in-early-modern-amsterdam/B1FCF8624C98B325D79D4FF90D3F92CC) | yes | checked. Built from two lists: rents of 1734 moved to 1742, and incomes from a tax on the top quarter. The lower half are builders' wages for 250 days |
| Rent over income, workers | 14 | Scotland 11, north 13.5, midlands 17, London 23, rest of England and Wales 17 | in 100 | Britain and Ireland, 1904, 990 families | [Gazeley and Newell, table 9](https://repec.iza.org/dp3199.pdf) | yes | corrected: half are Scots. England and Wales alone 16.5 (my sum, 352 families). London is 41 families |
| The same | 17 | 14 to 18; officials and teachers 19 to 21 | in 100 | Germany, families of small means, by income from 1,200 to 4,000 marks | Pohle 1914 | yes | added. No year given |
| Rent over spending | 13 | | in 100 | 2,567 workers' families, some owning, USA 1901 | [Bulletin 53, p. 706](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_v09_0053_1904.pdf) | yes | checked. Tenants paid more; how much more was not found |
| Rent over budget, tenants | 16; 12; 18; 18 | tenants there now 34 to 39 | in 100 | Amsterdam 1911; Belgium 1910; Paris 1900; London 1925 | Eichholtz and others 2018, table 1 | yes | checked |
| Rent over income | 28; 2 | | in 100 | Berlin 1868, at 1,100 and 80,000 taler | Schwabe, in [Eurozine](https://www.eurozine.com/the-myth-of-affordability/) | quoted | checked in the article that quotes it |
| Hours on the site | 25 | walls and roof alone about 1,350 hours a house in 1947 | hours a m2 | Britain, 96 m2 house of brick, 1953 | [Commons, 4 May 1954](https://api.parliament.uk/historic-hansard/commons/1954/may/04/building-man-hours); [7 February 1947](https://api.parliament.uk/historic-hansard/written_answers/1947/feb/07/house-building-manhours) | yes; my sum | checked. A minister's estimate, and nothing says what is counted |
| One builder's work | a house in a year | 13 to 14 months in 1949 | | Britain, the trade's old rule | [Commons, 22 November 1949](https://api.parliament.uk/historic-hansard/written-answers/1949/nov/22/housing-work-output) | yes | added. The best there is for work before machines |
| Hours on the site | 8.8; 7.0 | flats 5.2 to 9.8 by region; public housing 1959 13 | hours a m2 | USA: houses 1969; flats 1971 | [Bulletin 1755](https://fraser.stlouisfed.org/title/labor-material-requirements-construction-private-single-family-houses-4762/fulltext); [1892](https://fraser.stlouisfed.org/title/labor-material-requirements-private-multifamily-housing-construction-4764/fulltext) | yes | checked |
| Time to build | 21; 57; 84 | public housing of timber 46, of brick 54 | weeks | USA: a house 1969; flats 1971; public blocks of concrete 1959 | the same, and [4766](https://fraser.stlouisfed.org/title/labor-material-requirements-public-housing-construction-4766/fulltext) | yes | checked |
| The same, materials short | 14.5; 11.2 | 18, then under 12 by 1949 | months | Britain, end of 1947: council; private | [Commons, 4 July 1949](https://api.parliament.uk/historic-hansard/commons/1949/jul/04/housing) | yes | checked |
| Cob walls of a large house | 3 | 5 or 6 men for a cottage | months for 8 men | England, before 1914 | Williams-Ellis | yes | checked |
| Price of ground, less for each km out | 54; 41; 35; 31 | distance explains 74, 77, 69 and 39 in 100 | in 100 | Berlin, 1890; 1900; 1910; 1936 | [Ahlfeldt and Wendland, table 3](https://mpra.ub.uni-muenchen.de/24078/1/MPRA_paper_24078.pdf) | yes; my sum | checked |
| Ground rent in house rent | 15 | several times the house in parts of the City; half for all London | in 100 | London's edge, 1886 | [Saunders in the Commons](https://api.parliament.uk/historic-hansard/commons/1886/mar/16/ground-rents-resolution) | yes; his guess | checked |
| The same, valuers' rule | 20 | | in 100 | England, 1967 | [Lords, 11 July 1967](https://api.parliament.uk/historic-hansard/lords/1967/jul/11/leasehold-reform-bill) | yes | checked. A range of 15 to 25 was not found |
| House rent 13 km out against the centre | +25; -13; -36; -56 | | in 100 | London about 1930: homes of 1; 3; 5; 7 rooms, kitchen counted | [LSE paper 394, table 5](https://www.lse.ac.uk/asset-library/Economic-History/WP394.pdf) | yes; my sum | checked. The authors think the true fall is steeper |

## Shapes and causes

**A shrinking town empties in a fixed order.** Prices give way first, then houses stand empty, then they go.

- **After ten years** hardly a house has gone. Detroit had 3 to 6 in 100 empty ten years after its peak. Only a sudden blow does more: Leipzig lost a fifth of its people in the 1990s and went from 10 to 20 empty. A pit village can lose six people in ten in seven years.
- **After thirty years** some 8 in 100 stand empty and about 12 have gone (Detroit, 1980).
- **After sixty years** a third of the homes have gone, up to a quarter of the rest are empty, and one house plot in four is bare (Detroit, 2010). The Dutch towns were far slower: after 75 years Leiden had lost a third of its people and 8 in 100 of its houses.
- **After a century and a half** Enkhuizen had lost two houses in five, and one in seven of the rest was empty (1796). Forty years later half of those were gone too. Inside its walls lay pasture, orchards and thirty farmyards.

**People spread out before houses fall.** Four towns show it. People to a house (my sums, with years that do not quite match):

| Town | At its height | In decline |
|---|---|---|
| Leiden | 5.9 (1659 to 1675) | 4.3 (about 1750) |
| Hoorn | 5.2 (1622 to 1632) | 3.5 (1795 to 1798) |
| Enkhuizen | 5.8 (1622 to 1630) | 3.2, or 3.8 in the houses lived in (1796); 4.9 once a thousand more were gone (1840) |
| Haarlem | 5.7 (1732) | 2.6 (1807 to 1815) |

That is why few stood empty. The game's rents should do this by themselves, and this table is a ruler for it.

**Why the wave came.** From about 1795 trade collapsed. The house tax went on, and an owner who pulled down had to go on paying it, ten years in Enkhuizen and fifteen in Hoorn. The materials often brought more than the house. Dealers bought houses to pull down. Hoorn claimed the rubble for the town and by the count of 1812 lost fewer; Enkhuizen seems to have left it to the owner and lost half.

**Where it goes.** In Enkhuizen the harbour quarters and the newest quarter, never filled, went first; in Haarlem the newest quarter too. By the decree of 1808 anybody could pull down a house that was a ruin or stood in a remote part of town; a sound one needed leave. In Leiden and Haarlem owners bought the house next door or its plot and made gardens, bleaching greens and stables of it.

**Mending follows the rent, and not only the wear.** A quarter of the rent is well shown for Amsterdam and written into French law. London's new blocks took a tenth, the colleges with all their costs a third. When rent falls below mending and tax the owner stops. In American cities every 100 dollars less rent a month goes with two more in a hundred *of the empty homes* given up for good.

**Crowding belongs to towns more than to centuries.** In the same year, 1911, it was 34 in 100 in Gateshead and 1 in Leicester. In Scotland as a whole it took fifty years to fall from 57 to 44. The Scottish worker of 1904 was less often poor than the English one, but 85 in 100 of them lived in three rooms or fewer, against 19 elsewhere.

**Rent takes most from the upper middle, not from the poorest.** In Amsterdam the share rose to the 90th household in a hundred and then fell. In Germany before 1914 it was flat for workers up to 2,500 marks and then fell; for officials it stayed near 19. In Berlin in 1868 it only fell. The poor save on rooms, not on the share.

**Small homes stay in the middle.** In London one-room homes grew dearer outward, and large ones much cheaper. The poor pay for nearness with space.

## Where the game asks the wrong question

1. **"How many years do the walls last?"** The owner pays each year for a hundredth of new walls, and at a hundred years the house is still worth only its ground (`replace`, `walls_last`). That is paying twice. Ask each year: was it mended, and is it worth mending? Material then decides how dear mending is, and how fast an unmended house falls.
2. **Nobody asks who mends houses.** `building` says that `towns` does and `towns` says that `building` does. The first reader found no payment in either, though the cost is reckoned. Row 4 of the roadmap may mend this; the first point above is meant for it.
3. **An owner in a shrinking town has no reason to pull down.** The game already gives the bricks to whoever clears a house. Let owners clear for the bricks when no tenant comes. That is what Enkhuizen's did, by the article itself. If the game has a tax on houses, whether it ends when the house does will decide how many go.
4. **One price for all rooms of a town**, less the way to the middle, cannot give homes of one room in the middle and of five outside.

## Not found

- How fast a house without a tenant loses its roof and falls. Only rules of thumb: 20 to 50 years for timber in a wet country. So `FALLS_AFTER`, 25 years, stays a guess, and a fair one. The check looked again and found no study.
- Life by material with other things equal. Every table counts what was pulled down, mostly for its ground and not for its state.
- Clark's rents and repairs for England from 1550, and Currie's loss of old houses: neither could be opened. A thesis on workers' houses from 1837 to 1914 (Kent, [460554](https://kar.kent.ac.uk/94438/1/460554.pdf)) has a chapter on what landlords earned; it did not load.
- Hours for a brick terrace before 1914, for a log cabin, a sod house or a block of the 1890s.
- Rooms a head before 1891 in England, before 1861 in Scotland, and at any time before 1900 elsewhere.
- Ground prices in any town before 1890 that we could open. Anything on empties, rents or crowding in Asia before 1900.
- What part of a shrinking town's empty houses comes back into use.

## Struck

- Finland, age when pulled down by material (timber 54, brick 50, concrete 40). The paper refused to open for both of us, and no summary gives it.
- Chicago, price of ground less for each km out (43, 35, 13). An extract that could not be found again. McMillen's own summary says that a simple curve does not fit there.
- Hoorn, 1,600 of 2,817 houses gone from 1732 to 1840, and with it "0.2 to 0.8 in 100 a year in Holland in the eighteenth century".
- Paris as a second witness for a quarter of the rent spent on mending.
- The best sod houses standing 120 years. Two more pit villages, in South Africa and Canada. Scottish workers having "little more than half the rooms". None was found where it was said to be.

## Who disagrees about what

- **How long a house lives.** Those who count what was pulled down say 30 to 80 years. Those who count the standing ones too say 130 (USA) or 129 (Denmark). Dividing the stock by its yearly loss gives 400 to 1,400 (Thomsen and Van der Flier, who warn against it). Only the last two kinds bear on the game, and between them they say: long, and not by age.
- **What mending costs.** A quarter of the rent (Amsterdam; the French law), a third with all costs but tax (Chambers and others), a tenth (London's council, for new blocks). I take a fifth to a quarter, which is 1.5 in 100 of the cost where rent is 7.
- **What a house brought.** Eichholtz and others give Paris 7.0; a writer of 1903 gives 4, one of 1906 6.4. Colleges got 5, manufacturing towns about 8. Good tenants and dear ground brought less, poor tenants more. I take 7 before costs.
- **Hoorn.** Kroon and Kapteijn's chronicle has 1,600 buildings gone from 1795 to 1816; the count of 1812 has only 250 fewer houses than 1798. Walda thinks the truth lies above the count. I would use the count and call it the least.
- **Leiden at its height.** Van Maanen and Noordam say 55,000; others say over 70,000. With 70,000 there were 7.5 people to a house.
- **Detroit in 2000.** 7.9 in 100 empty by one table, 10.2 by the other, both said to be from the census.
- **Why ground falls in price with distance.** The theory in `worth.rs` says the way to work. Ahlfeldt and Wendland doubt that the way alone explains Berlin; firms wanting to be near each other may do as much. The game has only the first.
- **Rent and class.** Schwabe's Berlin has the poor paying the largest share; Amsterdam of 1742 has the upper middle. Amsterdam's is joined from two lists and Schwabe's from tax returns, so neither settles it. The German budgets, kept by the families themselves, side with "flat, then falling", and I would aim there.
