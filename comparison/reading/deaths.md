# Deaths: what killed, whom, and what took it away

Read on 23 December 2026 and checked the same evening by a second reader, who opened the sources again. Rates are per 1,000 a year unless it says otherwise. "My sum" marks what one of us worked out from the table. The sizes recommended are judgements. Papers marked PubMed were reached through PubMed.

**What the check changed.** The figures nearly all stood. Four conclusions did not:

- The grown do feel the town. In Liverpool deaths at 45 to 55 were 3.2 times those of the healthiest country, so `GROWN_FEEL` of 0.2 was too low.
- The hospital that "saved one in eleven aged 56 to 65" was the one they were *born* near. It says nothing about care at that age.
- Small children did die less by 1900, though babies did not. The ideas of the 1860s come too early in the game, but they are not wrong altogether.
- Counted as deaths added, which is how the game reckons, hunger takes the old and babies first. `WEAK` need not be turned round, only made stronger for the old.

## What the game should take from it

**1. The town kills more children than the game says, and the open country fewer.** Today's numbers, put into the game's own formula, lose a farm family 204 babies of 1,000 born, a market town 264 and a city 309 (people half thin, two to a room, 10,000 and 40,000 to the square kilometre). England before 1750 lost under 100 in the remotest parishes, 209 to 270 in market towns of two or three thousand people, and London 300 to 450. I would set `CROWDING_KILLS` to 2.0 (between 1.5 and 3), `YOUNG_DIE` to 0.095 and `NEWBORN_DIE` to 0.033. That gives 103 in the best open country, 175 on the farm, 256 in the market town and 316 in the city.

Farr's table of the 1860s, which the first reading missed, agrees. Fitted to the game's formula, the extra danger to children over the healthiest districts was 1.4 times the danger there in the larger towns, 1.8 in the nine densest districts, 2.3 in Manchester and 3.1 in Liverpool (my sum). A `CROWDING_KILLS` of 2.0 gives a city 1.8. Some of Liverpool's is poverty, which the game counts already.

**2. The grown feel the town less than children, but not little.** `GROWN_FEEL` stands for thin food and crowding alike and should be two numbers. For crowding I would use 0.3, and raise `OLD_FEEL` from 0.3 to 0.4. Fitted to Farr's table, six groups of places outside London give 0.2 to 0.35 for the grown, and the four densest give 0.3 to 0.5 for the old. London gives 0.1 and 0.4. At 15 to 25 deaths were a sixth to two thirds above the country's, and in London no higher at all. At 45 to 65 the towns added half to three quarters of what they added to small children's. With these, lives are 47 years in the best open country, 37 on the farm, 28 in the market town and 23 in the city. Real lives were 49 years in England's healthiest districts (1849 to 1853), 21 among London's Quakers (1700 to 1749), and 18 to 22 in all London by Landers's reckoning.

**3. Water and drains take away over a third of the town's harm, not four fifths, and only together.** `CLEAN_SAVES` should be 0.35 to 0.4. Two ways lead there. In the towns round Boston, clean water and sewers together took 23 in 100 of all deaths under five (1880 to 1920). About six in ten of a town child's deaths in the game come from crowding, so that is nearly 40 in 100 of the town's part (my sum). And of the extra deaths in dense English districts in the 1860s, from the four groups of disease that could be compared, 36 in 100 came from bowel disease and typhoid. Near Boston each of the two alone did little. In England drains did nothing where there was no piped water, by a test on eleven towns that is not quite certain. `clean` should be water times drains, not their mean.

**4. Coal smoke did perhaps another third.** The one study that measures it gives industrial coal about a third of the towns' extra deaths in the 1850s. Lung disease made up 40 in 100 of the four groups above, but less of all extra deaths, so that is no second proof.

**5. Medicine has to work by age, and later than the game has it.** The table fits the game's three dangers (young, grown, old) to real deaths, so 1 is the best conditions of 1750 as the game has them. It holds everything together: food, water, care and ideas. Several years are taken where a single one would mislead. The fit sees ages 0, 10, 25, 45, 65 and 80, and nothing of ages 1 to 4.

| | young | grown | old | life at birth, by the fit |
|---|---|---|---|---|
| Sweden 1751 to 1770 | 1.62 | 1.23 | 1.18 | 35 |
| England and Wales 1841 to 1850 | 1.08 | 1.12 | 1.10 | 42 |
| 1896 to 1905 | 1.05 | 0.39 | 1.33 | 47 |
| 1928 to 1931 | 0.47 | 0.24 | 1.06 | 58 |
| United Kingdom 1950 | 0.21 | 0.04 | 0.89 | 67 |
| 1970 | 0.13 | 0.01 | 0.69 | 71 |
| 2000 | 0.04 | 0.00 | 0.47 | 78 |
| 2019 | 0.03 | 0.00 | 0.32 | 82 |
| the game's ideas up to 1998, alone | 0.16 | 0.39 | 0.49 | |

The old are right. The young need about 0.045 from the ideas, and the grown next to nothing (0.02 or so). `GROWN_DIE` is a floor under everybody, also under a child of ten, who today dies at a seventy-sixth of the rate of 1841. The ideas must be able to take nearly all of it.

**6. The remedies one by one.**

- *Inoculation* is missing, though page 13 names it. It killed 2 in 100, and natural smallpox 8 to 15. It worked where a whole village did it at once and kept the sick apart. Whether it did anything in the large towns is disputed.
- *Vaccination*: 0.9 for the young is too weak. Smallpox was 4 in 100 of all deaths in the villages of southern England, 8 in Sweden and in northern villages, and over 20 in Manchester, nearly all of them children under ten except in the south. I would use 0.8.
- *Clean water, germ theory and antiseptics* take a sixth off the young by 1867. English babies died as often about 1900 as in the 1840s. But deaths between one and five fell by over a third, from 206 to 130 of 1,000 in the large towns and from 96 to 62 in eight country places, mostly after 1870. So spread this over 1870 to 1900 and make it somewhat smaller, but do not take it out. Part of it was scarlet fever, which grew milder by itself.
- *Care of babies* about 1900 is missing (mother's milk, clean bottles, visiting nurses). From about 1900 to about 1930 babies' deaths fell by 57 in 100, before any drug. 0.6 is a guess: no source says how much of that such care did.
- *Safe milk*, 0.93: rules for clean milk did nothing that could be measured in 25 American cities. I would fold it into the care of babies.
- *Antiseptic surgery*: 0.99 for the grown and nothing for the young. Lister's own amputations went from 16 dead in 35 to 6 in 40, a handful of people, and he left out a year in which few had died without it.
- *Serum* is missing. In London's fever hospitals deaths of diphtheria fell from 29.6 to 20.8 in 100 within two years. About 0.97 for the young, a guess.
- *Sulfa*: 2 to 3 in 100 of all deaths. The game takes 7 or 8 off the young and the grown. Use 0.96 for both.
- *Penicillin and what followed*: 0.65 for the young is fair for the whole of 1942 to 1955. The grown need far more than 0.78, because the drugs against consumption belong here. Deaths at 25 halved from 1930 to 1950 and again by 1970.
- *Vaccines of childhood*: 0.8 is fair. Whooping cough, measles, scarlet fever and diphtheria made up 9 in 100 of the whole fall from 1901 to 1971, and much of that came before the vaccines.
- *Heart medicine*: about two fifths of the fall in heart deaths from 1981 to 2000 was treatment and nearly half was less smoking. Treatment came to some 29,000 deaths a year by 2000, about 5 in 100 of all (my sum, all deaths from memory). With strokes and the years before and after, 0.9 for the old. Let smoking do the rest.

**7. Hospitals and nurses.** `CARE_SAVES` of 0.25 is too much for most of the story. A good hospital between the wars saved about one in ten of the babies who would have died, and the health service of 1948 saved 8 to 17 in 100. For the grown we found nothing. I would let it grow from 0.02 to 0.10 with germ theory, and later to 0.2. `CARE_HOURS` of 12 looks right: the nurses of 1901 come to about 4 hours a head a year and those of 1931 to about 8 (my sum, at 2,000 hours each; they worked longer, and doctors come on top).

## Figures

Opened: S the source itself, A its abstract or summary, Q a work that quotes it, N not opened. The last column is the second reader's.

| What | Value | Range | Unit | When and where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| **The town** | | | | | | | |
| Babies dead in the first year, London | about 350 | 300 to 450 | of 1,000 born | middle of the 18th century; England about 180 | Davenport 2020, Econ. Hist. Review 73, section I, [DOI](https://doi.org/10.1111/ehr.12964), PMC7186836, PubMed: 300 to 400. Davenport, [paper on St Martin's](https://www.campop.geog.cam.ac.uk/people/davenport/davenport15.pdf): 340 to 450, from Landers | S | corrected (range) |
| The same, market towns of 2,000 to 3,000 people | 240 | 209 to 270 | of 1,000 born | 1675 to 1749, four English towns; remotest parishes under 100 | Davenport 2020, quoting Wrigley and others 1997, p. 270 | Q | checked; the middle is ours |
| The same, 15 large towns | 207 | 178 to 265 | of 1,000 born | 1838 to 1844, core districts; three farming districts 89 to 122 | the same, tables 1 and 2 | S | checked |
| Dead between first and fifth birthday, large towns | 206 | 157 to 301 | of 1,000 aged one | the same towns and years; three farming districts 74 to 86 | the same, tables 1 and 2 | S | checked |
| Both, fifty years later | babies 189, ages 1 to 4 130 | 160 to 223; 87 to 212 | of 1,000 | the same 15 towns, 1891 to 1900 | the same, table 2 | S | new |
| Life at birth, large towns | 34 | 28 to 37 | years | 1838 to 1844: Liverpool 28, Manchester 30, London 37 (1841-50); England and Wales 40. Core districts alone: seven towns 33, Liverpool 27 | Davenport 2021, Int. J. Paleopathology 34, table 1, [DOI](https://doi.org/10.1016/j.ijpp.2021.05.009), PMC7611108, PubMed; the core from Davenport 2020, table 3 | S | checked |
| Life at birth, healthy districts | 49.0 | | years | 63 English districts, 1849 to 1853 | Farr 1859, Phil. Trans. 149, [text](https://jimclifford.ca/philosophical-transactions-ocr-1665-1869/articles/jstor-108720/) | S | checked |
| Deaths by age there | under 5: 40; 25 to 35: 8.6; 45 to 55: 12.3; 65 to 75: 52 | | per 1,000 a year | the same | the same, table A | S | checked |
| Death rate made equal for age | 16.1 healthy, 21.2 England, 35.3 Liverpool | | per 1,000 a year | 1851 to 1860 | Lewis-Faning 1930, J. Hygiene, tables IV and V, [DOI](https://doi.org/10.1017/S0022172400010342) | S | checked |
| **More deaths than in the 53 healthiest districts, by age** | under 5: 117, 151, 196, 269; 15 to 20: 27, 42, 50, 52; 25 to 35: 20, 41, 66, 125; 35 to 45: 32, 62, 114, 172; 45 to 55: 46, 84, 149, 218; 55 to 65: 64, 77, 144, 184; 65 to 75: 38, 55, 93, 104 | London: 116, -3, 18, 51, 74, 71, 43 | in 100 more | 47 districts of larger towns, nine denser, Manchester, Liverpool; 1861 to 1870. Liverpool had typhus in those years | Farr 1885, Vital Statistics, p. 177, [text](https://archive.org/stream/vitalstatisticsm00farruoft/vitalstatisticsm00farruoft_djvu.txt) | S | new |
| Men's deaths by age, healthiest and Liverpool | 25 to 35: 8.2 and 20; 35 to 45: 10 and 30; 45 to 55: 13 and 44; 55 to 65: 24 and 71 | | per 1,000 a year | 1861 to 1870 | the same, p. 187 | S | new |
| All deaths against people to a square kilometre | 72: 19; 146: 22; 663: 25; 1,737: 28; 4,771: 32; 25,400: 39 | | per 1,000 a year | England and Wales, 1861 to 1870; whole districts, fields too | the same, p. 175, square miles turned into kilometres | S | new |
| Deaths by cause, under 1 person an acre and over 10 | bowels and typhoid 1.37 and 3.17; lungs 2.60 and 4.57; consumption 2.28 and 2.91; scarlet fever 0.70 and 1.25 | | per 1,000 a year | England and Wales without London, 1861 to 1870; not made equal for age | Hinde and Harris 2019, table 4, [text](https://strathprints.strath.ac.uk/67386/) | S | checked |
| The same, 1901 to 1910 | 0.37 and 1.01; 2.19 and 3.23; 1.00 and 1.44; 0.07 and 0.13 | | per 1,000 a year | the same places | the same | S | checked |
| Diarrhoea under five | 5.26 England, 1.96 healthy | | per 1,000 a year | 1851 to 1860, cholera and dysentery with it | Lewis-Faning, table XII | S | checked |
| Years of life won, by cause | 9.05 in all: consumption 2.25, bowels and typhus 1.56, scarlet fever 1.19, lungs 0.58, others 3.5 | | years | England and Wales, 1851-60 to 1901-10 | Hinde and Harris 2019, section 5 | S | checked |
| **Water, drains, smoke, rooms** | | | | | | | |
| Clean water and sewers together | under five 23, babies 20 | each alone: small | in 100 fewer deaths | Massachusetts towns without Boston, 1880 to 1920. A third of the whole fall under five, half of that of babies | Alsan and Goldin 2019, J. Political Economy 127, [DOI](https://doi.org/10.1086/700766), PMC6502471, PubMed; log points turned into shares | S | new |
| The fall that sewers and water explain | 17 | 13 to 39 | in 100 of the fall | 11 English towns, 1880 to 1909. 13 is sewers alone, 39 a method the authors call weak. Nothing sure for babies or diarrhoea by themselves | Aidt and others 2023, table 4, [DOI](https://doi.org/10.1111/ehr.13195), PMC10952366, PubMed | S | checked |
| What filtered water took from babies' deaths | 12 | 11 to 13; Cutler and Miller first had 35 | in 100 | 25 American cities, 1900 to 1940; all deaths 1 to 3, not certain; typhoid 36 to 41. Milk rules, sewage works, chlorine: nothing | Anderson, Charles and Rees 2018, tables 6, 7, 12, [text](https://docs.iza.org/dp11773.pdf) | S | checked |
| Town's extra deaths due to industrial coal | 33 | | in 100 | England and Wales, 1851 to 1860 | Beach and Hanlon 2018, Economic Journal 128, [abstract](https://ideas.repec.org/a/wly/econjl/v128y2018i615p2652-2675.html) | A | checked, abstract |
| Less soft coal in the home | winter deaths down 1.25, babies 3.27 | a lower bound | in 100 | United States, 1945 to 1960 | Barreca, Clay and Tarr 2014, [abstract](https://docs.iza.org/dp7987.pdf) | A | checked, abstract |
| Children under five in one room, beside four rooms | nearly 4 | all ages: nearly 2 | times | Dundee, 1880s | Carnelley and others 1887, in Murray, J. Hygiene, p. 199, [DOI](https://doi.org/10.1017/S0022172400009050) | Q | checked |
| Babies' deaths in one-room homes | 30, from 14 of the people | | in 100 | Glasgow, 1901 | Chalmers 1903, in the same | Q | checked |
| **Remedies** | | | | | | | |
| Smallpox in all deaths | Sweden 8.3; towns 8.4 south and 13.4 north; country 4.1 south and 7.9 north | London 6 to 10, Manchester over 20 | in 100 | Sweden 1774 to 1795; England 1650 to 1799; 7 and 10 towns | Davenport and others 2018, table 1, [DOI](https://doi.org/10.1016/j.socscimed.2018.04.019), PMC5958952, PubMed | S | checked |
| Smallpox in burials under ten | Manchester 24, later 31 to 34; London 14 | at 1 to 4 in Manchester a third, later over 40 | in 100 | before 1762 and 1772 to 1791; London 1752 to 1799 | Davenport and others 2016, table 4, [DOI](https://doi.org/10.1111/ehr.12112), PMC4737216, PubMed | S | corrected: London is half of Manchester |
| Deaths of the inoculated, and of natural smallpox | 2.1 (13 of 624) and 12.9 (2,848 of 22,151) | Boston 2.1 and 14.7; Swedish children 8 to 10 | in 100 ill | England, 1720s | Jurin 1726, in [James Lind Library](https://www.jameslindlibrary.org/articles/zabdiel-boylstons-evaluation-of-inoculation-against-smallpox/); Sweden: Schneider and Davenport 2026, [abstract](https://researchonline.lse.ac.uk/id/eprint/130496) | Q, A | checked |
| Deaths of diphtheria before and with serum | 29.6 and 20.8; under five 47.4 and 30.2 | the hospital that used least serum saw no fall | in 100 ill | London's fever hospitals, 1894 and 1896; two thirds had serum, the worse cases | Asylums Board report, in The Hospital, about 1897, PMC5252899, PubMed (no DOI) | Q | checked |
| Deaths after amputation, before and with antisepsis | 16 of 35, then 6 of 40 | arms, whole infirmary: 9 to 60 in 100, about 15 by 1895 | people | Glasgow, 1864 to 1870; 1865 left out, when the infirmary lost only 9 | Lister 1870 and Hamilton 1982, in [James Lind Library](https://www.jameslindlibrary.org/articles/statistics-and-the-british-controversy-about-the-effects-of-joseph-listers-system-of-antisepsis-for-surgery-1867-1890/) | Q | checked |
| Twice as many trained midwives | 20 to 40 fewer | | in 100 mothers' deaths | Sweden, 1830 to 1894 | Lorentzon and Pettersson-Lidbom 2021, [abstract](https://ideas.repec.org/a/oup/jeurec/v19y2021i4p2052-2084..html) | A | checked, abstract |
| Mothers dead in childbed | 12, then 5 | 17 about 1650; perhaps twice the count after 1850 | per 1,000 births | England before 1800, and in the 19th century to about 1935 | Cambridge Group, [page of 2024](https://www.campop.geog.cam.ac.uk/blog/2024/09/19/childbirth-in-the-past/) | S | corrected: another source |
| ~~The same: 10.5, 7.5, 5.0~~ | | | | England 1700-50, 1750-1800, 1800-50 | article of 2006, PMC1633559, which would not open; a correction to it came out in 2025, which would not open either | N | struck |
| What sulfa took away | all deaths 2 to 3; mothers 24 to 36; pneumonia 17 to 32; scarlet fever 52 to 65 | life 0.4 to 0.7 years longer | in 100 | United States, 1937 to 1943 | Jayachandran and others 2010, [abstract](https://econpapers.repec.org/RePEc:aea:aejapp:v:2:y:2010:i:2:p:118-46) | A | checked, abstract |
| What penicillin took from the causes it cures | 46 to 58 | | in 100 | Italy, 1947 to 1955 beside 1924 to 1946; a mean over causes | Alsan and others 2019, tables 1 and 2, [text](https://escholarship.org/content/qt3z48m9h3/qt3z48m9h3.pdf); the lower figure from their reckoning in logarithms | S | corrected |
| Deaths ended by the older vaccines | 99 or more | | in 100 | United States, before the vaccines to 2004; what fell earlier is not taken out | Roush and Murphy 2007, [DOI](https://doi.org/10.1001/jama.298.18.2155), PubMed | A | checked, abstract |
| Share of the fall in deaths | 1901-71: infections 67; 1971-2007: heart 45, strokes 16, infections 20 | | in 100 | England and Wales | Baillie and Hawe 2012, tables 1 to 5, [text](https://ohe.org/publications/causes-death-study-century-change-england-and-wales/attachment-374-causes-of-death-baillie-2012) | S | checked |
| Fall in heart deaths, and its causes | men 62, women 45; treatment 42 of it, smoking 48 | 68,230 fewer deaths in 2000 | in 100 | England and Wales, 1981 to 2000, ages 25 to 84 | Unal and others 2004, [DOI](https://doi.org/10.1161/01.CIR.0000118498.35499.B2), PubMed | A | checked, abstract |
| What smoking takes | 10 years; dead between 35 and 69: 43 against 15 | born 1900-09: 42 against 24 | years; in 100 | British doctors, men born in the 1920s for the second | Doll and others 2004, [DOI](https://doi.org/10.1136/bmj.38142.554479.AE), PubMed | A | checked, abstract |
| All deaths due to smoking | men 19, women 14 | | in 100 | England and Wales, 2009, and 2008, the women's highest | Stoeldraijer and others 2015, [DOI](https://doi.org/10.1111/add.12775), PubMed | A | new, abstract |
| **Care** | | | | | | | |
| A modern hospital near | babies 10 fewer | 8 to 11; white 7, black 16 | in 100 deaths | North Carolina, 1922 to 1942 | Hollingsworth and others 2022, table 1, [text](https://docs.iza.org/dp15719.pdf) | S | checked |
| Deaths at 56 to 65 of those *born* near one | 9 fewer | 6 to 11 | in 100 deaths | born 1932 to 1942, died 1988 to 2007 | the same, table 5 | S | corrected: a gift of infancy, not of care at 60 |
| The National Health Service | babies 17 fewer | 8 to 17; 24 over a longer time | in 100 deaths | England and Wales, 1948 | Martin-Bassols and others 2026, [text](https://docs.iza.org/dp18395.pdf) | S | checked |
| Hospital beds | 3.2, 5.4, 6.1; 8.3, 7.1 | without poor-law and council beds 0.7, 1.1, 2.1 | per 1,000 people | England and Wales 1861, 1914, 1938; England 1975, 1984 | beds: Doyle 2014, [chapter page](https://cambridge.org/core/product/identifier/CBO9781781440582A010/type/BOOK_PART), my division, people from memory; [Hansard 1985](https://api.parliament.uk/historic-hansard/written-answers/1985/nov/25/hospital-statistics); the range Cherry, from Pinker, [text](https://files.ehs.org.uk/wp-content/uploads/2020/07/29061006/Cherry26b.pdf), 1861, 1911, 1939 | A | checked |
| Nurses | 2.1, 3.2, 3.8; qualified in hospitals 3.0, 4.0 | 1901 with workhouses and learners 2.3 | per 1,000 people | England and Wales 1901, 1921, 1931; England 1975, 1984 | censuses in [Wikipedia](https://en.wikipedia.org/wiki/History_of_nursing_in_the_United_Kingdom) (1901 from Abel-Smith 1960; the others without a source), my division; Hansard 1985 | Q | checked |
| **Work** | | | | | | | |
| Killed at work, all trades | 0.26, 0.16, 0.03, 0.005 | seamen 1 in 73 a year, 1875 to 1883 | per 1,000 workers a year | Britain 1900, 1920s, 1970s, since 2010 | Roberts and others 2021, [DOI](https://doi.org/10.1093/occmed/kqab108), PMC8486268, PubMed | S | checked |
| Killed in coal mines | 1.61; 1.30, 1.15, 1.05, 1.12 | 0.66 to 1.69 | per 1,000 workers a year | Britain 1890-94; 1904-08, 1913-22, 1923-32, 1933-41 | Hansard [1926](https://api.parliament.uk/historic-hansard/commons/1926/jun/30/accidents-in-mines), [1942](https://api.parliament.uk/historic-hansard/written-answers/1942/jan/21/accidents); the first from Aldrich, [EH.net](https://eh.net/encyclopedia/history-of-workplace-safety-in-the-united-states-1880-1970-2/) | S | checked, two added |
| **Hunger and fever** | | | | | | | |
| More children's deaths when food is a tenth dearer | 11 | 3 to 20 | in 100, ages 1 to 15 | Italy 11, Orkney 20; pay a tenth lower: Sweden 4, Belgium 3; 18th and 19th centuries | article on Orkney 2017, [DOI](https://doi.org/10.1080/00324728.2017.1346196), PMC5663246, PubMed | S for Orkney, Q for the rest | checked |
| What killed in the Irish famine | hunger itself 3 to 9; bowels 21 to 28; fever 28 to 31; cholera 6 to 8 | | in 100 extra deaths | 1846 to 1850 | Mokyr and Ó Gráda 1999, table 5, [text](https://faculty.wcas.northwestern.edu/jmokyr/mogbeag.pdf) | S | checked; its rows have shifted, but the sums come to 100 |
| Sweden's hungry year, by age | babies 1.1; ten 4.3; twenty-five 2.3; forty-five 2.3; sixty-five 2.2; eighty 1.8 | deaths added: 29, 19, 12, 23, 56, 109 per 1,000 | times the mean of 1766 to 1770 | 1773 | [Our World in Data](https://ourworldindata.org/grapher/annual-death-rates-in-different-age-groups), from the Human Mortality Database, my division | Q | corrected: 1771, used before, was a bad year itself |
| Dead of cholera | 53,293 | about 1.5 per 1,000 a year | people | England and Wales, 1848 and 1849 | Creighton 1894, in Davenport and others 2019, table 2, [DOI](https://doi.org/10.1080/1081602X.2018.1525755), PMC6582458, PubMed | Q | checked |
| **All deaths by age** | | | | | | | |
| Deaths at 0, 10, 25, 45, 65, 80 | 153, 5.3, 9.8, 14.5, 44, 130 | mean of 1841-50: 168, 5.2, 9.9, 14.6, 44, 135 | per 1,000 a year | England and Wales 1841 | the same as for 1773 | Q | checked |
| the same | 169, 2.3, 5.2, 14.1, 51, 157 | mean of 1896-1905: 162, 2.2, 4.7, 12.5, 45, 143 | | 1900 | the same | Q | checked; the mean is better |
| the same | 63, 1.6, 3.1, 6.9, 34, 124 | mean of 1928-31: 69, 1.5, 3.1, 7.2, 36, 135 | | 1930 | the same | Q | checked; the mean is better |
| the same | 31, 0.45, 1.5, 4.4, 29, 119 | | | United Kingdom 1950 | the same | Q | checked |
| the same | 19, 0.32, 0.69, 3.5, 26, 98 | | | 1970 | the same | Q | checked |
| the same | 5.6, 0.13, 0.64, 2.0, 14.6, 72 | | | 2000 | the same | Q | checked |
| the same | 3.9, 0.07, 0.42, 1.9, 9.9, 46 | | | 2019 | the same | Q | checked |
| the same | 227, 5.6, 8.5, 17.6, 48, 128 | mean of 1751-70: 254, 6.2, 9.3, 18.2, 48, 136 | | Sweden 1751 | the same | Q | checked; the mean is better |
| the same | 107, 4.1, 6.9, 8.5, 30, 132 | 1850: 165, 5.0, 7.0, 14.5, 46, 164 | | Sweden 1900 | the same | Q | checked |
| **Elsewhere** | | | | | | | |
| Babies dead elsewhere | Munich 400, Berlin 304, Stockholm 268, Paris 190, Oslo 170 | Sweden 136, Norway 110, France 188, Germany 233 | of 1,000 born | about 1865 (Berlin 1875 to 1880) | Davenport 2021, table 2 | Q | checked |
| Life at birth elsewhere | India 23.5, Brazil 29, Russia 30.5, Japan 38.6 | India 23.1 in 1911, 41 in 1950; China 32 in 1930 | years | 1900 or 1901 | [Our World in Data](https://ourworldindata.org/grapher/life-expectancy) | Q | checked |

The rates at age 0 are deaths over the babies alive, not over those born. 227 there is about 196 of 1,000 born, and 153 about 138 (my sum). Do not set them beside the rows "of 1,000 born".

## Shapes and causes

**Babies and small children answer the town differently.** A little crowding already does babies most of its harm: a market town of 2,500 was as deadly as Liverpool a century later. Between one and five the danger goes on rising in a straight line up to the densest districts. The game bends both by the same `CROWDED` of 12,000. Babies would fit about 4,000 (the first reader's judgement), and small children something near a straight line. The curves are drawn for whole districts with their fields.

**The town spares the young grown and wears down the middle-aged.** At 15 to 25 London was healthier than the healthiest country, since those who came were strong and the sick went home to die. From 35 on the town's harm grows again and is greatest between 45 and 65. It dies away after 75.

**The younger, the more was taken away.** From 1841 to 2019 the danger of death fell to a 39th for babies, a 76th at ten, a 23rd at twenty-five, a 7th or 8th at forty-five and about a third at eighty.

**It came in waves.** Children from one to about twenty and the young grown came first, from about 1870. Babies and the middle-aged came after 1900, and the very old mostly after 1950. The old of 1900 died no less than those of the 1840s.

**Town and country improved side by side.** From the 1860s to 1901-10 typhoid and typhus fell by nine tenths in both, and consumption by about half in both. Whatever did it was more than each town's own pipes. Liverpool alone lagged: made equal for age, its death rate stood still from 1851 to 1900.

**England's halt was not a law.** In Sweden babies' deaths fell by a third from 1850 to 1900.

**What babies are fed on matters as much as the town.** Munich lost 400 of 1,000, Oslo 170. Davenport lays much of such differences to how many were nursed at the breast.

**Hunger kills through sickness.** About half of the Irish dead died of what hunger does to a body, bowel disease and consumption counted in, and the rest of fever, cholera and other things that hunger and wandering spread. In Sweden in 1773 deaths at ten were four times the usual, and of babies hardly more than usual, because babies die so often anyway. In deaths *added*, the old lost most, then babies, then the rest. The game adds hunger's deaths, so that is the reckoning to use.

**Rooms may matter as much as streets.** One-room homes lost several times as many small children, but part of that is poverty, which the game counts already. `ROOM_CROWDS` can stay at 0.5, since the new `CROWDING_KILLS` nearly doubles it.

**Cholera did not spare young adults.** In 1849 deaths in England were 34 in 100 above the years on either side at ten, 26 at twenty-five, 30 at forty-five, and only 7 among babies (my sum). `FEVER_KILLS` is right to strike every age.

## Where the game asks the wrong question

1. **Tobacco only ever saves lives.** `tobacco_and_lungs` lowers deaths, but smoking never raised them. Deaths have to climb, some thirty years (from memory) after people start to smoke, to a fifth of all men's deaths and more.
2. **Smoke is nowhere in the deaths.** It should follow the coal burnt on the town's ground.
3. **`GROWN_DIE` is one floor for all ages.** Most of it was consumption and fevers, which can be taken away. Accidents are a small rest.
4. **Hunger does not breed fever.** `FEVERS` asks about crowding and dirt only. A hungry town should catch fever sooner. `WEAK` of 2 is right for the smallest, who lost 2.4 times as many as people of twenty-five in 1773. For the old it is too little: 4.5 times at sixty-five, 9 at eighty.
5. **Care saves the same quarter in 1750 and in 2020.** It should be hours times what the doctor knows.
6. **Newcomers.** Town fevers killed country people who had never met them: a fifth of London's smallpox dead were young adults until about 1770. In Manchester they were under one in twenty, because smallpox was everywhere in the north. The game's immunity belongs to the town, not to who has just arrived.
7. **Childbirth is not in it.** About 1 birth in 80 killed the mother before 1800, and a tenth of all wives' deaths between 15 and 49 were of that. It is small in the sum but the reason for midwives.
8. **Work kills in a few trades.** For all workers together accidents were 2 to 5 in 100 of deaths at working age in 1900. For miners they added a tenth to a quarter, and for sailors far more: 1 in 73 a year about 1880.

## What could not be found

- Deaths by age inside English towns before 1838, except for babies and Quakers.
- The Registrar General's tables of deaths by trade, which would not open.
- Deaths against density on built ground. Farr's, Woods's and Brownlee's districts all hold fields too.
- Loudon's tables of mothers' deaths, and the share of all British deaths due to smoking before 2008. Oxford's tables by year did not answer.
- Beds and nurses to people from one good source before 1949.
- Deaths in coal mines per 1,000 before 1890.
- Town and country apart in India, China or Japan.
- What a hospital or a nurse did for grown people before 1950.
- What newborn wards did by themselves, and what visiting nurses and mother's milk did about 1900.
- How much of all deaths penicillin took. The paper's figure is a mean over causes.

Farr's paper and his book were read by machine from scans, through a tool that picks out rows. His table by age was fetched three times and gave the same figures; a table on the next page, which should say the same, had slipped columns and was not used. Long papers were read from the copy that the fetching tool keeps by itself. None was put into the project.

## Who disagrees about what

- **Did English towns grow deadlier about 1830 to 1850?** Szreter and Mooney say much deadlier, 29 to 30 years of life in the large towns. Davenport, with more towns and years, has 33 and finds only a rise among small children everywhere, which she lays to scarlet fever. Woods stood between them. I take Davenport's: the other rests on one city's bills and one year of Liverpool.
- **Do the grown feel the town?** Woods, quoted by Davenport, finds deaths at 25 to 64 fairly indifferent to density over all districts of the 1860s. Farr's table for the same years shows them doubled and trebled in Manchester and Liverpool and raised by a third to a half in other large towns. Both can be true, since most districts were country. I take Farr for towns. Davenport adds that the healthy came to town and the sick went home, which hides some of the harm at 15 to 35.
- **How much did clean water do?** Cutler and Miller gave it nearly half of the fall in 13 American cities. Anderson, Charles and Rees found mistakes in the counts and a third of that effect on babies. Cutler and Miller (comment, [text](https://ngmiller.people.stanford.edu/sites/g/files/sbiybj24836/files/media/file/cutler_miller_ssrn_comment.pdf)) grant the mistakes for babies and hold to 38 in 100 for all deaths. The others answer that this hangs on how the people were counted between censuses. Alsan and Goldin find much, but only with sewers; Aidt, Davenport and Gray find sewers and little water; Chapman, whom they quote, finds up to 60 in 100 of England's fall. I take Alsan and Goldin for children, and little for the grown.
- **How deadly was smallpox?** The usual figure is 20 to 30 in 100 of the sick. Jurin counted 13. Schneider and Davenport have 8 to 10 where it was a children's disease, and 43 to 55 in Iceland, where grown and children fell ill together and nobody was left to nurse. I would use 10, and let it kill more where nobody has had it.
- **Did inoculation save the towns?** Razzell says so. Davenport and her colleagues find no sign of it in Manchester or London before vaccination, though London's Quakers may be an exception. I take hers for towns, and both agree on the southern villages.
- **When was smallpox 8.3 in 100 of Sweden's deaths?** One paper of Davenport's has 1774 to 1795, another 1796 to 1801, and 13 to 14 before, with measles in it. The size stands.
- **Lister.** Hamilton thinks he chose his years. Nobody doubts that amputations grew safer; by how much antisepsis did it is not known.
