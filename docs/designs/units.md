# The goods' units: what a load of each good weighs

Every good has a unit, a load, and says what it weighs: `unit_t` in tonnes, or `no_mass` with the reason it has none and what its unit is instead. A good has one or the other, never both. The core keeps them as `Content::unit_t` and `Content::no_mass` (`crates/isostate-core/src/content.rs`), read from each good's line by `tree.rs`.

## What was decided, and why

**Grain sets the scale.** The needs say a head eats 1.0 of food a month at subsistence, and a unit of grain is 1.0 of food. So a unit of grain is a month's bread grain for one. In 18th-century England a person ate about a quarter of wheat a year, and a quarter weighed about 480 lb (eight bushels of 60 lb), so a month's is 40 lb, **18.1 kg**. The quarter a head a year is Charles Smith's figure of the 1760s, remembered and not read at the page. It is checked against a source read: at 1,520 kcal a pound of wheat, of which 0.6189 reaches the mouth after milling and losses (Harris, Floud and Hong 2015, tables 5 and 12), 40 lb gives 1,237 kcal a day for a month, a bare subsistence of bread.

**Every carted good weighs its `weight` times grain's.** `weight` is what a load costs to cart beside a load of grain; freight and the canals read it (`econ.rs`, `land.rs`, `firms.rs`, `canals.rs` and others). Read as mass, it kept mass through most of the old recipes within a factor of two (charcoal 28 per cent of its wood, iron 3.6 times its weight in ore, lime 43 per cent of its stone). So a carted good's `unit_t` is its `weight` times 0.0181 t, and in the content of today the rule holds the other way too: every good of the 300 with a mass has `weight` equal to its `unit_t` over grain's, to two figures.

**Where `weight` is not a load, a good has `no_mass`.** Five do: services (a hand-month of shop, trade and office work), care (nursing and doctoring, 0.8 of a hand-month a unit), building work (put up where it stands), town gas (piped, the gas of 1.2 units of coal) and electricity (by wire, what a station makes of 1.1 units of coal).

**Never a unit read from a price.** Before the units, the size of a unit was guessed from its price and a labourer's wage, which made the old game's steel before the converter look 50 times Britain's a head. At the unit from its recipes it was about Britain's ([ladders.md](ladders.md), "Britain's steel before the converter", has Britain's). A unit comes from the needs, the recipes and carting, and the prices must then agree with it.

## Where the units are written

- The tree's 30 goods: `data/content.toml`, on each good's line, with the reasoning in the comment that follows the list ("Units").
- The six trial goods and the 264 export goods: `data/matter/content.toml`, on each line.
- Matter's units in a load for the 264: `data/matter/markets.csv`, column `amount_per_load`.

## Who reads them

No rule of play. Freight reads `weight`. The units are read by:

- the Goods screen, which shows a load in kilograms (`crates/isostate-viewer/src/goods_list.rs`, `unit_kg`), and every screen that shows tonnes ([screens.md](screens.md): "A quantity is in tonnes, or in the thing's own count");
- the facts of a watched run, which weigh the builders' materials (`wants::note_month`);
- the compile, which writes a good's `weight` from its `unit_t` ([matter-compile.md](matter-compile.md));
- the tests: `crates/isostate-core/tests/units.rs` holds that every good has a unit or a reason, never both, under every stage, the game's rules and stage 0 alone, and that grain's unit is 40 lb and a month's food; `crates/isostate-matter/tests/core_bridge.rs` fails if a good has neither.

## The units and the 300 goods

[goods.md](goods.md) found that 71 goods weigh more than what goes into them, and that 234 of the 264 export goods weigh the same a load. The two are linked.

All 234 have `unit_t = 0.0181`, grain's 18.1 kg. For 112 of them that is true: they are matter goods counted by the kilogram, and a load is 18.1 kg of them. For the other 122, all products, a load is a count in matter's own unit (68 of them a single piece: a dye, a furnace lining, an arch, a spanning floor; 8 cloths at 16 of matter's units), and 18.1 kg was written in place of their mass. Their freight and their tonnes on the screens are made up.

So some of the 71 are the unit's fault, not the recipe's. Others are honest. Matter's rows take air and water free: sulphur dioxide is made of 9.06 kg of sulphur and the oxygen of the air, and weighs 18.1 kg. Brickwork and concrete take water. The rest are the export's folds: lead, tin and antimony made from coal and coke because the fold lost their ore.

For piece 3 of goods.md this means: give every good its real mass a load from matter (a piece's mass from its template), then check mass with matter's free inputs counted, and refuse only what is still heavier than its inputs.

## Recipes that did not keep mass in the old tree

These are the old cards' faults, still in `data/content.toml` where the Matter world does not replace them: paper (9 kg from 1.1 kg of rags), rails rolled of steel and the tool factory's tools (each counts a better good as more of the old), and machinery (22 kg from 214 kg of timber, iron and tools in 1750, from 11 kg of steel in 1900). And every works' materials fall with its skill, so a card that balances when new makes mass from nothing when learnt ([matter-compile.md](matter-compile.md), "What must stay true").

## Grain today

In the Matter world grain is cereal alone. Meat (`m1698`), milk (`m1699`) and preserved meat (`m1705`) are goods of their own, each also in loads of 18.1 kg, and each serves food by its calories over a ration of grain: a ration is 49.232 Mcal (four fifths of 18.1 kg at 3.4 Mcal a kilogram), a load of fresh meat 45.25 Mcal, of milk 11.765, of preserved meat 48 ([data/matter/README.md](../../data/matter/README.md), "Farm bills"). The needs' 1.0 of food a month is still a ration.

## Britain's make a head, a ruler

What Britain made a head a year, in kilograms, to read beside a run. History is a ruler here, never a test. Matter's bridge draws a run's make a head over these, given as a CSV of good, year, the game's mean, least and greatest kilograms and Britain's (`crates/isostate-matter/examples/core_bridge.rs`, `--heads FILE`).

| good | about 1760 | 1800 | 1850 | 1900 |
|---|---|---|---|---|
| coal | 833 | 1,430 | 2,990 | 6,150 |
| pig iron | about 4 | 25 | 116 (83 to 150) | 250 |
| steel | 0.33 | not read | at most 2.4 | 136 |
| raw cotton | 0.14 | 2.3 | 12.8 | 19.9 (17.9 to 22.2) |
| all food, in loads of grain's 18.1 kg | 410 | 435 | 441 | 524 |

How each was read:

- *People*: Great Britain, 8.0 million about 1760 ([ladders.md](ladders.md), after Wrigley and Webster); 10.48 million in 1801, 20.79 million in 1851 and 36.56 million in 1901, the sums of England's, Wales's and Scotland's censuses (Wikipedia, "Demographics of" England, Wales and Scotland).
- *Coal*: Our World in Data's series for the United Kingdom in terawatt-hours (after Fouquet, from Flinn before 1830 and Church after), turned to tonnes at 6.97 TWh a million tonnes, the factor that makes 1913 the 287 Mt the British Geological Survey gives: 6.7 Mt in 1760, 15.0 in 1800, 62.2 in 1850, 225 in 1900. The factor is assumed constant.
- *Iron*: about 1760, England's pig iron in the 1740s, 26,500 t a year (Munro, after Hammersley, Hyde and Riden), over England and Wales in 1761: a floor; finery bar iron passed 21,000 tons in the mid 1760s (King). 1806 stands for 1800: 250,000 tons of coke pig and 7,800 of charcoal pig (Tylecote, in Wikipedia, "Industrial Revolution"). 1850: Riden's means of 1.73 Mt a year in the 1840s and 3.11 in the 1850s, read in Munro; their middle, with the two as the range. 1900: 9.0 million tons (Hansard, 25 May 1911).
- *Steel*: 1760 and 1850 from [ladders.md](ladders.md) (Evans 2011: above 2,600 tons by the end of the 1750s; Barraclough: not more than 50,000 tons in 1850); 1900: 4.9 million tons (Hansard, 25 May 1911).
- *Cotton*: the fibre only: 52 million lb in 1800 and 588 million in 1850 (Wikipedia, "Industrial Revolution"); for 1900, between the net imports of 1883 to 1887, 1,444 million lb a year, and of 1903 to 1907, 1,786 (Hansard, 15 October 1908), taken as 1,600. Wool and linen were not read.
- *Food*: England and Wales's calories a head a day, Floud and others' estimate A as Harris, Floud and Hong corrected it (2015, table 1): 2,327 in 1750, 2,472 in 1800, 2,504 in 1850 and 2,977 in 1909 to 1913, over the 1,237 kcal a day of a load of grain eaten in a month. Of the 2,327 in 1750, 1,502 came from England's own cereals and pulses.
- Coal in homes: some 22 million tons in England in the 1860s, about a tonne a head, and two thirds of all coal to industry (Church, in Clark and Jacks 2004).
- No series of Britain's timber or firewood was found.

## Sources

Read on 11 December 2026:

- Clark, G. and Jacks, D. (2004 draft). "Coal and the Industrial Revolution, 1700-1869." University of California, Davis. https://faculty.econ.ucdavis.edu/faculty/gclark/210a/readings/Coal2004-final-Jacks.pdf (p. 20: domestic coal in England in the 1860s, after Church 1987; 65 per cent of coal to industry).
- Harris, B., Floud, R. and Hong, S. C. (2015). "How many calories? Food availability in England and Wales in the 18th and 19th centuries." *Research in Economic History* 31. Tables 1, 2, 5 and 12. https://strathprints.strath.ac.uk/50435/
- Hansard. Written answer, "Pig Iron (Output)", 25 May 1911, vol. 26 cc583-5W (pig iron and crude steel of the United Kingdom, 1880 to 1910). Commons, "Consumption of Raw Cotton", 15 October 1908 (net imports, million lb). https://api.parliament.uk/historic-hansard/
- King, P. W. Thesis, chapter 6, "The Production of the Iron Industry" (bar iron in England and Wales's fineries). Archaeology Data Service, arch-405-1.
- Munro, J. Lecture notes on the iron industry, University of Toronto (`09ironrv.pdf`): England's pig iron by decade to the 1740s, after Hammersley (1973), Hyde (1977) and Riden (1977).
- Our World in Data. "Coal production by country" (United Kingdom; after Fouquet, from Flinn and Church). https://ourworldindata.org/grapher/coal-production-by-country
- Wikipedia: "Coal mining in the United Kingdom" (1913, 287 Mt, after the British Geological Survey); "Industrial Revolution" (iron after Tylecote 1992; raw cotton); "Demographics of England", "of Wales", "of Scotland".

Remembered, not read: Charles Smith's quarter of wheat a head a year (*Three Tracts on the Corn-Trade*, 1766). Grain's 40 lb rests on it, and Harris, Floud and Hong's calories, which were read, check it.
