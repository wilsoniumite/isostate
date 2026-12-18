# What matter's tables were read against

Every row of the nine tables here that carry numbers from the world (`elements.csv`, `compounds.csv`,
`minerals.csv`, `potentials.csv`, `history.csv`, `prices.csv`, `deposits.toml`, `inventions.toml` and
`materials.toml`) has a read mark: the column `read` in a CSV, the field `read` in a TOML entry. Each
mark names the witnesses that were opened for it by a code. This file says what each code stands for,
what each witness's terms allowed when they were read on 14 December 2026, and which works stood
behind the codes that cover many works. What the check found, and its rates, are on
`docs/designs/matter-sources.md`.

A witness is a source opened and read for a row. It is not the source the row was written from: the
source codes on each row (`C`, `N`, `H` and the like) name the books the numbers were remembered from
when they were written, and stay as they are. A mark's witness codes are their own, and never one of
those.

Nothing here is legal advice. The terms below are a reading of each publisher's own page on the day
named, kept so that anyone can see what the reuse rested on and look again.

## The witnesses and their terms

| code | witness | terms, as read on 14 December 2026 |
|---|---|---|
| WD | Wikidata, <https://www.wikidata.org>, read through its Query Service | Structured data released into the public domain under CC0 (<https://www.wikidata.org/wiki/Wikidata:Licensing>). No attribution is required; the mark names Wikidata and the date. |
| NBS | The NBS Tables of Chemical Thermodynamic Properties (1982, values as corrected in 1989), NIST's open release, <https://data.nist.gov/od/id/mds2-2124> (doi:10.18434/M32124) | NIST's open licence, as the release's record names it (<https://www.nist.gov/open/license>): use, copy, change and pass on, naming NIST as the source and saying what was changed. Given as is. |
| NBS500 | Selected Values of Chemical Thermodynamic Properties, NBS Circular 500 (1952) | A work of the United States government, in the public domain. |
| NBSP | Papers of the National Bureau of Standards (its Journal of Research and Circulars), <https://nvlpubs.nist.gov> and archive.org | Works of the United States government, in the public domain. |
| RH | Thermodynamic properties of minerals, USGS Bulletin 2131 (1995), <https://pubs.usgs.gov/bul/2131/report.pdf> | As USGS, below. |
| USGS | Other reports and data of the U.S. Geological Survey, <https://pubs.usgs.gov>, each named under its table below | Information written by the USGS is in the United States' public domain; the Survey asks to be credited (<https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits>). |
| DS140 | USGS Data Series 140, historical statistics for mineral and material commodities, <https://www.usgs.gov/centers/national-minerals-information-center/historical-statistics-mineral-and-material-commodities> | As USGS. |
| MR1900 | Mineral Resources of the United States, 1900 (USGS, 1901), p. 14, <https://archive.org/details/mineralresources1900dayd> | As USGS; the scan is the Internet Archive's, below. |
| LANL | Los Alamos National Laboratory's periodic table, <https://www.lanl.gov/science-engineering/periodic-table> | A page of a United States government laboratory; single facts only were taken. |
| PC | PubChem's periodic table and element records (NCBI), giving Jefferson Lab's figures, <https://pubchem.ncbi.nlm.nih.gov/periodic-table/> | Single facts, cited with the record. |
| MB | MBARI, Periodic Table of Elements in the Ocean, <https://www.mbari.org/wp-content/static/chemsensor/summary.html> | Single facts, cited with the page. |
| KD | KnowledgeDoor, Elements Handbook, quoting the conductivity tables of the Journal of Physical and Chemical Reference Data 3, supplement 1 (1974), <https://www.knowledgedoor.com> | Single facts, cited with the page and the work it quotes. |
| HOM | The Handbook of Mineralogy's sheets (Mineral Data Publishing; Mineralogical Society of America), <https://www.handbookofmineralogy.org> | Each sheet says all rights are reserved, and the site sends reproduction to the Society's permissions page. Only single facts (a hardness, a composition) were taken, as facts and with the sheet named; no sheet's text or tables are copied. |
| IMA | The IMA list of minerals (IMA CNMNC, July 2026), <https://cnmnc.units.it> | Single facts (a mineral's accepted formula), cited with the list. |
| WP | Wikipedia (CC BY-SA), the article named under its table below, with the date read | The text is under CC BY-SA 4.0 (<https://en.wikipedia.org/wiki/Wikipedia:Copyrights>); facts are not anyone's to own. Only facts were taken, each cited with the article and the date. |
| OSTI | A report of the Atomic Energy Commission on osti.gov (MLM-881, 1953), <https://www.osti.gov/biblio/4366746> | A work of the United States government. |
| NTRS | NACA's Technical Notes and NASA's handbooks on NASA's Technical Reports Server, <https://ntrs.nasa.gov> | Works of the United States government. |
| USBM | U.S. Bureau of Mines, Report of Investigations 8980 (1985), <https://stacks.cdc.gov/view/cdc/10519> | A work of the United States government. |
| NGA | National Glass Association, Glass Technical Paper FM05-12 (2023), <https://www.glass.org> | A free technical paper; single facts, cited with the paper. |
| DFT | Department for Transport, road freight statistics, table RFS0125, <https://www.gov.uk/government/statistical-data-sets/rfs01-goods-lifted-and-distance-hauled> | Open Government Licence v3.0: reuse with the source named. |
| BOOK | Books and reports out of copyright (archive.org, Project Gutenberg, Wikisource, Grace's Guide), each named under its table below | Out of copyright where they were published. The Internet Archive does not vouch for the status of what it holds and leaves the use to the reader (<https://help.archive.org/help/rights/>). |
| WEB | Other public pages of makers, museums and public agencies, each named under its table below | Single facts, cited with the page. |
| EIA | Reports of the U.S. Energy Information Administration, each named under its table below (never its historical series of energy, which gives two of the rulers: `data/rulers.toml`, eia-us-1635-1945) | Works of the United States government, in the public domain; read on 15 December 2026 through the Internet Archive's copy of the EIA's pages. |

## What was not read

No mark rests on a work behind a paywall or a library's loan. The CRC Handbook, the ASM handbooks,
the Eurocodes and the histories of technology that some rows were written from were not opened; where
one was the only way to a value, the row is marked `unchecked` and says which property was not found.
NIST's Standard Reference Data (the Chemistry WebBook, the JANAF tables) has terms of its own, apart
from the open licence above, and was not used as a witness. Archive.org's own terms page shows its text
only to a browser that runs its scripts; its help page on rights, above, was read in its place.

## The works behind USGS, BOOK, WEB and WP, by table

One line to each work a reader opened for a row of the table, with its address. Wikidata's items and
the single sheets of the reference sites with codes of their own (LANL, PC, MB, KD, HOM) are not
repeated here: the mark's code and the row name them.

### elements.csv

- Critical Mineral Resources of the United States, chapter N, Platinum-group elements (Zientek, Loferski, Parks, Schulte and Seal, 2017), <https://pubs.usgs.gov/pp/1802/n/pp1802n.pdf>
- Critical Mineral Resources of the United States, chapter O, Rare-earth elements (2017), <https://pubs.usgs.gov/pp/1802/o/pp1802o.pdf>
- Mineral commodity profiles: cadmium, USGS Open-File Report 02-238 (Butterman and Plachy, 2004), <https://pubs.usgs.gov/of/2002/of02-238/of02-238.pdf>
- Study and Interpretation of the Chemical Characteristics of Natural Water, third edition (Hem, 1985), <https://pubs.usgs.gov/wsp/wsp2254/pdf/wsp2254a.pdf>
- Tables of Thermal Properties of Gases (Hilsenrath and others, 1955), <https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular564.pdf>
- Tellurium, chapter R of Critical mineral resources of the United States, USGS Professional Paper 1802-R (Goldfarb, Berger, George and Seal, 2017), <https://pubs.usgs.gov/pp/1802/r/pp1802r.pdf>
- Template:Infobox arsenic, <https://en.wikipedia.org/wiki/Template:Infobox_arsenic>
- Template:Infobox chlorine, <https://en.wikipedia.org/wiki/Template:Infobox_chlorine>
- Template:Infobox lithium, <https://en.wikipedia.org/wiki/Template:Infobox_lithium>
- Template:Infobox sulfur, <https://en.wikipedia.org/wiki/Template:Infobox_sulfur>
- USGS Bulletin 2131, Thermodynamic properties of minerals and related substances at 298.15 K and 1 bar (10^5 pascals) pressure and at higher temperatures (Robie and Hemingway, 1995), <https://pubs.usgs.gov/bul/2131/report.pdf>

### compounds.csv

- Heats of combustion and formation of the paraffin hydrocarbons at 25° C, <https://archive.org/details/jresv34n3p263>
- Selected Values of Chemical Thermodynamic Properties, NBS Circular 500 (Rossini, Wagman, Evans, Levine and Jaffe), <https://archive.org/details/circularofbureau500ross>
- Thermodynamic properties of minerals and related substances at 298.15 K and 1 bar (10^5 pascals) pressure and at higher temperatures, U.S. Geological Survey Bulletin 2131, <https://pubs.usgs.gov/bul/2131/report.pdf>
- Thermodynamic properties of polyethylene predicted from paraffin data, <https://archive.org/details/jresv67An3p233>

### minerals.csv

- Bismuth in the United States (exclusive of Alaska and Hawaii), text to accompany map MR-22, <https://pubs.usgs.gov/mr/22/report.pdf>
- CAMEO Chemicals datasheet Boric acid, <https://cameochemicals.noaa.gov/chemical/8334>
- CAMEO Chemicals datasheet Lithium chloride, <https://cameochemicals.noaa.gov/chemical/20573>
- Critical Mineral Resources of the United States: Selenium, U.S. Geological Survey Professional Paper 1802-Q (2017), <https://pubs.usgs.gov/pp/1802/q/pp1802q.pdf>
- Critical Mineral Resources of the United States: Tellurium, U.S. Geological Survey Professional Paper 1802-R (2017), <https://pubs.usgs.gov/pp/1802/r/pp1802r.pdf>
- Gold in minerals and the composition of native gold, USGS Circular 612 (1969), <https://pubs.usgs.gov/circ/1969/0612/report.pdf>
- Mineral commodity profiles: cadmium, USGS Open-File Report 02-238, <https://pubs.usgs.gov/of/2002/of02-238/of02-238.pdf>
- National assessment of helium resources within known natural gas reservoirs, Scientific Investigations Report 2021-5085, <https://doi.org/10.3133/sir20215085>
- Oil and Gas Resources of Kansas, Kansas Geological Survey Bulletin 3 (1917, out of copyright), <https://www.kgs.ku.edu/Publications/Bulletins/3/04_petro.html>
- Oil fuel, <https://archive.org/details/oilfuel00incgoog>
- Relations between the temperatures, pressures, and densities of gases (Circular of the Bureau of Standards No. 279, 3 December 1925), <https://archive.org/details/circularofbureau279pick>
- Silver, Mineral Commodity Profiles, USGS Open-File Report 2004-1251, <https://pubs.usgs.gov/of/2004/1251/2004-1251.pdf>
- Smithsonian Physical Tables, <https://archive.org/details/smithsphystables00smitrich>
- Specific Gravity Studies of Illinois Coal, University of Illinois Engineering Experiment Station Bulletin 89, <https://archive.org/details/specificgravitys00neberich>
- The Data of Geochemistry, 5th ed., USGS Bulletin 770, <https://archive.org/details/dataofgeochemist0005fran>
- The System of Mineralogy, 6th ed, <https://archive.org/details/systemofmineralo01danarich>
- USGS Digital Spectral Library splib05a, USGS Open-File Report 03-395 (Clark and others 2003), sample descriptions Illite IMt-1 and Illite GDS4, <https://pubs.usgs.gov/of/2003/ofr-03-395/DESCRIPT/M/illite_imt1.html>
- Wood Handbook: Wood as an Engineering Material, Centennial Edition (General Technical Report FPL-GTR-190), <https://archive.org/details/wood-handbook>

### history.csv

- Copper, <https://en.wikipedia.org/w/index.php?title=Copper&oldid=1389932151>
- Cupellation, <https://en.wikipedia.org/w/index.php?title=Cupellation&oldid=1388764296>
- Gold, <https://en.wikipedia.org/w/index.php?title=Gold&oldid=1390615706>
- Kongl. Vetenskaps-Academiens Handlingar for 1824, vol. 12 (Stockholm, 1824): J. Berzelius, Undersokning af flusspatssyran och dess markvardigaste foreningar, <https://archive.org/details/per_kungl-svenska-vetenskapsakademiens-handlingar_kongl-vetenskaps-academiens-handling_1824_12>
- Magnesium, <https://en.wikipedia.org/w/index.php?title=Magnesium&oldid=1389725678>
- Metal prices in the United States through 2010, Scientific Investigations Report 2012-5188, copper chapter by D. L. Edelstein, <https://pubs.usgs.gov/sir/2012/5188/sir2012-5188.pdf>
- Mineral commodity profiles: silver, Open-File Report 2004-1251, <https://pubs.usgs.gov/of/2004/1251/2004-1251.pdf>
- Radium, <https://en.wikipedia.org/w/index.php?title=Radium&oldid=1388383042>
- Silicon, <https://en.wikipedia.org/w/index.php?title=Silicon&oldid=1386715773>
- Silver, <https://en.wikipedia.org/w/index.php?title=Silver&oldid=1382710933>
- Sur le radium metallique, <https://archive.org/details/ComptesRendusAcademieDesSciences0151>
- Timeline of chemical element discoveries, pre-modern table, <https://en.wikipedia.org/w/index.php?title=Timeline_of_chemical_element_discoveries&oldid=1390171005>

### prices.csv

- Guinea (coin) and Gold standard, <https://en.wikipedia.org/wiki/Guinea_(coin)> and <https://en.wikipedia.org/wiki/Gold_standard>
- Historical statistics for mineral and material commodities in the United States, Data Series 140, copper workbook (last modified 27 June 2023) and iron and steel workbook, <https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/ds140-copper-2020.xlsx>
- Historical statistics for mineral and material commodities in the United States, Data Series 140, gold workbook (last modified 20 November 2023) and iron and steel workbook, <https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/ds140-gold-2022.xlsx>
- Historical statistics for mineral and material commodities in the United States, Data Series 140, iron and steel workbook (last modified 29 June 2023), <https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/ds140-iron-steel-2021.xlsx>
- Historical statistics for mineral and material commodities in the United States, Data Series 140, tin workbook (last modified 27 March 2024) and iron and steel workbook, <https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/ds140-tin-2021.xlsx>
- Iron and steel in the industrial revolution, <https://archive.org/details/ironsteelinindus00asht_0>
- Metal prices in the United States through 2010, Scientific Investigations Report 2012-5188, <https://pubs.usgs.gov/sir/2012/5188/sir2012-5188.pdf>
- Mineral resources of the United States, 1900, <https://doi.org/10.3133/70175770>
- The English brass and copper industries to 1800, <https://archive.org/details/englishbrasscopp0000henr>
- The natural history of Cornwall, <https://archive.org/details/naturalhistoryc00borl>

### deposits.toml

Read on 15 December 2026 for the coals, the iron ores and the types of the 1993 grade-tonnage data (`docs/designs/matter-crust.md`, "Readings from their sources"):

- USGS: P. Averitt, Coal resources of the United States, January 1, 1974, U.S. Geological Survey Bulletin 1412 (1975): the summary table, p. 36 (by rank), p. 37 (by thickness of overburden), table 9 (the world's original coal in the ground, 16,620 billion short tons) and its factors of heat by rank, <https://pubs.usgs.gov/bul/1412/report.pdf>
- USGS: P. Averitt, Coal resources of the United States, January 1, 1967, U.S. Geological Survey Bulletin 1275 (1969), the earlier edition, read as a check (pp. 7, 21, 34-37, table 8), <https://pubs.usgs.gov/bul/1275/report.pdf>
- USGS: V. E. Swanson and others, Collection, chemical analysis, and evaluation of coal samples in 1975, U.S. Geological Survey Open-File Report 76-468 (1976), table 4A (moisture and ash by rank, as received), <https://pubs.usgs.gov/of/1976/0468/report.pdf>
- USGS: Iron-ore resources of the United States including Alaska and Puerto Rico, 1955, U.S. Geological Survey Bulletin 1082-C, pp. 71-78 (the bedded ores: the taconite's 27 per cent iron, the Birmingham district, the Lake Superior ranges' depths) and the table of resources (the siderite of Ohio and the Appalachians), <https://pubs.usgs.gov/bul/1082c/report.pdf>
- USGS: Mineral deposit models, U.S. Geological Survey Bulletin 1693 (Cox and Singer, editors, 1986), HTML edition: the descriptive models of Superior Fe (34a), oolitic ironstones (34f), Bushveld Fe-Ti-V (3), podiform chromite (8a, 8b), Kuroko massive sulfide (28a), and the grade and tonnage models of porphyry Cu (figures 51 and 52), major and minor podiform chromite (figures 24 and 25), Superior and Algoma Fe and oolitic ironstones, <https://pubs.usgs.gov/bul/b1693/html/>
- USGS: D. A. Singer, D. L. Mosier and W. D. Menzie, Digital grade and tonnage data for 50 types of mineral deposits, U.S. Geological Survey Open-File Report 93-280 (1993), as the snapshot `data/open/ofr93_280.csv` holds it (its matched sets' median tonnage and chief grade), <https://pubs.usgs.gov/of/1993/ofr-93-0280/of93-0280.pdf>
- Opened and not used: Wikipedia's "Sub-bituminous coal" and "Lignite" (read 15 December 2026), which do not say whether sub-bituminous coal is counted as brown coal; Bulletin 1082-C gives no depth for the taconite as a type and no typical deposit; the grade-tonnage medians of oolitic ironstones are in figures the HTML edition does not hold. Not opened: the Royal Commissions on coal of 1871 and 1905, and the Mineral Commodity Summaries' world resources of iron ore.

Read on 15 December 2026 for oil and gas (`oil field`, `natural gas field`; `docs/designs/matter-crust.md`, "Readings from their sources"):

- BOOK: J. F. Carll, The geology of the oil regions of Warren, Venango, Clarion and Butler counties, Second Geological Survey of Pennsylvania, report of progress III (1880), pp. 256, 421-426 (the Drake well's 70 feet, the gravel pits of 1877, the first wells' little water), the text at <https://distantreader.org/stacks/trust/uc2/uc2_ark+=13960=t6f18tt4g.txt>
- WP: "Fredonia Gas Light Company" (William Hart's well of 1821, about 27 feet), <https://en.wikipedia.org/wiki/Fredonia_Gas_Light_Company>; beside it, not a witness, the AAPG's abstract by G. and E. Lash (2014), which quotes the Fredonia Censor's 27 feet and dates the well 1825, <https://www.searchanddiscovery.com/abstracts/html/2014/90189ace/abstracts/1837977.html>
- USGS: U.S. Geological Survey World Petroleum Assessment 2000, description and results, Digital Data Series 60, executive summary and table ES-1 (the world's oil and gas, produced, reserves, reserve growth and undiscovered), <https://pubs.usgs.gov/dds/dds-060/chaps/ES.pdf>
- EIA: International Energy Outlook 2008, "Defining the limits of oil production" (conventional crude oil and lease condensate initially in place, about 9 trillion barrels; the recovery factor engineers cite), <http://web.archive.org/web/2009/http://www.eia.doe.gov/oiaf/ieo/oilproduction.html>
- Opened and not used: Carll's report gives no figure for the first wells' water; USGS Circular 1118 (1995)'s pages give undiscovered oil and gas only, so no split by depth of what was there before working; no open source opened gives oil or gas by depth counting produced and remaining, a recovery factor for gas, a part offshore, or a typical field's size.

Read on 11 and 14 December 2026:

- A preliminary deposit model for lithium brines, U.S. Geological Survey Open-File Report 2013-1006, <https://pubs.usgs.gov/of/2013/1006/OF13-1006.pdf>
- Analyses of lignites and associated rocks from the Fort Union region, North Dakota and Montana, <https://pubs.usgs.gov/of/1989/0285/report.pdf>
- Critical mineral resources of the United States, Professional Paper 1802, chapter K, Lithium, <https://pubs.usgs.gov/pp/1802/k/pp1802k.pdf>
- Descriptive model of salt-dome sulfur and contained-sulfur model for salt-dome sulfur, <https://pubs.usgs.gov/of/1992/0403/report.pdf>
- Geologic map of the Keweenaw Peninsula and adjacent area, Michigan (the accompanying text), <https://pubs.usgs.gov/imap/2696/report.pdf>
- Global pegmatite-hosted lithium, cesium, and rubidium resources: A dataset for grade and tonnage modeling, <https://pubs.usgs.gov/publication/70276446>
- Grade and tonnage model of Sn veins (model 15b), <https://pubs.usgs.gov/bul/b1693/html/bull34kz.htm>
- Iron-ore resources of the United States including Alaska and Puerto Rico, 1955, U.S. Geological Survey Bulletin 1082-C, <https://pubs.usgs.gov/bul/1082c/report.pdf>
- Mineral deposit models, <https://pubs.usgs.gov/bul/b1693/html/bull1nzi.htm>
- Mineral deposit models, U.S. Geological Survey Bulletin 1693, <https://pubs.usgs.gov/bul/b1693/html/bull1bcl.htm>
- Mineral deposit models, U.S. Geological Survey Bulletin 1693 (Cox and Singer, editors), grade and tonnage model of sediment-hosted Cu, model 30b, <https://pubs.usgs.gov/bul/b1693/html/bull6c39.htm>
- Mineral deposit models, U.S. Geological Survey Bulletin 1693 (D.P. Cox and D.A. Singer, eds., 1986): Grade and tonnage model of Comstock epithermal veins, by D.L. Mosier, D.A. Singer and B.R. Berger, <https://pubs.usgs.gov/bul/b1693/html/bull4l83.htm>
- Mineral deposit models, U.S. Geological Survey Bulletin 1693, grade and tonnage model of Creede epithermal veins (25b), D.L. Mosier, T. Sato and D.A. Singer, <https://pubs.usgs.gov/bul/b1693/html/bull10tv.htm>
- Mineral deposit models, U.S. Geological Survey Bulletin 1693, model 25b, figure 111 (https://pubs.usgs.gov/bul/b1693/images/1693_111.gif). Also model 22c, figure 91 (https://pubs.usgs.gov/bul/b1693/images/1693_91.gif). U.S. Geological Survey, 1986, <https://pubs.usgs.gov/bul/b1693/images/1693_111.gif>
- Mineral deposit models, U.S. Geological Survey Bulletin 1693, model 30b, grade and tonnage model of sediment-hosted Cu, <https://pubs.usgs.gov/bul/b1693/images/1693_155.gif>
- Natural Gas Compositional Analyses Dataset of Gases from United States Wells, <https://doi.org/10.5066/P9TR93E3>
- no open witness found, <https://pubs.usgs.gov/fs/2014/3104/pdf/fs2014-3104.pdf>
- Outlines of the Geology of England and Wales, part I, <https://geology.19thcenturyscience.org/books/1822-Conybeare-Geology/PDFpages/1822-Conybeare-0333.pdf>
- Platinum-group elements, chapter N of Critical mineral resources of the United States, U.S. Geological Survey Professional Paper 1802, <https://pubs.usgs.gov/pp/1802/n/pp1802n.pdf>
- Preliminary contained material model of limestone (model 32g), by G.J. Orris, in Industrial minerals deposit models: grade and tonnage models, G.J. Orris and J.D. Bliss (eds.), U.S. Geological Survey Open-File Report 92-437, 1992, <https://pubs.usgs.gov/of/1992/0437/report.pdf>
- Quality of economically extractable coal beds in the Gillette coal field as compared with other Tertiary coal beds in the Powder River basin, Wyoming and Montana, U.S. Geological Survey Open-File Report 2002-174, <https://pubs.usgs.gov/of/2002/ofr-02-0174/>
- Reconnaissance investigation of high-calcium marble in the Beaver Creek area, St. Lawrence County, New York, <https://pubs.usgs.gov/circ/1978/0774/report.pdf>
- U.S. Geological Survey Bulletin 1693, HTML edition, list of grade-tonnage models, and Open-File Report 93-280's list of types, <https://pubs.usgs.gov/bul/b1693/html/>
- Vanadium, chapter U of Critical mineral resources of the United States, U.S. Geological Survey Professional Paper 1802, <https://pubs.usgs.gov/pp/1802/u/pp1802u.pdf>
- What are the types of coal? (USGS frequently asked questions), <https://www.usgs.gov/faqs/what-are-types-coal>

### inventions.toml

- Air conditioning, <https://en.wikipedia.org/w/index.php?title=Air_conditioning&oldid=1390775247>
- Arithmometer, <https://en.wikipedia.org/wiki/Arithmometer>
- BEA Depreciation Estimates, table of rates of depreciation, service lives, declining-balance rates and Hulten-Wykoff categories, <https://apps.bea.gov/national/pdf/BEA_depreciation_rates.pdf>
- Bicycle performance, <https://en.wikipedia.org/wiki/Bicycle_performance>
- Boulton and Watt: 1785 Whitbread Engine, <https://www.gracesguide.co.uk/Boulton_and_Watt:_1785_Whitbread_Engine>
- Broadcasting, <https://en.wikipedia.org/wiki/Broadcasting>
- Bus, <https://en.wikipedia.org/wiki/Bus>
- Calder Hall nuclear power station, <https://en.wikipedia.org/wiki/Calder_Hall_nuclear_power_station>
- Cathode ray tube, <https://en.wikipedia.org/w/index.php?title=Cathode_ray_tube&oldid=1390208951>
- Charles G. Harper, Stage-coach and Mail in Days of Yore, vols. 1 and 2, <https://www.gutenberg.org/ebooks/58667>
- Count me in (Journeys of Innovation), <https://www.uspto.gov/learning-and-resources/journeys-innovation/historical-stories/count-me>
- Deep learning, <https://en.wikipedia.org/wiki/Deep_learning>
- Diesel engine, <https://en.wikipedia.org/w/index.php?title=Diesel_engine&oldid=1390389691>
- Domestic road freight activity (RFS01), table RFS0112, <https://assets.publishing.service.gov.uk/media/6a0712db97000cb6073e4ebf/rfs0112.ods>
- Domestic road freight activity (RFS01), table RFS0125, percentage empty running and loading factor by type and weight of vehicle, <https://assets.publishing.service.gov.uk/media/6a0712ddc0cc74b4523e4ed7/rfs0125.ods>
- Encyclopaedia Britannica, 11th edition (1911), vol. 9, Electricity Supply, part I by J. A. Fleming, pp. 194 and 196, and part II by E. Garcke, p. 200, <https://en.wikisource.org/wiki/1911_Encyclop%C3%A6dia_Britannica/Electricity_Supply>
- ENIAC, <https://en.wikipedia.org/wiki/ENIAC>
- Environmental performance of shared micromobility and personal alternatives using integrated modal LCA, <https://arxiv.org/pdf/2103.04464>
- Feature film, <https://en.wikipedia.org/w/index.php?title=Feature_film&oldid=1388971132>
- Follow-up of the preparatory study for Ecodesign and Energy Label for household washing machines and household washer dryers, final report (EUR 28807 EN, doi:10.2760/954441), <https://susproc.jrc.ec.europa.eu/product-bureau/sites/default/files/contentype/product_group_documents/1581684906/JRC28807_WASH_Explanatory-notes_20171206g.pdf>
- History of penicillin, <https://en.wikipedia.org/w/index.php?title=History_of_penicillin&oldid=1376463778>
- History of the steam engine, <https://en.wikipedia.org/wiki/History_of_the_steam_engine>
- Holborn Viaduct power station, <https://en.wikipedia.org/w/index.php?title=Holborn_Viaduct_power_station&oldid=1388124700>
- New York Subway Car 3352, <https://collections.trolleymuseum.org/items/28>
- Original Papers on Dynamo Machinery and Allied Subjects, <https://distantreader.org/stacks/trust/uc2/uc2_ark+=13960=t6xw4988g.txt>
- Patrick Bell, <https://en.wikipedia.org/wiki/Patrick_Bell>
- Pearl Street Station, <https://en.wikipedia.org/wiki/Pearl_Street_Station>
- Phonograph record, <https://en.wikipedia.org/w/index.php?title=Phonograph_record&oldid=1389716198>
- Post Office Reform: its Importance and Practicability, <https://archive.org/details/ldpd_6404201_000>
- Radio broadcasting, <https://en.wikipedia.org/wiki/Radio_broadcasting>
- Regency TR-1, <https://en.wikipedia.org/w/index.php?title=Regency_TR-1&oldid=1371895559>
- Richmond Union Passenger Railway, <https://en.wikipedia.org/wiki/Richmond_Union_Passenger_Railway>
- Site of the First Telephone Exchange, <https://www.nps.gov/subjects/nationalhistoriclandmarks/site-of-the-first-telephone-exchange.htm>
- Stagecoach, <https://en.wikipedia.org/w/index.php?title=Stagecoach&oldid=1390361604>
- Standard Handbook for Electrical Engineers, 1922 edition, <https://archive.org/details/standardhandbook00fowluoft>
- Storytelling, <https://en.wikipedia.org/w/index.php?title=Storytelling&oldid=1390055479>
- Strowger switch, <https://en.wikipedia.org/w/index.php?title=Strowger_switch&oldid=1390745279>
- Submarine communications cable, <https://en.wikipedia.org/wiki/Submarine_communications_cable>
- Submarine Telegraphs, <https://archive.org/details/submarinetelegra00brig>
- Television set, <https://en.wikipedia.org/w/index.php?title=Television_set&oldid=1390499683>
- The History of the Post Office from its Establishment down to 1836, <https://archive.org/details/thehistoryofthep38328gut>
- The Story of the Kelly Gang, <https://en.wikipedia.org/w/index.php?title=The_Story_of_the_Kelly_Gang&oldid=1388140043>
- Thomas Tilling Limited, <https://collection.sciencemuseumgroup.org.uk/people/ap25096>
- Timeline of the telephone, <https://en.wikipedia.org/w/index.php?title=Timeline_of_the_telephone&oldid=1362971787>
- Tram, <https://en.wikipedia.org/wiki/Tram>
- Travelling Post Office, <https://en.wikipedia.org/wiki/Travelling_Post_Office>
- Uniform Penny Post, <https://en.wikipedia.org/wiki/Uniform_Penny_Post>
- Vehicle Useful Life Benchmarks, <https://www.oregon.gov/ODOT/RPTD/RPTD%20Document%20Library/Vehicle-Useful-Life-Benchmarks.pdf>
- Washing machines' intensity of use (Product lifespans, Circularity Metrics Lab), <https://www.eea.europa.eu/en/circularity/sectoral-modules/product-lifespans/evolution-in-the-average-number-of-washing-cycles-per-washing-machine-in-eu-intensity-of-use>
- Washing machines, Energy Efficient Products, <https://energy-efficient-products.ec.europa.eu/product-list/washing-machines_en>
- Watt steam engine, <https://en.wikipedia.org/wiki/Watt_steam_engine>
- X-ray, <https://en.wikipedia.org/w/index.php?title=X-ray&oldid=1390732316>

### materials.toml

- 2024 aluminium alloy, opening section, <https://en.wikipedia.org/wiki/2024_aluminium_alloy>
- A Manual of Civil Engineering, 18th ed, <https://archive.org/details/civilengmanualof00rankrich>
- A Manual of Civil Engineering, fourteenth edition, <https://archive.org/details/manualofcivil00rankrich>
- A Treatise on Masonry Construction, tenth edition, <https://archive.org/details/cu31924015384427>
- Brick, <https://en.wikipedia.org/wiki/Brick>
- Building Construction and Superintendence, Part I, Masons' Work, 9th ed, <https://archive.org/details/buildingconstruc01kidduoft>
- Calcium hydroxide, infobox (Density), <https://en.wikipedia.org/wiki/Calcium_hydroxide>
- Cellulose fiber, section Mechanical properties (table, flax), <https://en.wikipedia.org/wiki/Cellulose_fiber>
- Ceramic (Hard Ferrite) Magnets, <https://www.dextermag.com/products/permanent-magnets/ceramic-magnets/>
- Circular of the Bureau of Standards no. 101, Physical Properties of Materials (2nd edition, 1924), <https://archive.org/details/circularofbureau1012unse>
- Cleaves and Hiegel (1942), RP1472, Summary p. 666
- Comparison of Fatigue Strengths of Bare and Alclad 24S-T3 Aluminum-alloy Sheet Specimens Tested at 12 and 1000 Cycles per Minute (NACA TN 2231), <https://ntrs.nasa.gov/citations/19930082872>
- Compressive Stress-strain Properties of 2024-T3 Aluminum-alloy Sheet at Elevated Temperatures (NACA TN 3853), <https://ntrs.nasa.gov/citations/19930084619>
- Concrete Properties Considerations (chapter E-1, Best Practices in Dam and Levee Safety Risk Analysis), <https://www.usbr.gov/damsafety/Risk/BestPractices/Chapters/E1-ConcretePropertiesConsiderations.pdf>
- Concrete, section on strength, <https://en.wikipedia.org/wiki/Concrete>
- Fire brick, <https://en.wikipedia.org/wiki/Fire_brick>
- Glass Technical Paper FM05-12 (2023)
- Gray iron, table Properties of ASTM A48 classes of gray iron (citing Schweitzer 2003, p. 73), <https://en.wikipedia.org/wiki/Gray_iron>
- High-Temperature Properties of Magnesia-Refractory Brick Treated With Oxide and Salt Solutions, <https://stacks.cdc.gov/view/cdc/10519>
- Lead, section on physical properties, <https://en.wikipedia.org/wiki/Lead>
- Magnet, <https://en.wikipedia.org/wiki/Magnet>
- Materials Data Handbook: Titanium 6Al-4V (NASA CR-123775, May 1972), <https://ntrs.nasa.gov/citations/19720022814>
- Mechanics of Materials (1907 edition), <https://archive.org/details/mechanicsofmater00merriala>
- Physical and Mechanical Properties of Typical Soda Lime Float Glass, Glass Technical Paper FM05-12 (2023), <https://www.glass.org/sites/default/files/2023-07/FM05-12_2023_Physical_Mechanical_Properties_Typical_Soda_Lime_Float_Glass.pdf>
- Physical Properties of Permanent Magnet Materials, <https://www.allianceorg.com/pdfs/PhysicalPropertiesofMagnets.pdf>
- Physical Properties of PVC & CPVC Pipe, <https://www.spearsmfg.com/IP-4/03%20Physical%20Properties%20of%20PVC%20&%20CPVC%20Pipe.pdf>
- Polyvinyl chloride, <https://en.wikipedia.org/wiki/Polyvinyl_chloride>
- Properties of concrete (opening section), <https://en.wikipedia.org/wiki/Properties_of_concrete>
- Properties of high-purity iron (Research Paper RP1472), Journal of Research of the National Bureau of Standards, vol. 28, May 1942, pp. 643-667, <https://nvlpubs.nist.gov/nistpubs/jres/28/jresv28n5p643_A1b.pdf>
- Reinforced concrete, <https://en.wikipedia.org/wiki/Reinforced_concrete>
- Relation of the High-Temperature Treatment of High-Speed Steel to Secondary Hardening and Red Hardness, <https://nvlpubs.nist.gov/nistpubs/ScientificPapers/nbsscientificpaper395vol16p521_A2b.pdf>
- Steel, <https://en.wikipedia.org/wiki/Steel>
- Strength of glass, <https://en.wikipedia.org/wiki/Strength_of_glass>
- The Mechanical Engineer's Pocket-Book, first edition, <https://archive.org/details/mechengineerpock00kentrich>
- The Mechanical Engineers' Pocket-Book (1916 edition), <https://archive.org/details/mechengpockbook00kentrich>
- The Metallography and Heat Treatment of Iron and Steel, <https://archive.org/details/metallographyhea00sauvrich>
- The Textile Fibres (1913 edition), <https://archive.org/details/textilefibresphy00mattrich>
- The Textile Fibres (1913 edition), <https://archive.org/details/textilefibresth01mattgoog>
- Ultimate tensile strength, table Typical properties for annealed elements (citing Howatson, Lund and Todd, Engineering Tables and Data, p. 41), <https://en.wikipedia.org/wiki/Ultimate_tensile_strength>
- Wood Handbook: Wood as an Engineering Material, FPL-GTR-190, <https://archive.org/details/wood-handbook>
- Young's modulus, <https://en.wikipedia.org/wiki/Young%27s_modulus>

### reach.toml's cable tool and the care of oil wells, and the keys oil_burner and gas_main (capability.rs)

Read on 15 December 2026 for oil and gas by their dated ways (`docs/designs/matter-fuels-1860.md`).

- Report on the Production, Technology, and Uses of Petroleum and its Products (S. F. Peckham, Tenth Census of the United States, vol. 10, 1884), pp. 102, 139-140, 143-147, <https://archive.org/details/reportonproducti00peck>
- Sketches in Crude-Oil (J. J. McLaurin, 1896), chapter II's table of production, prices and wells completed, 1859-1896, <https://www.gutenberg.org/ebooks/53672>
- Liquid Fuel for Mechanical and Industrial Purposes (E. A. Brayley Hodgetts, 1890), chapters I to XII, <https://archive.org/details/liquidfuelforme00hodggoog>
- Liquid Fuel and its Combustion (W. H. Booth, 1903), chapters I to III, <https://archive.org/details/liquidfuelitscom00bootuoft>
- System for conveying and utilizing gas under pressure (G. Westinghouse, US patent 301,191, 1 July 1884), <https://patents.google.com/patent/US301191A/en>
- Pennsylvania natural gas (American Oil and Gas Historical Society), <https://aoghs.org/oil-almanac/pennsylvania-natural-gas/>
- The Popular Science Monthly, vol. 38 (1890-91), p. 598 (the scan's page 616), on Wikisource, <https://en.wikisource.org/wiki/Page:Popular_Science_Monthly_Volume_38.djvu/616>
