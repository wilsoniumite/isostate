# The goods' units: what a unit of each good weighs (M2, 11 December 2026)

Until now no good in the game had a physical unit: a unit was whatever its price said
([ladders.md](ladders.md), "The game's unit of steel"). This page gives each of the content's thirty goods a
mass a unit, `unit_t` in tonnes, written on its line in `data/content.toml`, or, for the five goods that
have no mass, `no_mass`, which says why and what the unit is instead. It is the second step of matter's
migration path ([matter-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-core.md), "A migration path", M2): goods with a mass a unit are the
first thing matter will compile.

**Nothing in play reads it.** No rule, no switch: the economy, the books and the news of every island are
as they were, and the gate's sweeps on both starts show no fact moved (below). The units are a ruler laid
beside the content, and the table of make a head below is what the ruler reads.

**In one sentence:** a unit of grain is a month's bread grain for one person, 18.1 kg, and every carted
good weighs its `weight` times that; at those units the island eats about what England ate and makes about
Britain's cloth, but a tenth of its coal and a twentieth of its iron.

## How each unit was chosen

The units were chosen from the game's own definitions first, and written down before anything was
compared with history.

**Grain.** The needs say a head eats 1.0 of food a month at subsistence, and a unit of grain is 1.0 of
food (`[services]`, `subsistence` and `props`). So a unit of grain is a month's bread grain for one. In
18th-century England a person ate about a quarter of wheat a year, and a quarter of wheat weighed about
480 lb (eight bushels of 60 lb), so a month's is 40 lb, **18.1 kg**. *The quarter a head a year is the
figure the brief gave, Charles Smith's of the 1760s; the search for his tract found the work but not the
page, so it is a figure as remembered.* It is checked against a source read: at Floud and others' 1,520
kcal a pound of wheat, of which 0.6189 reaches the mouth after milling and losses (Harris, Floud and Hong
2015, tables 5 and 12), 40 lb gives 1,237 kcal a day for a month: a bare subsistence of bread, which is
what the needs' 1.0 is meant to be.

**Every good that is carted.** Each reckoning of carriage in the core multiplies a good's carting by its
`weight` (`econ.rs`, `land.rs`, `mines.rs`, `prices.rs`, `firms.rs`; the canals count "weight-km";
[carriage.md](../rules/carriage.md) speaks of a unit of weight as a load), with grain at 1.0. So `weight` is
what a unit costs to cart beside a unit of grain. Whether it is a mass was checked on the recipes before it
was used: if a unit weighs its `weight` times grain's, mass should come out of each method about as it
went in. It does, within a factor of two, for most of them:

| method | goes in a unit | comes out | what that comes to |
|---|---|---|---|
| charcoal burning | 2 timber, 58 kg of wood | 16.3 kg of charcoal | 28 per cent of the wood |
| charcoal furnace | 2 ore (65 kg) and 2 charcoal (33 kg) | 18.1 kg of iron | 3.6 t of ore and 1.8 t of charcoal a tonne |
| hot blast | 1.1 ore (36 kg) and 0.8 coal (23 kg) | 18.1 kg of iron | 2.0 t of ore and 1.3 t of coal a tonne (matter-core.md: about 2 t and 1.4 t) |
| hand loom, textile mill | 1.2 or 1.1 wool (13 or 12 kg) | 5.4 kg of cloth | 42 to 45 per cent of the wool |
| lime kiln | 1.6 stone (64 kg) | 27 kg of lime | 43 per cent: burning limestone leaves 56 at most |
| brickworks | 1.5 clay (54 kg) | 29 kg of bricks | 53 per cent |
| saw pit | 1.4 timber (41 kg) | 22 kg of sawn timber | 54 per cent |
| oil from coal | 4 coal (116 kg) | 18.1 kg of oil | 6.4 t of coal a tonne |

So `weight` is read as mass relative to grain, and **each carted good's `unit_t` is its `weight` times
18.1 kg**, rounded to three figures. Wool and charcoal are bulky for their weight; if `weight` had counted
bulk as well as mass, they would be lighter than this, not heavier.

**Where `weight` is not a load.** Five goods carry a `weight` that is a reason to stay at home, not a
mass: building work (12, not traded), town gas and electricity (20, not traded), services (4, and half of
it is lost each month) and care (0.5, "people come to a hospital"). They have `no_mass`:

- *services*: a hand-month of shop, trade and office work (its method takes 1.0 hand-month a unit);
- *care*: nursing and doctoring, 0.8 of a hand-month a unit at the care homes' method;
- *building work*: work done where it stands; a unit lays 12 kg (steel frame) to 51 kg (masons) of stone,
  brick, timber and lime by its method;
- *town gas*: piped and sold by volume, the gas of 1.2 units of coal;
- *electricity*: energy by wire, what a station makes of 1.1 units of coal.

**Where the recipes do not keep mass at these units.** These are the content's faults, not the units', and
are left as they are:

- *paper*: 9 kg from 0.2 cloth, 1.1 kg of rags. Rag paper takes more rag than it makes paper.
- *rails rolled of steel*: 23.6 kg from 0.35 steel, 6.3 kg; and the *tool factory*: 7.3 kg of tools from
  0.22 steel, 4 kg. Each counts a better good as more of the old (`content.rs`, "Iron rails one steel rail
  of the same weight stands in for").
- *machinery*: 22 kg from 214 kg of timber, iron and tools at the millwright of 1750, and from 10.9 kg of
  steel at the engineering works of 1900.

## The units

Tonnes a unit as written in `data/content.toml`; the kilograms are the same.

| good | unit_t | kg | how |
|---|---|---|---|
| grain | 0.0181 | 18.1 | a month's bread grain for one: 40 lb, a twelfth of a quarter of wheat |
| wool | 0.0109 | 10.9 | weight 0.6 |
| timber | 0.029 | 29.0 | weight 1.6 |
| stone | 0.0399 | 39.9 | weight 2.2 |
| clay | 0.0363 | 36.3 | weight 2.0 |
| iron ore | 0.0327 | 32.7 | weight 1.8 |
| coal | 0.029 | 29.0 | weight 1.6 |
| charcoal | 0.0163 | 16.3 | weight 0.9 |
| iron | 0.0181 | 18.1 | weight 1.0 |
| steel | 0.0181 | 18.1 | weight 1.0 |
| tools | 0.00726 | 7.3 | weight 0.4 |
| cloth | 0.00544 | 5.4 | weight 0.3 |
| bricks | 0.029 | 29.0 | weight 1.6 |
| machinery | 0.0218 | 21.8 | weight 1.2 |
| rails | 0.0236 | 23.6 | weight 1.3 |
| sawn timber | 0.0218 | 21.8 | weight 1.2 |
| lime and cement | 0.0272 | 27.2 | weight 1.5 |
| beer | 0.0363 | 36.3 | weight 2.0, about 36 litres |
| pottery | 0.0181 | 18.1 | weight 1.0 |
| soap and chemicals | 0.0163 | 16.3 | weight 0.9 |
| glass | 0.0181 | 18.1 | weight 1.0 |
| paper | 0.00907 | 9.1 | weight 0.5 |
| electrical goods | 0.00907 | 9.1 | weight 0.5 |
| oil | 0.0181 | 18.1 | weight 1.0 |
| fertiliser | 0.0181 | 18.1 | weight 1.0 |
| services | none | | a hand-month of shop, trade and office work |
| building work | none | | work done where it stands: 12 to 51 kg put in place a unit, by its method |
| town gas | none | | piped and sold by volume: the gas of 1.2 units of coal |
| electricity | none | | energy by wire: what a station makes of 1.1 units of coal |
| care | none | | nursing and doctoring: 0.8 of a hand-month a unit |

`tests/units.rs` (in the core) holds that every good has a `unit_t` or a `no_mass`, never both, at stage 0,
under the game's rules and with every stage laid; and that grain's unit is the needs' month of bread. It
does not hold `unit_t` to `weight`: a later piece that changes a good's carting need not move its mass.

## Matter's hours at these units

The bridge (`crates/isostate-matter/examples/core_bridge.rs`) now reads `unit_t`, and runs as a test that
prints its table and fails only where a good has no unit:

    cargo test --profile work -p isostate-matter --test core_bridge -- --nocapture

At these units matter's full-chain hours a unit are a small part of the game's: within a factor of two only
for wool (0.59) and hand-made cloth (0.52) in 1750; wool in 1900 is 0.34, and every other good lies between
a ten-thousandth (stone) and a twelfth (grain 0.08 in 1750 and 0.03 in 1900; coal and ore about a
thousandth). The column "a unit that would
agree" does not depend on the unit chosen, and is as [matter-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-core.md) gives it: 10 kg for
cloth in 1750, 222 kg for grain, 33 t for coal. So the game's hours, which are its base prices over its
base wage, say a unit of grain is a month's work's worth of a much heavier sack than the needs do: the
needs and the prices of the content disagree by a factor of ten or so, and the units here side with the
needs, the recipes and carting. Closing that gap is M3's choice, not this page's.

## Make a head, the island against Britain

What the island makes a head a year, at these units, beside what Britain made. The island is the settled
start on the gate's eight areas (`sweep --seeds gate --rules game --families 6`, the mean and in brackets
the least and the greatest of the eight; `out_<good>` times 12 over `pop` in `annual.csv`). The run is
main's to the last digit, so these are main's numbers too.

| good | 1760: island | Britain | 1800: island | Britain | 1850: island | Britain | 1900: island | Britain |
|---|---|---|---|---|---|---|---|---|
| coal | 84 kg (10 to 161) | 833 kg | 226 (70 to 397) | 1,430 | 383 (69 to 752) | 2,990 | 525 (64 to 979) | 6,150 |
| iron (against pig) | 1.0 (0.6 to 1.3) | about 4 | 2.9 (1.8 to 4.4) | 25 | 5.3 (2.0 to 8.4) | 116 (83 to 150) | 12.8 (1.5 to 20.8) | 250 |
| steel | 0.0001 | 0.33 | 2.5 (1.4 to 3.8) | not read | 3.5 (1.8 to 4.7) | at most 2.4 | 13.1 (1.2 to 27) | 136 |
| cloth (against raw cotton) | 1.3 (0.9 to 1.7) | cotton 0.14, wool not read | 2.0 (0.5 to 6.0) | 2.3 | 13.2 (6.2 to 15.6) | 12.8 | 15.1 (10.7 to 17.6) | 19.9 (17.9 to 22.2) |
| grain (against all food) | 277 (246 to 302) | 410 | 397 (353 to 446) | 435 | 433 (357 to 507) | 441 | 672 (318 to 862) | 524 |
| timber | 44 (30 to 95) | not read | 48 (29 to 68) | not read | 37 (21 to 61) | not read | 23 (11 to 60) | not read |

The island over Britain: coal 0.10, 0.16, 0.13, 0.09; iron 0.26, 0.12, 0.05, 0.05; steel 0.0003, -, 1.4 or
more, 0.10; cloth -, 0.87, 1.03, 0.76; grain 0.68, 0.91, 0.98, 1.28.

*The picture `matter-m2-heads.png` (written by `core_bridge -- --out DIR --heads FILE` from the table as
CSV, not kept in the repository) draws these ratios on a logarithm with the band of a factor of two
shaded.*

**Britain's figures**, and how each was read:

- *People*: Great Britain, 8.0 million about 1760 ([ladders.md](ladders.md), after Wrigley and Webster);
  10.48 million in 1801, 20.79 million in 1851 and 36.56 million in 1901, the sums of England's, Wales's and
  Scotland's censuses (Wikipedia, "Demographics of" England, Wales and Scotland).
- *Coal*: Our World in Data's series for the United Kingdom, in terawatt-hours (after Fouquet, from Flinn
  before 1830 and Church after), turned to tonnes at 6.97 TWh a million tonnes, the factor that makes its
  1913 the 287 Mt the British Geological Survey gives (Wikipedia, "Coal mining in the United Kingdom"):
  6.7 Mt in 1760, 15.0 in 1800, 62.2 in 1850 and 225 in 1900. *The factor is assumed constant.*
- *Iron*: about 1760, England's pig iron in the 1740s, 26,500 t a year (Munro's lectures, after
  Hammersley, Hyde and Riden), over England and Wales in 1761: about 4 kg, a floor, since the 1740s had
  fewer people and the 1750s more coke furnaces. England and Wales's finery bar iron passed 21,000 tons in
  the mid 1760s (King's thesis, chapter 6), and 31,000 tons were imported in 1750 (Tylecote, in Wikipedia,
  "Industrial Revolution"). 1806 stands for 1800: 250,000 tons of coke pig and 7,800 of charcoal pig
  (Tylecote, in the same), over 1801's people. 1850: Riden's means of 1.73 Mt a year in the 1840s and 3.11
  in the 1850s, read in Munro ([ladders.md](ladders.md)); their middle, 2.42 Mt, with the two as the
  range. 1900: 9.0 million tons (Hansard, written answer, 25 May 1911).
- *Steel*: 1760 and 1850 from [ladders.md](ladders.md) (Evans 2011: above 2,600 tons by the end of the
  1750s; Barraclough: not more than 50,000 tons in 1850); 1900: 4.9 million tons (Hansard, 25 May 1911).
  Nothing was read for 1800.
- *Cloth*: raw cotton only, the fibre, not the cloth: 52 million lb in 1800 and 588 million in 1850
  (Wikipedia, "Industrial Revolution"); for 1900, between the net imports of 1883 to 1887, 1,444 million lb a
  year, and of 1903 to 1907, 1,786 (Hansard, 15 October 1908), taken as 1,600. No figure for wool or linen
  was read, so Britain's cloth is above these, by much in 1760 and 1800.
- *Grain*: the island's grain is its whole food, so it is set beside England and Wales's food of every
  kind, counted in grain's unit: Floud and others' calories a head a day, estimate A as Harris, Floud and
  Hong (2015, table 1) corrected them, 2,327 in 1750, 2,472 in 1800, 2,504 in 1850 and 2,977 in 1909 to
  1913, over the 1,237 kcal a day a unit of grain gives for a month. Of England's 2,327 in 1750, 1,502 came
  from its own cereals and pulses.
- *Timber*: no series of Britain's own timber or firewood was found in a source opened.

**Whose fault each gap is.**

- **Grain agrees** (0.68 to 1.28): the unit, the needs and the island agree with England. The island falls
  short in 1760 because its grain is its only food, and a third of England's calories then came from meat,
  dairy, potatoes and imports; it runs over by 1900, when it brews a sixth of its grain (beer 6.2 units a
  head a year).
- **Cloth agrees with Britain's cotton alone** from 1800 (0.76 to 1.03), so it is short of Britain's whole
  cloth by what wool and linen add, which was not read. If wool and linen were as large as cotton, the island
  makes about half. *The content's or the unit's: the bridge's hours would agree at a unit of 10 kg in 1750,
  twice this one.*
- **Coal is a tenth of Britain's** in every year (0.09 to 0.16). *The content's.* Its needs give a head 0.25
  of warmth a month at subsistence, which a unit of coal (2.4 warmth) meets with 3 kg a month, 36 kg a year,
  where England burned some 22 million tons in its homes in the 1860s (Church, in Clark and Jacks 2004),
  about a tonne a head. And two thirds of Britain's coal went to industry (the same), whose largest user,
  iron, is a twentieth of Britain's on the island.
- **Iron is a quarter of Britain's in 1760 and a twentieth from 1850** (0.26 to 0.05). *The content's, and
  then the model's.* At these units the recipes are right (3.6 t of ore and 1.8 t of charcoal a tonne), so
  the unit is not the fault; the island simply wants little iron. Its iron serves the needs only as a poor
  implement (0.35 a unit), and the works take it for steel, tools, machinery and rails, of which the island
  makes 0.8 kg of rails a head in 1850. What Britain did with iron that the island does not do at all,
  bridges, ships, pipes, frames and exports, is the model's: those uses are not in it. The island's iron
  grows fivefold from 1760 to 1850, Britain's about thirtyfold.
- **Steel**: below.

## The steel answer (step 4's decision 5)

[ladders.md](ladders.md), "The steel question", asked whether the game's steel before the converter is the
size of Britain's, and found it about 50 times Britain's a head, on a unit of about two thirds of a tonne
read from steel's price and a labourer's wage. At the content's own unit (18.1 kg, its `weight` times
grain's, which the converter's recipe and the furnaces' keep) the answer changes:

- the island's steel in 1850 is **3.5 kg a head** (1.8 to 4.7 by area), against Britain's at most 2.4: about
  **1.4 times Britain's**, not 50;
- but its iron is 5.3 kg a head against about 116 kg of Britain's pig: a **twentieth**;
- so its iron and steel together, 8.8 kg, are about a thirteenth of Britain's;
- and the ratio of steel to iron, which no unit moves, stands: 0.65 on the island against 0.02 in Britain.

So the game's steel is the size of Britain's only because its whole trade in metal is a twentieth of
Britain's, and its steel, the island's edge tool and implement, stands for most of what Britain made of
wrought iron. **For stage 2: no threshold read from Britain's tonnage a head works for either good as the
content stands.** Britain's steel of 1850 (0.13 of a unit a head a year) is passed about 1800, some fifty
years early; Britain's pig iron of 1850 (6.4 units a head) is never reached in the century. A threshold
for the converter can be read on the island's own growth (its iron and steel grew ninefold from 1760 to
1850 where Britain's iron grew about thirtyfold), or the content's metals must first be made the size of
Britain's. That is the content's choice and stage 2's, not made here.

## What moved, and what did not

- **The game**: nothing. Both golden files are as they were. The gate's sweeps, `sweep --seeds gate
  --rules game --families 6` against main at 86c41cbf, settled and landfall: 0 of 1,269 and 0 of 1,268
  facts differ, and both `annual.csv` files are the same to the byte.
- **The rules' fingerprint** (`save::rules_id`) moves: it hashes the whole `Content` as it prints, and
  `Content` has two new fields, `unit_t` and `no_mass`. A save from before shows its rules as changed.
- **The record's header** (`run.bin`) does not move: `record.rs` writes each good's name, label, colour,
  weight and price, and the units were not added to it.
- **Not shown in the game.** The inspector and the firm's card could show a unit; neither does yet, to keep
  out of `inspect.rs` while others work in it. It is one row on the good's card when wanted.

## Sources

Read on 11 December 2026:

- Clark, G. and Jacks, D. (2004 draft). "Coal and the Industrial Revolution, 1700-1869." University of
  California, Davis. https://faculty.econ.ucdavis.edu/faculty/gclark/210a/readings/Coal2004-final-Jacks.pdf
  (p. 20: domestic coal in England in the 1860s, after Church 1987; 65 per cent of coal to industry).
- Harris, B., Floud, R. and Hong, S. C. (2015). "How many calories? Food availability in England and Wales
  in the 18th and 19th centuries." *Research in Economic History* 31. Tables 1, 2, 5 and 12.
  https://strathprints.strath.ac.uk/50435/
- Hansard. Written answer, "Pig Iron (Output)", 25 May 1911, vol. 26 cc583-5W (pig iron and crude steel of
  the United Kingdom, 1880 to 1910, million tons). Commons, "Consumption of Raw Cotton", 15 October 1908
  (net imports, million lb). https://api.parliament.uk/historic-hansard/
- King, P. W. Thesis, chapter 6, "The Production of the Iron Industry" (bar iron in England and Wales's
  fineries). Archaeology Data Service, arch-405-1.
- Munro, J. Lecture notes on the iron industry, University of Toronto (`09ironrv.pdf`): England's pig iron
  by decade to the 1740s, after Hammersley (1973), Hyde (1977) and Riden (1977).
- Our World in Data. "Coal production by country" (United Kingdom; after Fouquet, from Flinn and Church),
  in terawatt-hours. https://ourworldindata.org/grapher/coal-production-by-country
- Wikipedia: "Coal mining in the United Kingdom" (1913, 287 Mt, after the British Geological Survey);
  "Industrial Revolution" (iron after Tylecote 1992; raw cotton); "Demographics of England", "of Wales",
  "of Scotland" (censuses of 1801, 1851, 1901).

Remembered, not read: Charles Smith's quarter of wheat a head a year (*Three Tracts on the Corn-Trade*,
1766), the brief's figure. Grain's 40 lb rests on it, and the calories of Harris, Floud and Hong, which were
read, check it. No number in the table of make a head rests on memory.
