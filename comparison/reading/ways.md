# Ways: what is known, for `crates/building`, `facts/ways.toml` and `facts/builds/ways.toml`

Read on 23 December 2026, and checked the same day by a second reader who opened the sources again. Most papers were opened through a text reader and asked for figures, not read from end to end. "My sum" is arithmetic on a source's figures.

**One hour of common work** is a building helper's day in Clark's table divided by ten: 1.5 pence in the 1750s, 1.7 in the 1770s, 2.0 in the 1790s, 3.2 in the 1810s, 2.9 to 3.1 from the 1820s to the 1840s, 3.5 in the 1860s, 4.5 in the 1870s, 5.7 in the 1900s, and read between his decades 14 in 1929, 41 in 1957, 44 in 1958-59. Ten is right: Clark takes a day of ten hours before 1869 and turns later hourly pay into days of ten hours. He adds that days about 1750 may have been nearer twelve. A cost "in hours" is money divided by that, so land, lawyers, plant and profit are in it. What the game asks today comes from its files and from `iso-run matter --costs`.

The game's own first wage, 12.9 pence a day in 1750, comes from another paper by Clark. The table used here has 15.3. Whoever turns a price of 1750 into the game's pounds should know of that sixth.

## What the game should take from it

**Whole costs to measure against.** Everything is in them: stuff, land, law, plant, profit. Do not write them into `hours`, which counts only hands on the spot. Let the goods carry the rest.

| Number | Whole, now | Whole, history | Why |
|---|---|---|---|
| `canal_tunnel_metre` | 1,065 hours on the spot since 28 December 2026 (407 before), and its ring | **2,400 to 3,500** | Standedge 1794 to 1811 (2,400 or 3,100, two sums are given) and Telford's Harecastle of 1827 (3,500). At Sapperton the contract of 1783 stood at 1,100, and its contractor went to jail for debt |
| `tunnel_metre`, two tracks | about 850 hours and its ring | **4,600**, from 1,700 to 8,300 | Six tunnels in `comparison/numbers`. The 3,200 that stood here is for ONE track: Standedge 1848, and Woodhead 1845 gives 3,300 |
| `lock` | 7,900 hours on the spot, some 20,000 with Stroud's bricks at the game's price (my rough sum) | **50,000 to 65,000** for walls alone, up to 127,000 with all | Builders' estimates at Stroud leave out gates, digging and carriage. **Leave the hours as they are**, see below |
| `canal_metre` with locks and digging | 420 to 720 as promoters found lines of 28 to 65 km from 1752 to 1768 (28 December 2026, by the pay of the place); about 95 without locks and digging before | **190 to 360** in easy country, 200 to 300 for all England, 600 and more over hills | Three canals of 1766 to 1777, Jeans's total for England, and the Erie at 160 to 240 |
| `tram_metre` | about 19 | **130** | Way without wires, cars and sheds, 1908 |
| `motorway_metre` | about 56, bridges and earth apart | **1,450** at British pay | M1. An American road of the 1960s took 155 true hours, 60 of them on the spot |
| Upkeep of a railway, a metre of line and year | about 2.5 for two tracks | **10 to 14** | All of Great Britain, 1870 to 1900, with bridges and stations |
| Upkeep of `canal_metre` | 0.4 and its clay | **about 3** | Kennet and Avon 1905, pumps and lock-keepers in it. One canal in poor health |
| Upkeep of `gravel_metre` | about 1.4 | **1.8 to 3.3** | Turnpike trusts, 1834 and earlier |
| Upkeep of `dirt_metre` | about 0.2 | **0.4 to 0.6**, up to 0.9 with labour that was owed | Parish roads, 1814 to 1839. Some of them were gravelled |

**Change these.**

| Number | Now | Take | Why |
|---|---|---|---|
| `TIME` in trade, `TIME_WORTH` in building, `HOUR_WORTH` in towns | 0.4, 0.5, 0.4 | **one number, 0.45**, for riding; **0.9** for walking | They are the same thing. Leunig has 0.46 and 0.92. So 0.9 for what is walked in towns |
| A builder's error about the bill | none | a hidden factor, **1.5 in the middle, 1.0 to 2.5** | Six railways together 2.04, another line 1.6, the lines of the 1840s about 1.5, the Erie Canal 1.4 |
| Rails, a tonne | 77 hours in 1850, 28 in 1900 | **300 to 400 in the 1870s, 225 in 1902** | See "goods weigh too little" |
| Bricks, a tonne | 15 hours in 1750 and 1800 | **about 28 at the kiln** | 13 shillings a thousand at Stroud in 1778, at 3.2 kg a brick (my weight) |

**Leave these.** An earlier state of this page wanted the first five changed, and was wrong.

- **`DEARER` stays at 0.05.** It is not what a bill turns out above its estimate. In `least_ever` it is coin that owners must have before anybody begins. At 0.5 they would need 85 in a hundred of the bill, and hardly a line would be begun. History's promoters did not know that they were wrong. Their error belongs in the hidden factor above.
- **`TOWN_TRIPS` stays at 300.** The game counts there and back as one and doubles it. The National Travel Survey counts each way by itself, so its 921 are 460 there and back, for every purpose. Work, shops and school alone come to 217, with errands to about 300. It can be marked as read.
- **`climb` of `cart_on_earth` stays at 12, and `wagon` at 25.** The 24 that stood here is MacNeil's figure for a turnpike of gravel or flint covered with mud, not for earth. A dry earth road takes a pull of a twentieth of the load, an ordinary one a fifteenth, mud a tenth. With three quarters of the cost in the pull, a metre up costs 15, 11 or 8 along. On good gravel or an old flint road it is 27 to 30, and 32 on a good road by MacNeil's formula.
- **`TRIPS_BEND` stays at 1.4, for all years.** If anything, 1.7 for the first railways. Fouquet's falling numbers (1.5 to 0.6) are for the fare alone. The game bends by fare and time together, and that answer is stronger, because the fare is only a part. Travel after the first railways rose 2.5 to 4 times where cost and time about halved, which makes 1.3 to 2.
- **`lock`, its 7,900 hours on the spot.** Stroud's builder asked 60 pounds to lay the bricks of a lock, some 8,300 hours of common pay. What is short is the stuff: bricks 156 pounds, squared stone 90, lime and sand 36.
- `COURT_COSTS` at 0.12 of what the ground costs. The London and Birmingham's Act cost 12 in a hundred of its land, early lines together 18.
- `PUBLIC_WAITS` at 0.05. Turnpike trusts promised 4 to 5, 4.7 in the mean, and paid 3.9.
- `gravel_metre`: 18 hours in the game with its stone, 23 for the average turnpike with land and lawyers.
- `OWNERS_PUT` at 0.45. Owners held 44 in a hundred of the Trent and Mersey, 53 of the London and Birmingham, 66 of the Liverpool and Manchester. It is the low end.
- `ROOM`, 15 m of line for a pair of hands. The mean in 1849 was 23 m, on the London and Birmingham 9, on the M1 at its fullest 21 to 28.
- Loading at a wharf and in a harbour, sourced before.

## Figures

Opened: **S** the source itself, **Q** another work that quotes it, **A** an abstract or a search result only. "h/m" is hours of common work for a metre, always a sum of ours. Last column: **checked**, seen again in the source; **corrected**, seen and changed; **added** by the second reader, who saw it; **not checked**.

| What | Value | Range | Unit | When, where | Source | Opened | Check |
|---|---|---|---|---|---|---|---|
| **Making** | | | | | | | |
| Common day's wage, building helpers | 15.3 / 17.4 / 20.0 / 29.8 / 35.3 / 57.3 | 362 in the 1950s, 586 in the 1960s | pence for ten hours | England, 1750s / 1770s / 1790s / 1830s / 1860s / 1900s | Clark 2005, working paper, table 4, [UC Davis](https://faculty.econ.ucdavis.edu/faculty/gclark/papers/wage%20-%20jpe%20-2004.pdf) | S | checked |
| Capital in a turnpike | 502 = 23 h/m | | pounds a mile, prices of 1819 by wages | England, 38 trusts, 1700 to 1820. All spent in the first two years and what was above the usual in the next three | Bogart 2016, p. 14, [UCI](https://sites.socsci.uci.edu/~dbogart/justprofits_sept192016_web.pdf) | S | checked |
| Spent on a turnpike by year | 265, 178, 97, 87, 79, 73, then 71 | sd 71 to 265 | pounds a mile, prices of 1819 | England, 33 trusts, year 0 to 5, then to 40 | Bogart 2003, table 2, [UCI](https://www.econ.uci.edu/files/docs/workingpapers/2003-04/Bogart-02.pdf) | S | corrected (range) |
| The same road under its parish | 1.7 to 5.2 | | pounds a mile and year | the five years before, 152 roads | the same | S | checked |
| Turnpike, America | 1,500 to 2,000; macadam 3,500; Pittsburgh Pike 4,805; National Road 13,455 | | dollars a mile | 1800 to 1845 | Klein and Majewski, [EH.net](https://eh.net/encyclopedia/turnpikes-and-toll-roads-in-nineteenth-century-america/) | S | checked |
| Canal, easy country | 2,168 / 3,213 / 4,091 = 190 / 280 / 360 h/m | | pounds a mile | Staffordshire and Worcestershire / Trent and Mersey / Birmingham, 1766 to 1777 | [Forging Modernity](https://forgingmodernity-com.pages.dev/canals), which names no accounts. Its Trent and Mersey agrees with the 296,000 pounds raised; its Birmingham does not agree with its own 112,400 for 23 miles | Q | checked |
| Canals and rivers, all England | 14 million = 3,200 a mile on 4,332 miles, or 4,700 on 3,000 of canal: 210 to 300 h/m | "about 20 million" elsewhere in the book | pounds | spent by 1830 | Jeans 1890, pp. x and 12, [Gutenberg](https://gutenberg.org/files/56560/56560-h/56560-h.htm), no source named | S | added |
| Canal over the Pennines | 9,449 = about 600 h/m | 9,200 in Jeans, p. 12 | pounds a mile, 1.2 million in all | Leeds and Liverpool, 1770 to 1816 | Forging Modernity; Jeans | Q | checked |
| The same | 396,267 to 402,653 for 20 miles, 74 locks and the tunnel = about 1,250 h/m; without the tunnel about 1,000 | 300,000 in another book | pounds | Huddersfield Narrow, 1794 to 1811. That the tunnel is in it I take for granted | [Pennine Waterways](https://penninewaterways.co.uk/huddersfield/hnc2.htm); ICE (search result); 300,000 from [Wikipedia](https://en.wikipedia.org/wiki/Huddersfield_Narrow_Canal) after Mosse | Q | corrected |
| Canal, America | 19,255 = 160 to 170 h/m at 70 to 75 cents a day, 240 at 50 cents | estimate 13,800 | dollars a mile | Erie, 363 miles, 1817 to 1825 | Hulbert 1904, [Gutenberg](https://www.gutenberg.org/files/41008/41008-h/41008-h.htm); a canal hand's day with food, letter of 1831, [Carey](https://en.wikisource.org/wiki/Page:Appeal_to_the_wealthy_of_the_land.djvu/13) | S | corrected (hours) |
| Canal, France | 10,300 main, 7,200 lesser | | pounds a mile | all built by 1880 | Jeans 1890, p. 97 | S | checked |
| Lock, 8 to 12 feet of rise, **walls only** | 342 to 475 = 47,000 to 65,000 hours | stone lock 455 | pounds | Stroudwater, builders' estimates, 1777-78, carriage left out, no gates or digging named | [Stroudwater History](https://stroudwaterhistory.org.uk/document/14036/), documents 14036, [14038](https://stroudwaterhistory.org.uk/document/14038/), [14054](https://stroudwaterhistory.org.uk/document/14054/); 14051 (search result) | S | corrected |
| The same by its parts | 240,000 bricks 156; laying them 60; lime and sand 36; stone 90 | | pounds | rise of 9 feet, Bough, 1778 | document 14054 | S | added |
| Lock, America | 10,000 = about 138,000 hours at 72 cents | | dollars, ten feet of rise | estimate of 1816 for the Erie | Hulbert, chapter III | Q | added |
| Canal tunnel | 160,000 for 5,189 m = 3,100 h/m | 123,804 = 2,400 | pounds | Standedge, 1794 to 1811. Both are said to be the tunnel alone | [Wikipedia](https://en.wikipedia.org/wiki/Standedge_Tunnels) after Hadfield; [Pennine Waterways](https://penninewaterways.co.uk/huddersfield/standedge3.htm) | Q | checked |
| Canal tunnel | 113,000 for 2,675 m = 3,500 h/m | | pounds | Harecastle, Telford's, with towpath, 1824 to 1827 | [Wikipedia](https://en.wikipedia.org/wiki/Harecastle_Tunnel) | Q | added |
| The same, by contract | 7 guineas a yard = 1,100 h/m | the engineer's estimate 39,017 = 1,500 | pounds | Sapperton, 3,490 m, 1783. Less than half was dug when the contractor was dismissed; the end cost was not found | [Wikipedia](https://en.wikipedia.org/wiki/Charles_Jones_(engineer)); the estimate from a search result | Q, A | added |
| Railway tunnel, **one track** | 201,608 for 4,880 m = 3,200 h/m | 1,953 navvies at most, two years | pounds | Standedge, 1846 to 1848, the canal's tunnel beside it | Wikipedia, as above | Q | checked |
| The same | about 200,000 for 4,840 m = 3,300 h/m | up to 1,500 people | pounds | Woodhead, 1837 to 1845 | [Wikipedia](https://en.wikipedia.org/wiki/Woodhead_Tunnel) | Q | added |
| Railway tunnel, two tracks, the worst case | 320,000 for 2,216 m = 11,600 h/m | contract let at 98,988 | pounds | Kilsby, 1835 to 1838, quicksand. `comparison/numbers` has 8,250 for it | [Wikipedia](https://en.wikipedia.org/wiki/Kilsby_Tunnel) | Q | added |
| Railway, whole | 35,000 = 1,700 h/m | 31,700 to 35,700 | pounds a mile | Britain, 1844 to 1851 | Tooke and Newmarch in Odlyzko, table 1, [mania06](https://www-users.cse.umn.edu/~odlyzko/doc/mania06.pdf) | Q | checked |
| The same later | 56,476 = 1,470 h/m; 48,000 = 1,250 h/m without the 196 million that were only written up | England and Wales 67,513, Ireland 13,396 | pounds a mile of line | United Kingdom, 1908 | Britannica 1911, [General Statistics](https://en.wikisource.org/wiki/1911_Encyclop%C3%A6dia_Britannica/Railways/General_Statistics), table VIII | S | corrected |
| The same abroad | 22,298 / 25,285 / 16,534 / 6,647 | 6,647 to 35,381 (Belgium) | pounds a mile of line | Germany 1907 / France 1905 / Russia 1905 / Sweden 1905 | the same, table IX | S | checked |
| The same, one track | 10,372 against 33,333, or 28,300 without the writing up | | pounds a mile of track | United States against United Kingdom, 1908 | the same, table VIII | S | checked |
| The same, India | almost 20,000, estimated at 12,000 | | pounds a mile | first trunk lines, 1850s and 1860s | Bogart and Chaudhary 2012, [UCI](https://sites.socsci.uci.edu/~dbogart/railwaysahievjune2012.pdf) | S | checked |
| Parts of a railway's cost | works 70, land 15, stock 7.5, interest 3, law 2.75, engineers 1.75 | | %, of 34,000 pounds a mile | more than fifty early lines, Britain | handbook, title and year not seen, [e-rara](https://www.e-rara.ch/zut/content/pagetext/21154777) | A | not checked (search result again) |
| Law and land, one line | 72,868 and 622,507, of about 5.5 million | | pounds | London and Birmingham, 1830s | Jackman 1916, vol. 2, p. 554, [archive.org](https://archive.org/stream/developmentoftra02jackuoft/developmentoftra02jackuoft_djvu.txt) | S | checked |
| Law, other lines | 40,000 to 70,000 of 820,000; 683,053 in all | | pounds | Liverpool and Manchester; Great Northern | Jackman, pp. 524, 526, 596 | S | checked |
| Hands on lines being built | 103,816 on 1,504 miles = 69 a mile | 178 a mile, London and Birmingham, five years, by its engineer's boast | men | United Kingdom, June 1849 | Mayhew, vol. 3, [Tufts](https://dl.tufts.edu/teiviewer/parent/5x21ts300/chapter/c13s4) (103,846 in one place, but the sum needs 103,816); [Wikipedia](https://en.wikipedia.org/wiki/London_and_Birmingham_Railway) | S | corrected |
| Hands on open lines | 55,968 on 5,447 miles = 10 a mile | | people | the same | Mayhew | S | checked |
| Electric tramway | way 5,050; wires and feeders 1,150; whole with cars and sheds 9,500 by estimate, 12,000 in fact = 131 / 30 / 250 / 310 h/m | whole 12,500 to 30,000 | pounds a mile of single track | Britain, about 1908. Horse lines had cost 15,000 | Britannica 1911, [Tramway](https://en.wikisource.org/wiki/1911_Encyclop%C3%A6dia_Britannica/Tramway) | S | corrected (range: 8,600 was way and wires only) |
| Tram fares and rides | 1.84 falling to 1.09; 146 million rising to 2,626 million | | pence a ride; rides a year | United Kingdom, 1879 to 1908 | the same | S | checked |
| Motorway | 30.7 million for 72 miles and spur roads = about 1,450 h/m | | pounds | M1, 19 months to 1959 | [Hansard 1967](https://api.parliament.uk/historic-hansard/written-answers/1967/jan/30/ml-cost) | S | corrected (wage 44 pence, not 52) |
| Hands on it | at most 4,200, on 55 miles or on all 73 | "perhaps" 19,000 in all; shifts of 12 hours, weeks of 80 | men | M1, 1958-59 | [Westminster pamphlet](https://www.westminster.ac.uk/sites/default/public-files/general-documents/m1-pamphlet.pdf) | S | corrected |
| Work in a highway | 97 on the spot, 251 with everything that went in | wages on the spot 23.9% of cost | true hours for 1,000 dollars | United States, 1958 | BLS, Monthly Labor Review, Dec. 1981, [tables 2, 4](https://stats.bls.gov/opub/mlr/1981/12/art5full.pdf) | S | checked |
| Interstate | 8 million of 2016, about 1 million then = 155 true h/m, 60 on the spot | 25 million by 1990 | dollars a mile, land in it | United States, 1960s | Brooks and Liscow 2019, [Brookings](https://www.brookings.edu/wp-content/uploads/2019/08/WP54_Brooks-Liscow_updated.pdf) | S | checked (consumer prices from memory) |
| Power line on towers and poles | 25,000 (275 kV), 10,000 (132 kV), 2,000 to 3,000 (33 kV), 800 to 1,900 (11 kV) = 92 / 37 / 7 to 11 / 3 to 7 h/m | buried 4 to 16 times as much; no substations | pounds a mile | Britain, 1957 | [Hansard 1957](https://api.parliament.uk/historic-hansard/written-answers/1957/may/06/electricity-lines-cost) | S | corrected (wage 41 pence, not 50) |
| The same | 1,500 to 1,900 one circuit, twice that for two = 16 to 20, 32 to 40 h/m | buried 15,000 and 30,000, "eight to ten times" | pounds a mile | Britain, 1929 | [Hansard 1929](https://api.parliament.uk/historic-hansard/written-answers/1929/nov/06/underground-cables), my sum | S | corrected (hours) |
| Country line on poles | 500 to 800 | utilities said 2,000 (search result) | dollars a mile, transformers and meters in it | United States, 1934, an advocate's estimate | [EH.net](https://eh.net/encyclopedia/rural-electrification-administration/) | S | checked |
| Iron rails, steel rails | 6 / 7.75 = 320 / 410 hours | | pounds a ton in London | 1877, taken for a reckoning | New Zealand House of Representatives, papers of 1877, I | A | not checked (page would not open) |
| Steel rails | 5.44 = 230 hours | | pounds a ton, sold at the works | North of England, 1902 | [Hansard 1903](https://api.parliament.uk/historic-hansard/commons/1903/jul/10/average-prices-of-iron-steel-etc-and) | S | added |
| **Keeping** | | | | | | | |
| Turnpike | labour 516,376 and stuff 217,048 = 1.8 h/m a year | 71 pounds a mile with everything = 3.3; betterment in 1834 another 217,152 | pounds, about 20,000 miles | England and Wales, 1834 | Bogart 2018, table 2, [UCI](https://sites.socsci.uci.edu/~dbogart/whendotollroadspay_aug272018.pdf) | S | checked |
| Parish road | 8.7 / 12.5 / 13.7 = 0.40 / 0.58 / 0.63 h/m | before 1835 some 1.6 times as much with labour owed, if the table leaves it out as it seems to | pounds a mile and year, prices of 1819 | 1814 / 1827 / 1839 | Bogart 2003, table 1 | S | checked |
| Railway, way and works | 307 / 393 / 511 = 10 to 11 / 13 / 13 to 14 h/m | | pounds a mile of line and year | Great Britain, 1870 / 1880 / 1900 | [NBER series](https://fred.stlouisfed.org/data/A025AAGBA403NNBR) over miles from [Grace's Guide](https://www.gracesguide.co.uk/1850-1910_Rail_Miles_and_Passenger_Journeys) | S | checked |
| Canal, all its yearly costs | 5,604 in half a year on 87 miles = 130 a mile and year = 3.4 h/m | it took in 2,035 | pounds | Kennet and Avon, late 1905 | Pratt 1906, [Gutenberg](https://gutenberg.org/files/47435/47435-h/47435-h.htm); length from [Wikipedia](https://en.wikipedia.org/wiki/Kennet_and_Avon_Canal) | S | added |
| **Pull and slope** | | | | | | | |
| Pull on the level, iron tyres | earth dry 100, muddy 190; gravel good 51, loose 147; macadam 38 to 46 | another table: earth in fair state 125 to 140, macadam 40 to 80, poor 100 to 150 | pounds for a ton of 2,000 | an American handbook; the other from the 1890s | [American Rural Highways](https://gutenberg.org/cache/epub/29420/pg29420-images.html), table 4; [Spalding](https://distantreader.org/stacks/trust/uc2/uc2_ark+=13960=t3125rk1q.txt) | S | added |
| The same | 31, 44, 62, 140 | | pounds for a ton of 2,240 | MacNeil about 1830: the best pavement, broken stone on a firm bed, old flint road, and a fourth whose name the scan has lost | Law and Clark, *Construction of Roads and Streets*, [table 3](https://distantreader.org/stacks/trust/uc2/uc2_ark+=13960=t7vm44k3x.txt) | Q | added |
| **Carrying a ton a mile** | | | | | | | |
| Wagon and pack horse, highest rates allowed | 14.6 / 14.9 / 14.4 / 20.9 = 10.4 / 9.7 / 7.2 / 7.2 hours | sd a quarter | pence | England, 1700s / 1750s / 1790s / 1820s. Magistrates set them; Bogart holds that what was paid lay close | Bogart 2004, app. table 8, [UCI](https://www.econ.uci.edu/files/docs/workingpapers/2004-05/Bogart-02.pdf) | S | checked |
| Wagon on a level road | 7.5 good, 9.9 bad, and 239 times the slope | 1680: wagon 10.0, pack horse 11.2, and 299 times the slope | pence | England, 1830. "Good" is reckoned as paved, "bad" as gravel or flint under mud; only the 7.5 is an observed price, Leeds to London, taken for level | Alvarez-Palau and others 2022, table 1, [UCI](https://sites.socsci.uci.edu/~dbogart/Multimodalmodel16801830nov162022.pdf) | S | corrected (what the roads were) |
| Wagon, by an engineer of the day | 8 heavy goods, 12 light = 2.7 to 4 hours | | pence | macadam road, no date given; from the third edition of his book | Nicholas Wood in Jeans 1890, p. 15 | Q | checked |
| Canal, tolls paid | 4.6 / 2.4 = 2.3 / 0.8 hours | 2.25 in 1810 to 1830, and a penny a lock (Alvarez-Palau) | pence | about 1790 / 1840 | Bogart 2013, table 2, [UCI](https://sites.socsci.uci.edu/%7Edbogart/transport_revolution_surveyjan2013.pdf) | Q | checked |
| River | 1.4 natural, 4.9 improved | | pence | about 1700 / 1730 | the same | Q | checked |
| Coal by sea | 0.20 / 0.23 = 0.13 / 0.07 hours | 0.51 in the war year 1800 | pence, land mile | Tyne to London, 1750 / 1850 | the same, table 3, from Harley | Q | checked |
| Railway | 1.8 / 1.2 = 0.59 / 0.34 hours | | pence | about 1845 / 1865 | the same, table 2, from Hawke | Q | checked |
| Four carriers beside one another | wagon 15, canal 0.7 to 1.1, river 0.5 to 0.6, railway 2.7 to 4.0 | wagon 30 before 1820 | cents | United States, about 1850 to 1862 | Historical Statistics, [Df17-21](https://hsus.cambridge.org/HSUSWeb/toc/treeTablePathIdDf17-21.html) | S | checked (columns named by sense) |
| Railway | 0.93 / 0.73 | | cents | United States, 1890 / 1900 | the same | S | checked |
| Ox wagon beside railway | 4.8 to 5.8 against 1.6 | 3.1 to 7.9; in 1873 up to 14.9 | pence | Cape Colony, 1890 to 1906 | AEHN paper 30, [AEHN](https://www.aehnetwork.org/wp-content/uploads/2016/09/AEHN-WP-30.pdf) | S | checked |
| Road, river, coast beside railway | 4.5, 3, 2.25 to 1 | road 4 to 5 as read, near 8 by his own estimate | ratio | India, about 1900; pack bullock 3 times cart | Donaldson 2010, [LSE](https://eprints.lse.ac.uk/38368/1/ARCWP41-Donaldson.pdf) | S | corrected |
| Porter, barrow or pack, cart, railway or boat | 10, 5, 2.5, 1 | the least that each cost | ratio | China, 1930s | Rawski 1989, p. 184, in a later paper | A | not checked (search result again) |
| Lorry of five tons | 4.7 = half an hour | 4.5 to 5.0 | pence | London, 1917 | Motor Road Transport, p. 74, [tekniskkulturarv](https://tekniskkulturarv.dk/book/11ab5513-b799-4fa9-a59d-b031fa2b12cf?page=118) | S | checked |
| Lorry beside railway, a tonne-kilometre | 21.2 against 6.4; 18.6 against 3.8 | | pence of 1983, what users spent, parcels in it | Britain, 1966; 1983 | [Hansard 1985](https://api.parliament.uk/historic-hansard/written-answers/1985/oct/28/freight-charges) | S | checked |
| Lorry, railway, pipe | 38 to 28; 18.5 to 2.3; 2 to 1.5 | | cents of 2001, the pipe's year of money not said | United States, 1985 to 1999; 1890 to 2001; 1978 to 1999 | Glaeser and Kohlhase 2004, [Houston](https://www.uh.edu/~kohlhase/Glaeser_Kohlhase_PiRS_2004.pdf) | S | checked |
| **Travelling** | | | | | | | |
| Coach fare | 2.2 / 2.6 / 4.8 / 4.0 = 1.4 to 1.8 hours | outside seat half (not checked) | pence a mile | England, 1700 / 1750s / 1800s / 1820s, 8 to 14 pairs of towns | Bogart 2013, table 1; 2004, app. table 11 | S | checked |
| Railway fare | 2.11 / 1.55 / 1.01; mean 0.56 in 1912, by his supposition | | pence a mile, first / second / third class | 1865 | Leunig 2005, table 1, [LSE](https://www.lse.ac.uk/asset-library/information/0905leunig.pdf) | S | checked |
| Speed with halts | coach 2.6 / 6.3 / 8.0; train with waiting 15 / 17 / 22 | trains on main routes 19 to 32, on small ones 11 to 13 | miles an hour, trains as the crow flies | 1750s / 1790s / 1820s; 1850 / 1870 / 1910 | Bogart 2004, table 10; Leunig, table 8 | S | checked |
| Miles ridden a head and year | 14 / 19 / 105 | about 21 by coach in Britain, 1834 | miles | England and Wales, coach on turnpikes 1800 / 1820, rail 1865 | 126, 225 and 2,223 million miles: Bogart 2004, table 6; Leunig, table 3; [Household Words](https://djo.org.uk/household-words/volume-i/page-481.html) after Porter | S | checked (people from memory) |
| Rail journeys a head and year | 3 / 12 / 30 | season tickets left out | journeys | Great Britain, 1850 / 1870 / 1900 | Grace's Guide, above, after Simmons; my sum | Q | checked (people from memory) |
| Mean journey by rail | 15 in the 1840s; in 1865 first class 15, **all classes 10 to 12** | 23 found against 29 promised, Edinburgh and Glasgow | miles | Britain | Lardner in [Odlyzko](https://www-users.cse.umn.edu/~odlyzko/doc/hallucinations.pdf); Leunig, p. 14; 2,223 million miles over some 200 million journeys, my sum | S | corrected |
| Passengers after against before | 2.3 to 2.7 by Odlyzko's counts, 4.3 by Jackman's | 4.1 on two other lines, near 9 from Leeds to Selby | times | Liverpool and Manchester, 1831, and others | Odlyzko; Jackman, pp. 527 and 590; [Mechanics' Encyclopedia 1839](https://www.gracesguide.co.uk/Engineers_and_Mechanics_Encyclopedia_1839:_Railways:_Statistics_of_Railways), whose 100 a day before is too low | S | corrected |
| An hour on the way beside an hour's wage | 0.46 riding, 0.92 walking | 1 in paid time | share of pay taken home | used for 1865 and 1912, taken over from British transport studies of today | Leunig 2005, tables 10 and 13 | S | checked |
| How travel answers its fare | -1.5 / -1.0 / -0.9 / -0.7 / -0.6 | | elasticity of kilometres to the fare or fuel, **time not in it** | Britain, 1870s / 1890 / 1920s / 1950 / 2010; with income 3.1 falling to 0.8 | Fouquet 2012, [CCCEP](https://www.cccep.ac.uk/wp-content/uploads/2015/10/DemTranspEnPol2012.pdf) | S | corrected (what it counts) |
| Everything travelled a head | 956, 4,476 miles, 353 hours; 921, 6,488, 361 | **each way counted by itself**; of the 921 work 147, shops 174, school 113 with those who bring children, on foot 200 | a year | Britain 1972; England 2014 | [National Travel Survey](https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/457752/nts2014-01.pdf) | S | corrected (what it counts) |
| **Promoting** | | | | | | | |
| Owners' part of the money | 44 / 66 / 53 | turnpikes 0, all lent | % | Trent and Mersey 1766 / Liverpool and Manchester / London and Birmingham | Forging Modernity; Jackman, p. 530; [oldrailwaystuff](https://oldrailwaystuff.com/london-and-birmingham-railway/) | S, Q | checked |
| Cost over estimate | 2.04 for six railways together | Leeds and Selby 1.6; Liverpool and Manchester 1.6 or 2.5, by which estimate one takes; lines of the 1840s about 1.5; Erie Canal 1.4 | times | 1836 against 1843, and others | Reed in Odlyzko, table 6 and text; Jackman, pp. 526-529; Hulbert | Q | corrected (range) |
| Takings over estimate | passengers 0.90, goods 0.66, all 0.80, working cost 0.70, profit 0.89 | all by line 0.60 to 1.06; lines of the 1840s 0.6 to 0.7 | times | the same six | the same | Q | checked |
| Permitted and running | 4,000 of 8,110 miles by the end of 1850; **about 60% of nearly 12,000 by 1852** | "a third never built" | miles | lines permitted 1844 to 1846; all of the Mania | Odlyzko; the third from [Wikipedia](https://en.wikipedia.org/wiki/Railway_Mania) after Casson | S | corrected |
| Chartered and built | about 55 | 50 to 70; New York 35 to 40, Connecticut 87; plank roads 65, western toll roads 40 | % | American turnpikes, 1792 to 1845 | Klein and Majewski, above, table 6 | S | checked |
| Canal dividends | mean 9.7, spread 15.7 | | % | English canals, 1825 | Ward in Bogart 2016, table 7 | Q | checked. "Many under 1 or nothing" is struck: not found in Pratt |
| Railway returns | 4.3 / 7.7 / 3.8 / 4.1 | next ten in 1854 4.2 | % | top five, 1838 / 1844 / 1850 / 1854 | Bogart 2016, table 7 | Q | checked |
| Turnpike returns | 3.9 on the debt; 15% of trusts paid none | half did not pay in full in 1834; lenders got 39% of their due at the end | % | England, 1820 to 1848 | Bogart 2016, pp. 10-13 (after Webster) and table 1 | S, Q | checked |
| Miles in receivers' hands | 40,819, near a quarter of all | 4,178 in 1900, 77,013 in 1939 | miles | American railways, 1894 | Historical Statistics, [Df964](https://hsus.cambridge.org/HSUSWeb/toc/treeTablePathIdDf964.html) | S | checked (all miles from memory) |

## Shapes and causes

**A hill is a charge on top of a charge.** On the level a good road cost 7.5 pence. Each hundredth of slope added 2.4, so at one in thirty a load cost double. The straight line is worth keeping. The 7.5 is a price, the slope is MacNeil's formula with three quarters of the cost laid to the horses' pull. The worse the road, the less a hill matters beside it.

**The gap to 1830 is at least what the file says.** `facts/ways.toml` holds its wagon against 7.5 pence and finds it at half. The 7.5 is a real price, from Leeds to London, hills and all, which the paper then takes for a good level road. So it is fair for the best trunk road, and low for most others. Nicholas Wood gave 8 for heavy goods and 12 for light. Bogart's lists of highest rates between towns give 17 to 21 pence. I would take 10, which is 3 to 4 hours of common work. By the hours that `iso-run matter --costs` prints, a wagon on gravel costs 0.8 hours a ton-mile, a boat 0.08, an early goods train 0.02 and a coach seat 0.18, all before tolls (the first reader's sums, not done again). Charged were 3 to 4, 0.8, 0.3 to 0.6 and 1.4. So every carrier is short, by four times to more than ten.

**I think one cause sits under this and under cheap locks, trams and tunnels: goods weigh too little against wages.** Steel rails were sold at the works for 230 hours of common work a ton in 1902. The game has 28 in 1900, carriage left out. Bricks at Stroud in 1778 were 28 hours a tonne against its 15. Oats at 8 to 9 pounds in 1830 are 650 to 720 hours against its 270 to 320. The lock shows it best: its hours of laying are right, and what is missing lies in brick, stone and lime. Raise those first, then see what gap is left for tolls, idle horses and the carrier's office. Do not mend each way by itself.

**Freight fell in steps.** Beside the wage, roads became a third cheaper in the eighteenth century. A canal then took off two thirds, a railway half to three quarters of what was left. In winter road rates stood half above summer's in the 1730s, a tenth to a fifth above from the 1750s to the 1790s, and 4 in a hundred above in the 1800s (40 pairs of towns): that is what a made road buys.

**What a mile costs depends on who builds it.** Around 1908 a mile of single track stood in the books at 33,000 pounds in Britain, 28,000 without what was only written up, and at 10,000 in America, with dearer hands there. As far as the first reader remembered, Americans took steep grades, tight curves, timber and cheap land, and paid later in running costs. The game has one railway.

**Hands on the spot are a quarter of the bill where stuff and land are dear,** as on American highways of 1958, and by the first reader's rough sum on British railways of 1847. In the Standedge tunnel they were two thirds at the very most, since that sum takes the greatest number of navvies for the whole two years. An engineer's count for the London and Birmingham, 20,000 men for five years, would make it more than half, and I doubt it.

**A railway's gift was time, and it went to people who had walked.** Leunig takes it that third-class travellers came from the footpath and not from the coach. Then four fifths of the hours saved by 1860 were theirs, and 93 in a hundred by 1912. So walking has to be dear in the reckoning, or railways look useless to the poor.

## Where the game asks the wrong question

1. **A bill that comes true.** A promoter walks the line and then knows its cost, but for a change of prices. Real ones were wrong by half and more, took in a third less from goods than they hoped, and earned about 4 in a hundred. I think that error, more than bad luck, is why works stopped half way and lenders took them over. The game should draw each builder's error once, keep it hidden, and let it come out piece by piece as the work goes on. Known country and a second line of the same kind should make it smaller. `DEARER` is not the place for it.

2. **Companies that count only tolls.** Most American turnpikes never paid, and that was soon known. Farmers, merchants and landowners along the road bought the shares for cheaper carting and dearer land. English trusts borrowed at 4 to 5 from neighbours, too. Among those who lay lines in the code, only the state counts what others save. A third kind of payer is missing: the people along the line, who add their own savings to the tolls. Without them roads and early canals come too late.

3. **A first look that sees only the two ends.** `promote.rs` ranks lines with a pencil by what goes between their ends, and counts from stop to stop only for the one or two that are then walked. Promoters thought the same way and were wrong: the mean journey was 10 to 15 miles on lines of a hundred. The pencil should add the hops, or lines that would live by them are never walked.

4. **A want for kilometres.** `getting_about` is counted in distance and is sated at 40,000 km a year. In forty years British journeys stayed at about 940 and hours at about 355, while distance rose by nearly half. People have an hour a day, and faster carriers turn it into distance. Let the want be hours out of the house, and let distance come out.

## Who disagrees about what

- **What road carriage cost.** Bogart's 17 to 21 pence for the 1820s are the highest rates magistrates allowed. He says charges lay close to them. Gerhold's price for Leeds to London in 1830 is 7.5, and Wood's 8 to 12. Bogart himself uses Gerhold's in his later work with Alvarez-Palau. I take 10.
- **What the Standedge canal tunnel cost.** Hadfield is given for 160,000, local histories for 123,804, and nobody explains the difference. The whole canal stands at 300,000, 396,267 or 402,653. I take the range.
- **How many rode after the first railway.** Before it Jackman has 108,000 a year from twenty coaches, a witness in Odlyzko 450 a day, an encyclopedia of 1839 only 100 a day. So one line grew 2.5, 4 or 12 times. I take 2.5 to 4.
- **How much of the Mania was built.** Casson is given for two thirds, Odlyzko says 60 in a hundred by 1852 and half by 1850. The two agree if some lines came later.
- **What canals paid.** Ward's list for 1825 has 9.7 in the mean with a very wide spread. Arnold and McCartney find 10.2 on capital in five companies. Bogart warns that those five may have been better than the rest. Earlier this page said that they thought dividends too high a measure; I did not find that.
- **What an hour of travel is worth.** Leunig's shares come from studies of our own day. Nobody measured it then.
- **Who used the third class.** Leunig has them walking before, Hawke riding outside a coach at 2.5 pence a mile. It decides what railways were worth. Leunig quotes a commission that says the poor went by wagon or on foot, and I follow him.
- **What a common hour was worth.** Clark is used throughout. Stephenson holds that building hands in London took home 20 to 30 in a hundred less before 1800, because contractors kept a part (from the first reader's notes, not opened). Then every cost in hours before 1800 would be higher by a quarter to two fifths.

## What could not be found

- What a bridge or a viaduct cost, beyond what `comparison/numbers` has already.
- Upkeep of a canal apart from its pumps, keepers and tolls. The Board of Trade's returns for 1898 would have it.
- Tons on an average goods train in Britain before 1900.
- Pollins, Hawke, Ward, Gerhold and Jackman's tables of fares at first hand: behind walls, or spoilt in scanning. They are here through Bogart, Leunig and Odlyzko.
- Who held railway shares, by trade. The paper that has it did not open.
- A yearly series of British rail prices. Only single years were found.
- Telford's Highland roads and the wage part of the Caledonian Canal. Penfold's thesis of 1979 has both in appendices 3 and 5 and was too large to open. Worth another try.
- Any lorry rate between the wars that could be set against the railway's.
- Costs of making ways in China, Africa or Latin America.
