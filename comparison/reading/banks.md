# Banks: what is known, for `crates/banks`

Read on 23 December 2026, and checked against the sources the same day by a second reader. All numbers named here are in [`given.rs`](../../crates/banks/src/given.rs). Papers were opened through a text reader and searched for figures, not read from end to end. "Sum" marks our own arithmetic on a source's figures; every sum was worked again.

## What the game should take from it

**Change these.**

| Number | Now | Take | Why |
|---|---|---|---|
| `HASTE_PLANT` | 0.35 | **0.55**, for what is *lent* only | Plant broken up brings 35 in a hundred of its book value: carriers and power 50 to 60, factories 25 to 45. Mills and power works borrowed 40 to 50. Split it first (see "one number for two things"), or every failure will cost the lenders too much |
| `HASTE_GROUND` | 0.25 | **0.40** (0.33 to 0.50) | Half to two thirds of an estate in Prussia, half in America, two thirds at most for English trustees |
| `GROUND_AT` | 0.045 | **0.037** | English land returned 3.9 in the 1750s, 3.5 on average from 1750 to 1839 |
| `KEEP_UP` for toll roads | 0.25 | **0.60** | *(New.)* Running and mending took 62 to 85 in a hundred of what turnpikes took in from 1820 to 1845; mending alone 55 in 1834 |
| `HASTE_GOODS` | 0.3 | **0.4** | *(New.)* Stock of wholesalers brought 55, of grocers 72, of textile works 52. Held loosely: our own day |
| `LOSES_VENTURE` | 0.02 | **0.01** | Lenders wrote off 0.5 to 1.1 in a hundred a year in ordinary times, 1.5 to 2.7 in the worst. These are whole loan books; loans on new works alone may lose more, so this one is held loosely |

**Leave these.**

- `TAX_YEARS`, 4. *(Corrected: the page said 6.)* The 8 and 9 years of rates that English towns owed count gas, water, trams and power, which paid for themselves: 47 in a hundred of the debt in 1908. The rest came to 4.1 years of rates in 1908, and to 2.4 in 1937 with housing left out too. `worth::taxes` counts rates alone, so 4 is right.
- `SAVERS_ASK`, 0.03. *(Corrected: the page said 0.025.)* Savings banks paid 3 to 4 before 1861, the Post Office 2.5 after, London bankers nothing on current accounts. Three lies in the middle, and nothing read is good enough to move it.
- `SENDING`, 0.01. *(Corrected: the page said 0.02.)* The gap between Kansas and New England lies across some 2,000 km and holds danger as well as distance. The game's towns are a few days apart. English regions had one market by about 1800 (Buchinsky and Polak, abstract only).
- `KEEP_UP` for houses, 0.25, **together with** `GROUND_AT` 0.037. Repairs really took 43 in a hundred of house rents, but buyers of houses were content with 2.9 after repairs. The two mistakes cancel: 0.75 / 0.037 is 20 years of rent, and houses sold for 19 to 20. Change both (0.43 and 0.03 for houses) or neither.
- `UNREST`, 2 in a hundred a week. It makes 14 a year; Hoare's reserve and its reckoned danger of running dry imply 12 to 16 (sum, a bell curve assumed).
- `LOSES_SAFE`, 0.4 in a hundred. It lies between London bankers who lent on pledges (about 0.2, sum) and those who bought bills (0.6).
- `HASTE_HOUSES`, 0.3. Foreclosed houses in Massachusetts sold 27 below others.
- `AT_RISK_SAFE`, 0.1, as a country bank's share, but see the first shape below.
- `LEARNS_YEARS`, 10 (since 24 December 2026 `judging::REMEMBERS`, and not for bankers alone). *(Reason corrected.)* From 1800 to 1866 a crisis came about every ten years, so a banker with ten years of books has mostly seen one. Then came seventy years without. That long quiet is what makes a banker forget.

**How often a bank should fail.** Two in a hundred a year in England from 1790 to 1826, 0.8 in America from 1863 to 1934. With 15 banks that is one in three to eight years, and in a panic one or two at once.

**Three rules matter more than any number:** owners who answer with more than they put in, a door that shuts when a bank fails, and a law that caps interest. They are under "the wrong question".

## Figures

Opened: **S** the source itself, **Q** another work that quotes it, **A** an abstract or a search result only.

| What | Value | Range | Unit | When, where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| Bank's own money, 17 rich countries | about 30, falling to under 10 | 5 to 10 in past decades; lowest single years 1.6 to 5.7 | % of all it has | 1870 to 2013 | Jordà and others 2017, pp. 7-9, [FRBSF 2017-06](https://www.frbsf.org/wp-content/uploads/wp2017-06.pdf) | S | checked |
| The same, national banks | 35.1 / 30.0 / 19.3 / 12.9 | 12 to 35 | % | USA, 1863-70 / 1881-90 / 1901-10 / 1921-30 | Amrein 2025, table 2.4, [Cambridge](https://www.cambridge.org/core/product/2534839397B584E9B23324774BC135F5/core-reader) | S | checked |
| The same | 16.6 / 11.2 / 6.7 / 2.7 / 5.1 | 3 to 17 | % | UK, 1880s / 1900s / 1920s / 1950s / 1990s | the same, table 2.2; the 1970s only the largest banks | S | checked |
| The same | 44 / 21 / 13 / 7.6 / 5.9 | 6 to 44 | % | Switzerland, 1840s / 1870s / 1900s / 1950s / 1990s | the same, table 2.3; note-issuing banks only before 1911 | S | checked |
| What owners could still be called on for, beside that | UK 36 / 23 / 9; USA 30 / 21 / 11 / 6 | | % of all the bank has | UK 1880s / 1900s / 1920s; USA 1860s / 1880s / 1900s / 1920s | the same tables | S | checked, new |
| The same, ordinary banks | 39.5 | spread 19 | %, each bank counted once | Japan, 1,364 banks, 1926 | MPRA 2768, table 4, [Munich](https://mpra.ub.uni-muenchen.de/2768/1/MPRA_paper_2768.pdf); how the ratio is made up was not looked at | S | checked, new |
| The same, country banks | kept above about 10, profits held back until 15 | Derby 15, Hull 11 to 20, Nottingham 22 | % of what it has, own notes taken off | Smith banks, England, about 1797 to 1818 | Gent, thesis, pp. 210-211, [LSE](https://researchonline.lse.ac.uk/id/eprint/134399/1/Gent_abundance_and_scarcity.pdf) | S | corrected (range) |
| A usual country bank's own money | 10,000 or less | all it had mostly under 100,000 | pounds | England, about 1800 | Gent, p. 256, from Pressnell | Q | checked |
| Metal coin in a country bank | about 1 | 0.1 to 1.5 | % of all it has or owes | England, 1797 to 1832 | Gent, pp. 22, 212-214, 244 | S | checked |
| All ready money, with what lay in London | Lincoln 11.1, later 12.9; Derby 16.4, later 22.2 | 11 to 22 | % | England, 1797 to 1821, then to about 1835 | Gent, pp. 213-214 | S | checked |
| Ready money, London private banks | 25 to 35; bill-brokers' banks 15 to 25 | single banks 16 to 46 | % of all it has | London, 1774 to 1797 | Gent, pp. 106, 124-129 | S | corrected (range) |
| Ready money, Hoare's | 19.6 before 1720, 33.8 after | a pound to 3.3 of deposits, then to 2.5 | % of all it has | London, 1702 to 1742 | Temin and Voth 2006, pp. 160, 166, [UPF](https://econ-papers.upf.edu/papers/1263.pdf) | S | checked |
| Coin against deposits, country districts | 12, falling to 8 | 16.1 in 1879, 5.7 in 1915 | % | USA, 1875 to 1914 | NBER series, [FRED](https://fred.stlouisfed.org/data/M14053USM156NNBR) | S | corrected |
| Cash and money at call against deposits | London 26.8 / 27.4 / 29.5; others 18.3 / 18.6 / 20.7 | | % | English joint-stock banks, 1890 / 1900 / 1908 | National Monetary Commission, tables 4 and 5, [FRASER](https://fraser.stlouisfed.org/title/statistics-great-britain-germany-france-1867-1909-658/fulltext) | S | checked |
| Loans against deposits | over 100 / near 50 / 75 / over 100 | | % | 17 countries, 1870 / 1945 / early 1950s / 2007 | Jordà and others 2017, pp. 13-14 | S | checked |
| Loans written off, bills | 0.87 and 0.79; 0.49 without one bad firm | | % a year | Bristol Old Bank, 1783-91 and 1801-06 | Gent, pp. 233-234 | S | checked |
| Loans written off, London banks that bought bills | 0.6 | those that lent on pledges about 0.2 (sum) | % a year | about 1777 to 1797 | Gent, pp. 147, 143 | S | corrected: the page had it for all private banks |
| Gross losses, national banks | 1.14 in the 1890s, 0.94 in 1922-31 | 0.5 to 1.65 (1931) | % a year of loans and securities | USA, 1890 to 1931 | Banking Profits, p. 84, [FRASER](https://fraser.stlouisfed.org/title/banking-profits-1890-1931-799/fulltext); the scan of 1.14 is damaged | S | checked |
| The same, country banks of the middle states | 0.60, then 1.52 | | % a year | USA, 1911-20 and 1921-31 | the same, p. 89 | S | checked, new |
| Net losses, small and large banks | 1.66 small, 0.66 large in the middle states; 1.69 falling step by step to 0.53 in the whole country | ten sizes | % a year | USA, 1926 to 1930 | the same, p. 101 and table 12 | S | checked, table 12 new |
| Charged off, all loans | 0.86 | 0.24 (2021) to 2.67 (2010) | % a year | USA, 1985 to 2025 | Federal Reserve, [table](https://www.federalreserve.gov/releases/chargeoff/chgallsa.htm); sum | S | corrected: the low was given as 0.49 |
| The same: firms / homes / farmland | 0.76 / 0.36 / 0.09 | worst 2.30 / 2.33 / 0.43 | % a year | USA, from 1985, the last two from 1991 | the same. Means of homes and farmland not worked again | S | checked |
| Bankers made bankrupt | middle year 6, mean 9.4 | 0 to 37; 26 in 1793 and 1810, 17 in 1812, 92 in 1814-16 | bankers a year | England, 1790 to 1821, 302 in all | Edward Smith's list in Nicholls 1822, [copied here](https://bankruptcyandinsolvency.blogspot.com/2011/05/insolvency-statistics-past-and-present.html) | Q | corrected |
| Country banks at work | 12 / 119 / 280 / 707 | Gent: 276 about 1795, 740 in 1810, under 400 by 1850 | banks | outside London, 1750 / 1784 / 1793 / 1812 | Hodgson 2021, [Cambridge](https://www.cambridge.org/core/product/422EF61BFB7D0E952845F488FA13E350/core-reader); Gent, p. 302 | Q | checked |
| Failed in a panic | 26 of 280 in 1793; 63 of 470 in 1825-26 | 9 to 13; with branches that vanished 17 | % of banks | England | sum on the two above and Olmstead-Rumsey 2019, pp. 14, 20, 37, [draft](https://github.com/jmo438/webfiles2/blob/master/panic_1825v7.pdf) | Q | checked |
| The same | 45 of 1,420 | 30 by another count | banks | Japan, spring 1927 | [Sawada and Okazaki](https://users.nber.org/~confer/2003/jpmf03/sawada.pdf); MPRA 2768 | S | checked, new |
| Failed in an ordinary run of years | 0.8 a year | 2.5 in three years; 19 in all | % of national banks | USA, 1863 to 1934 | Correia, Luck and Verner, sections 3 and 4 (below); sum | S | checked, new |
| Closed for good or bad reasons | 225, 236 or 268 | at least one in three of the banks of 1810; 2 to 2.5 a year (sum) | banks; % | England, 1810 to 1826 | Gent, p. 304 | Q | corrected (the rate) |
| Paid in the end to creditors of failed banks | 85 | one banker's word | % | England, banks failed in 1825 | Olmstead-Rumsey, p. 26, from Pease 1848 | Q | checked |
| Bankrupt banks that paid again by 1828 | 23 of 63 | 31 more still trying | banks | England | the same, p. 20, from Pressnell | Q | checked |
| Branches that failed | 19 if the London agent stood, 31 if he fell | | % | England, 1825 to 1827 | the same, p. 19, table 5 | S | checked |
| Depositors' loss in failed banks | 34; none at all in 19 of 100 failures | 27 / 47 / 39 / 18 by period | % of deposits | US national banks, 1863 to 1934 | Correia, Luck and Verner, table B.18, [NY Fed 1117](https://www.newyorkfed.org/medialibrary/media/research/staff_reports/sr1117.pdf) | S | checked |
| What a failed bank's property brought | 52 | 45 before 1914, 65 in 1933-34; under half in 43 of 100 failures | % of book value | the same | the same, p. 43, table 4 | S | checked |
| Time to wind one up | 6 | 4 to 7; over 8 in one of nine | years | USA, 1863 to 1941 | the same, table B.21 | S | checked |
| Paid to depositors in the first year | 35 | | % of deposits | USA, 1920 to 1939 | the same, section 8 | S | checked, new row |
| Deposits gone just before failure | 14 | 21 in 1929-33; over 20 in a quarter of failures; in a fifth they had grown | % | USA, 1880 to 1934 | the same, table 2 | S | checked |
| Loss spread over all deposits | 0.33; 0.08 without crisis years | 0.10 (1928) to 2.15 (1933) | % a year | USA, 1865 to 1934; the range 1921-33 | FDIC, [Brief History](https://www.fdic.gov/bank/historical/brief/brhist.pdf) | S | checked |
| Accounts closed in a run | 6 to 7 in 19 days; 12 in a month | money gone 5 and 10 | % of accounts | Emigrant Savings Bank, New York, 1854 and 1857 | Ó Gráda and White 2003, pp. 219-227, [UCD](https://researchrepository.ucd.ie/rest/bitstreams/1208/retrieve) | S | checked |
| Depositors who ran in three days | 2.9 of current, 5.4 of fixed accounts | | % | a sound bank in Gujarat, March 2001 | Iyer and Puri 2008, table 1B, [FDIC](https://www.fdic.gov/analysis/cfr/working-papers/2008/2008-11.pdf) | S | checked |
| Deposits gone in a modern run | 30 in ten days; 25 in one | 4 to 57 | % | Continental Illinois 1984; Silicon Valley Bank 2023 | Rose 2023, [St. Louis Fed](https://www.stlouisfed.org/on-the-economy/2023/may/understanding-the-speed-and-size-of-bank-runs-in-historical-comparison) | S | checked |
| Deposits a bank must be ready to lose in 30 bad days | 5 insured, 10 others | from 3 | % | world, today | [Basel rules](https://www.bis.org/committees/bcbs/basel-framework/81471/chapter-no-footnotes.pdf), LCR40.7, 40.12, 40.13 | S | checked |
| Plant sold off | 35 | half of trades 26 to 44; carriers 49 to 62, power 50, stone and metal 43, food 37, chemicals 24, fitted-out shops 4 to 20 | % of book value | USA, 2000 to 2018 | Kermani and Ma 2023, tables II and III, [NSF copy](https://par.nsf.gov/servlets/purl/10437710) | S | checked |
| Goods sold off | 45 | wholesale 55, grocers 72, clothes shops 74, cars 88, textiles 52, food works 42, metal 64, restaurants 15 | % of book value | the same | the same | S | checked, wholesale new |
| A whole firm sold off | 51 (middle), 56 (mean) | half of firms 32 to 74 | % of its worth while running | the same | the same, table III | S | checked |
| Got back on bank loans that failed | 81 | 60 where the firm had only bank loans | % | USA, 1987 to 2008 | Moody's, in [CFO](https://www.cfo.com/news/defaulted-bank-loans-face-lower-recovery-rate/671465/) | Q | checked |
| Foreclosed house, below others | 27 | 3 to 7 after a death or a bankruptcy | % | Massachusetts, 1987 to 2009 | Campbell, Giglio and Pathak 2011; the draft of 2009 said 28 | A | checked in the abstract |
| Lent on estates | 50 to 67 at most; owed on average 53 | 37 in Silesia 1770 (sum); 15 in 100 owed over 100 | % of worth | Prussia; the average Kur- and Neumark, 1771 | Wandschneider, sections 2 to 4, [draft](https://conference.nber.org/conf_papers/f58554/f58554.pdf) | S | checked |
| Lent on land and houses by trustees | two thirds at most | | of a surveyor's value | England, law of 1925 | [Trustee Act, section 8](https://www.legislation.gov.uk/ukpga/Geo5/15-16/19/section/8/1991-02-01); the same rule in 1893 is from memory | S | checked, new |
| Lent on farms | 50 of the land and 20 of the buildings | 75 on state loans from 1933 | % | USA, federal land banks | Rose 2013, [FEDS 2013-33](https://www.federalreserve.gov/pubs/feds/2013/201333/index.html) | S | checked |
| Lent on homes | 80 to 87; in the 1930s 89 to 91 by three large societies, 75 and 82 by two small ones | | % of the home's worth, medians | English building societies, 1880-1913 and 1930-39 | Samy, table 1, [Oxford paper 86](https://www.nuff.ox.ac.uk/Economics/History/Paper86/samy86.pdf) | S | corrected |
| Farms foreclosed | 3.2 / 17.4 / 38.8 | | in 1,000 of all farms a year | USA, 1913-20 / 1926 / 1933 | [Encyclopedia.com](https://encyclopedia.com/economics/encyclopedias-almanacs-transcripts-and-maps/farm-foreclosures) | Q | checked |
| Return on land | 3.9 in the 1750s, 3.5 over 1750-1839 | 2.8 to 4.5 in five-year means | % a year | England, 1725 to 1839 | Clark 2001, table 3, [Davis](https://faculty.econ.ucdavis.edu/faculty/gclark/210a/readings/debt2001.pdf) | S | corrected (range) |
| Return on houses, before repairs | 5.2 | 4.0 to 7.0 | % a year | England, 1780 to 1839 | the same table; sum. It seems to be before repairs, but the note does not say so | S | checked, new |
| Repairs of houses | 43 | 96 cases | % of rent | England, 1813 to 1837 | the same, p. 15 | S | checked, new |
| Repairs and running of toll roads | 63 / 85 / 67 / 68 / 69 / 62 | mending alone 55 in 1834 | % of takings | England and Wales, 1820 / 29 / 34 / 38 / 42 / 45 | Bogart 2016, tables 3 and 4, [Irvine](https://sites.socsci.uci.edu/~dbogart/justprofits_sept192016_web.pdf); sum | S | checked, new |
| Bonds and mortgages | 4.1 to 5.5 | written down by charities 4.3 to 4.8; law's cap 5 | % a year | England, 1740 to 1839 | Clark 2001, tables 6 (reckoned) and 2 | S | checked |
| The safest loan there was, what prices did taken off | 9.1 / 6.1 / 4.6 / 3.5 / 1.3 | 21.9 in 1472, -8.5 in 1917; it was never defaulted on in 707 years | % a year, means of the 15th, 16th, 17th, 18th and 21st century | Italian cities, Spain, Holland, British consols from 1703, German and American bonds since 1908 | Schmelzing 2020, pp. 18, 24 and 40, [Bank of England paper 845](https://www.bankofengland.co.uk/working-paper/2020/eight-centuries-of-global-real-interest-rates-r-g-and-the-suprasecular-decline-1311-2018) | S | read on 24 December 2026, by one reader |
| House mortgages | 4.65 / 5.40 / 5.72 / 11.64 / 5.41 | 2.84 to 15.02 | % a year | UK, 1853-1913 / to 1945 / to 1970 / to 1992 / to 2016 | Bank of England, [FRED](https://fred.stlouisfed.org/data/CMRAUKA); sum | S | checked |
| Farm mortgages | 5.5 north-east, 7.6 Iowa, 8.65 Kansas | 1880: Iowa 8.6, Kansas 10, Dakotas 12.7 | % a year | USA, 1890 | Solender, [thesis](https://sites.asit.columbia.edu/wp-content/uploads/sites/29/2016/06/Solender_Thesis.pdf), pp. 11, 41-42, from the census | Q | checked |
| Loans in a trading province | from firms 6.8, from persons 16.8; 8.6 by size of loan | 3.3 to 18 | % a year | Shanxi, China, 67 papers, mostly 19th century | Lowenstein, table 3, [Hoover](https://www.hoover.org/sites/default/files/2025-01/Loans%20and%20Lenders.pdf). 464 more loans went by the month and are not in it | S | checked, new |
| Estate mortgages | 6 before the war of 1756, up to 10 after; under 5 through the Landschaft | 4 to 10, and 0.5 to 3 in fees | % a year | Prussia, 1750 to 1790 | Wandschneider, sections 2 to 4 | S | checked |
| Savings banks paid at most | 3.42 / 3.04 / 2.5 | | % a year | UK, 1828 / 1844 / 1888 | [Britannica 1911](https://en.wikisource.org/wiki/1911_Encyclop%C3%A6dia_Britannica/Savings_Banks) | S | checked |
| The same, 1817 to 1828 | somewhat under 4.56 | 4 was usual before 1817; 3.3 in 1837 | % a year | UK | 4.56 is what the state paid the trustees, who kept a part: [Lewins](https://gutenberg.org/cache/epub/42583/pg42583-images.html), ch. III | S | corrected |
| Post Office savings | 2.5 | never changed from 1861 to 1956 | % a year | UK | [Hansard 1952](https://api.parliament.uk/historic-hansard/written-answers/1952/feb/29/savings-accounts-interest-rate) | A | checked in search results |
| Cost of running a lender | about 2 | 1.5 to 2 | % of what is lent, a year | USA, 130 years, all of finance | Philippon 2015, [NBER 18077](https://www.nber.org/papers/w18077) | A | checked in the abstract |
| The same, a country bank | 0.60, then 2.35 | | % of bills | Bristol, 1786-91 and 1801-06 | sum from Gent, pp. 232-233 | S | checked |
| The same, London banks | under 0.85 on pledges; 1.4 on bills | | % of what earns interest | before 1797 | sum from Gent, pp. 142-144 | S | checked, new |
| Owners' return | 37 and 35 at Bristol; 7.3 in the USA | USA 1.4 (1931) to 10.8 (1920) | % a year | 1786-91 and 1801-06; 1890 to 1931 | Gent, p. 233; Banking Profits, table 1 | S | corrected: the US mean was given as 8 |
| Debt of towns, all of it | 7.9 / 4.5 / 5.7 / 8.8 | | years of rates | England and Wales, 1914 / 1922 / 1924 / 1936 | Hansard, [1938](https://api.parliament.uk/historic-hansard/commons/1938/jul/14/local-authorities-finance) and [1924](https://api.parliament.uk/historic-hansard/written_answers/1924/may/16/local-authorities-debt-and-rate-receipts); sum | S | checked |
| The same without what paid for itself | 4.1 / 2.4 | trading works were 47% of the debt in 1908; with housing 72% in 1937 | years of rates | England and Wales, 1908 / 1937 | Hansard, [1910](https://api.parliament.uk/historic-hansard/written_answers/1910/jul/08/local-authorities-englar-and-wales), [1911](https://api.parliament.uk/historic-hansard/written-answers/1911/feb/21/local-taxation-england-and-wales), [1939](https://api.parliament.uk/historic-hansard/commons/1939/apr/06/local-authorities-finance); sum. The rates of 1908 are printed as 69.6 million, but their parts add to 59.4, which is used here | S | checked, new |
| Debt of turnpikes | 5.1 | | years of income | England and Wales, 1859 | [Hansard](https://api.parliament.uk/historic-hansard/commons/1859/jul/05/commission-moved-for); sum | S | checked |
| Turnpikes that paid their lenders nothing | 15 in 1820, 12 in 1838 | 3.9 paid on average over all debt | % of trusts | England and Wales | Bogart, pp. 18-19, table 1 | S | checked |
| A banking crisis | every 24 years; about every ten from 1800 to 1866, none from 1867 to 1938 | 5.4% of all banks' paid-up capital failed on average | | UK, 1750 to 1938: 1772, 1815, 1820, 1825, 1840, 1847, 1857, 1866 | Kenny, Lennard and Turner 2021, sections 2.3 and 4.1, [LSE](https://researchonline.lse.ac.uk/id/eprint/106585/1/1_s2.0_S0014498320300528_main.pdf) | S | corrected: the draft of 2017 had 32 years |
| What it did in the next year | growth of all output 2.7 lower, of industry 4.5 lower, farming untouched | | points | the same | the same, section 3 | S | corrected: the draft had industry 8.2 lower |

**What share of a works was borrowed**

| Works | Borrowed, % | When, where | Source | Opened | Check |
|---|---|---|---|---|---|
| Turnpikes | nearly all | England, 1750 to 1850. Most Acts forbade shares; some was paid out of tolls | Bogart, section I | S | checked |
| Railways | 23 / 27 / 26; about a quarter allowed | Britain, 1850 / 1870 / 1875 | Odlyzko, table 2, [draft](https://www-users.cse.umn.edu/~odlyzko/doc/mania18a.pdf); sum | Q | checked |
| Railways | 51, rising to 59 | USA, 1890 to 1929; 47 in 1929 if profits kept back count | Schiffman, pp. 4-6, [Bar-Ilan](https://econ.biu.ac.il/sites/econ/files/working-papers/16-01.pdf) | S | checked |
| Gas and electric works | 51 | USA, about 1920 | "The sources of public utility capital" | A | not checked: the site turns readers away |
| Cotton mills, limited companies | 43 | 85 at Oldham, 1885 | [Spectator](https://archive.spectator.co.uk/article/23rd-may-1885/9/co-operation-at-oldham); sum | S | checked |
| Three canals | Leeds and Liverpool 37, Oxford 48, Trent and Mersey 56 | by 1822 / 1790 / 1776 | [Forging Modernity](https://forgingmodernity-com.pages.dev/canals), names no source; sums | Q | checked, two new |
| Firms outside railways and utilities | 10 to 15 / 35 / 47 | USA, 1920-45 / 1970 / 1992 | Graham and others 2015, [authors' summary](https://corpgov.law.harvard.edu/2015/04/28/a-century-of-capital-structure-the-leveraging-of-corporate-america/) | A | checked in the summary |

## Shapes and causes

1. **A bank's own part shrinks with the centuries.** It was a third where banking was young, a tenth or so by 1910 to 1930, a twentieth since. Japan's many small banks still had 40 in 1926. Behind the money paid in stood nearly as much again that owners could be called on for, and that shrank too. Scholars name three causes: larger and more varied banks, markets where property is quickly sold, and somebody standing behind the depositor. So `AT_RISK_SAFE` and `AT_RISK_VENTURE` should fall with a central bank and insured savings, not with the calendar.
2. **Failures come in heaps.** One or two banks in a hundred a year, then about ten at once. They are mostly small ones: in British crises 5 in a hundred of all banking capital failed, against 9 to 13 in a hundred banks. In 1825 each failed bank took perhaps two other firms with it (2.3; 6.9 before the author allows for places that were failing already).
3. **Trouble travels along who owes whom.** A branch whose London agent fell was half as likely again to fail. The game has this wire already: coin placed with another bank.
4. **Runs mostly find banks that were already hollow.** In America before insurance, money fled worst from banks whose loans were bad. Yet of those bankrupt in England in 1825, over a third were paying again by 1828. Take both: bad loans light the fire, and shortage of coin burns some sound ones.
5. **Few run, and they follow their neighbours.** Three to twelve in a hundred took part, more where kin or neighbours ran, fewer among old customers and borrowers. Of those who left in Gujarat, one in ten had as much in the bank again six months later.
6. **Small banks lose more.** A loan book of one valley fails with the valley. From 1926 to 1930 the smallest American banks lost three times as much on each pound as the largest, with every size between in its place.
7. **What is lent follows what can be sold on.** Houses 80, land 50 to 67, ways and power stations 25 to 60, mills 40, and ordinary firms little before 1945.
8. **Interest falls with nearness and age.** *(Corrected.)* In 1890 Iowa paid two points and Kansas three more than the north-east. The page said three to seven, but that set the Dakotas of 1880 against the north-east of 1890. In Kansas the rate fell by 1.35 in ten years.
9. **The safest interest fell for five centuries and never came near nothing by experience alone.** Nobody ever lost by the loans of the first line above, and people asked 3.5 in a hundred for them in the century of the consols. So what is asked for waiting is not only the fear of a loss that one has seen. But neither was it one number for all time: it fell from 9 to 1 (Schmelzing 2020).
10. **Hardly any corn was kept from one harvest to the next.** Very little in Kent and next to none in Cornwall from 1600 to 1750 (Brunt and Cannon 2026, *Explorations in Economic History* 102; only the abstract was seen), though keeping it cost little (the same two, *Economic History Review* 2022, abstract). Whoever would have one inborn fear stand behind both interest and larders has to explain the two together: `comparison/toys/one-inborn-fear.py`.

## Where the game asks the wrong question

- **Owners' debts.** The game lets owners lose no more than they put in "until a law says otherwise". History ran the other way. A partner answered with house and land until limited liability came. When the City of Glasgow Bank fell in 1878, short by £5.2 million, depositors were paid in full, the shareholders were called on for £500 and then £2,250 on each share, and only a third of them could meet the first call. Begin with all they own at stake, and let the idea `joint_stock` lift it. American law had a middle way that is easy to write: owners could be called on for as much again as their shares.
- **The door that stays open.** `may_fail` settles everything in a day. Really the door shut, depositors had a third of their money after a year, and it took six years to finish. The money that cannot be reached does harm as well as the money lost.
- **One number for two things.** `HASTE_PLANT` says both how much is lent and what is lost on failure. The game passes a failed works on as it runs. Then lenders get back far more than plant brings when broken up: 60 to 81 in a hundred on American bank loans, against 35. Lend 45 on new plant. When a works goes on, take the debt down by a fifth to two fifths.
- **One rate for land, houses and ways.** *(New.)* `by_rent` uses `GROUND_AT` and `KEEP_UP` for all three. A toll road spent two thirds of its takings on itself, a house two fifths, and land hardly anything.
- **One haste for every plant and every good.** A lorry, a boiler and a fitted-out shop are not alike, nor are iron bars and fish.
- **A bank that lends only coin.** Country banks held about one in a hundred in metal and lent their own notes. At Lincoln notes were over half of what the bank owed in 1808 to 1815, at Bristol never more than 22 in a hundred. Their real reserve lay in London. The game's banks will lend too little, unless coin placed with another bank counts as nearly as good as coin in the till.
- **A bank in every town in 1750.** There were about twelve outside London. `OWN_A_HEAD` at 0.5 pounds fits 1810 and is some twenty times too much for 1750 (sum, with populations from memory). Before banks people lent to each other through attorneys and notaries. At Oldham, savers lent straight to the mills.
- **A rate that always clears.** English law forbade more than 5 in a hundred (from 1714 into the nineteenth century, dates from memory). Banks then chose whom to refuse. A cap on interest belongs among the laws, and it would show the refused plan better than any rate.
- **Work too cheap.** At twice a labourer's £0.0054 an hour, six and thirty hours come to 0.06 and 0.3 in a hundred of a loan of £100. Real lenders spent 0.6 to 2.4. Five times the hours would give 0.3 and 1.6.

## Who disagrees about what

- **How many English banks failed.** Smith's list has 92 bankers made bankrupt from 1814 to 1816. Ellis Powell, whom Hodgson quotes, has 240 country banks failing in the same years. For 1825-26 the counts are 60, 63 and 71. Most banks that stopped never came before the commissioners. Take the bankrupts for failures that cost savers money, and the larger counts for doors that shut.
- **How often crises came.** Turner alone counts two great ones since 1800 (1825 and 2007). With Kenny and Lennard he counts eight from 1750 to 1866, and says of other lists that some of their crises had few failures. Take the eight for the game: it is failures that it shows.
- **Why banks fail.** Correia, Luck and Verner find bad loans and slow rot behind most American failures. Olmstead-Rumsey finds that in 1825 good banks fell because their agent did. The two are about different banks and times, and both belong in the game.
- **What one lends on land.** Prussia's lenders went to two thirds, America's land banks stayed at half. The laws of both were careful; private men went further, and 15 in 100 Prussian estates owed more than they were worth.
- **Canals.** Bogart says that canals were built almost wholly on shares. Three canals of which the loans are told had 37 to 56 in a hundred borrowed. They may be the ones that ran short. Ward's book of 1974 would settle it and could not be opened.
- **Interest in China.** Lists of contracts give about 20 in a hundred at the end, laws allowed 36, and the firms of Shanxi lent at 7. Who lends to whom matters more than the country.

## Not found

- What Pressnell's own book says; only what others take from it.
- What it costs to be short of coin (`SHORT_COSTS`), or clerks' hours for a loan.
- What English country banks paid on deposits, beyond one plan for 2 in a hundred at most (Gent, p. 220).
- What land fetched in a forced sale. Only what was lent on it.
- What plant fetched before 2000. The figures for mills are of our own day.
- British failures year by year. The published paper opens, but its list is in an appendix that is not with it.
- Upkeep of railways and canals as a share of what they took in. It was not looked for; do not use the toll roads' figure for them.
- Losses in India, China and Japan, and the losses of American depositors from 1865 to 1920 by themselves.
- A measured loss rate for loans on new works alone.

Struck because the sources do not bear it: 6 years of taxes, 2 in a hundred for sending coin, 2.5 for savers, a crisis every 32 years, and industry down by 8.
