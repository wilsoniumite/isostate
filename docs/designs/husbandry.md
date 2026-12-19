# Husbandry and crops: what the sources give, and crops by climate

Two things live here. The first is improved husbandry bought where it pays: the reading of its lift and cost from history, written before any code so that no number could be chosen to make results come out. The second is crops by climate, which [goods.md](goods.md), piece 5, sends builders to.

## Husbandry bought where it pays

**Today** improved husbandry lifts nothing (since 19 December 2026, the growth piece; [DEVLOG.md](../DEVLOG.md)). Until then a town's farms and pastures got a free lift of 0.6 (`husbandry_boost`, picked by hand) the moment the town knew the idea, which made a farm hand of 1850 at England's density grow 1.9 times what he grew in 1750, where history's output a farm worker rose 1.10 to 1.25 times with the rotation in it (Clark 2002, Table 5; Allen 2005, Table 15). It went on the reading below: in corn an arable acre gave no more under the rotation (12.7 bushels before, 12.0 after), and no work gives permanent grass a lift from it. The rotation's gain was fodder and the stock it fed; the game's farm grows no fodder, so that gain waits ("What waits").

**The rule built for it** makes husbandry an improvement of the ground like nitrogen and breeding, bought on the share of farms where its yearly cost pays (`docs/rules/machines.md`, "Husbandry bought where it pays"). It is behind `machines.husbandry_bought` (`crates/isostate-core/src/machines.rs`, about line 91), off by default. Its line is the `[[improvement]]` named "husbandry" in `data/content.toml`, which has no lift and buys nothing yet. `machines::check` refuses the switch while that line has no lift read from a source (about line 648), and `crates/isostate-core/tests/husbandry.rs` plays the switch on a test line of its own.

**The verdict.** The cost could be read in part. The lift could not. No work I could open gives, for the same farms, both the output of an acre and the hands an acre with and without the rotation. So the switch stays refused, and no stand-in number was put in the lift's place. What is missing is under "What is still to read".

Each number below names the work and page it was read from. What could not be opened is marked *unchecked* and is not used.

### The works opened

| work | how opened | what it gave |
|---|---|---|
| Arthur Young, *The Farmer's Tour through the East of England*, vol. 2 (1771), Norfolk | the Internet Archive's scan, read in its OCR text | marl and clay: loads an acre and the years a dressing lasts; clover seed an acre; the Norfolk course |
| Young, *The Farmer's Tour*, vol. 4 (1771) | the same | the tour's average products of corn |
| Young, *A Six Months Tour through the North of England*, vol. 4 (1771), Letter XXXI | the same | his comparison of courses of crops |
| Robert C. Allen, *Enclosure and the Yeoman* (1992), chapter 1 only | the author's own posted copy of the chapter | enclosure and drainage against the rotation |
| Allen, "The nitrogen hypothesis and the English agricultural revolution: a biological analysis" (working paper, 2004; *Journal of Economic History*, 2008) | the working paper, from the Oxford repository | the extra corn the rotation brought, the hay of clover, and 1815 prices |
| Allen, "English and Welsh agriculture, 1300-1850: output, inputs, and income" (working paper, 2005) | the working paper, from the Oxford repository | land use, crop yields and days worked an arable acre, 1700 to 1850 |
| Liam Brunt, "An arbitrage model of crop rotation in 18th century England" (Oxford discussion paper 32, 1999) | the paper, from Nuffield College | the effect of turnips and clover on the next wheat, on Young's farms |
| Mark Overton, "Agricultural revolution? England, 1540-1850", *ReFRESH* 3 (1986) | the Economic History Society's copy | wheat yields 1700 to 1851; what the four-course does to the corn's acreage |

Overton's *Agricultural Revolution in England* (1996) could not be opened, nor its companion article in the *Agricultural History Review* 44; its numbers are *unchecked*. Of Allen's book only the first chapter could be opened.

### The lift on the farm: not read

The lift is the rise in output per acre (x) and in hands per acre (y) when a farm takes up the rotation, as the whole farm's output at fixed prices, turned into a lift on productivity with the farm's own labour share: `lift = (1 + x) / (1 + y)^(1 − alpha) − 1`. The farm's `alpha` is 0.28 in `data/content.toml` and 0.4644 in the main line's `data/matter/content.toml`; use the one the game plays.

**For x.**
- The Norfolk course is turnips, barley, clover, wheat (Young, *Farmer's Tour* vol. 2, p. 156). It replaced wheat, barley and a bare fallow, and takes the corn from two thirds of the cropped land to one half (Overton 1986, p. 4).
- The rotation added about five bushels an acre to the wheat and five to the barley (Allen 2004, p. 17 and its note 21, at 1815 prices).
- In 1700 wheat gave 19 bushels an acre and barley 29 in England (Allen 2005, Table 5); in Norfolk and Suffolk wheat gave 14 to 17 (Overton 1986, Table 1).
- So in corn alone an arable acre gave two thirds of 19 bushels of wheat before (12.7) and half of 24 after (12.0): **the rotation did not raise the corn an arable acre gave.** Its gain was fodder and the stock it fed. Clover gave two loads of hay an acre, worth over £9 at 1815 prices, against £3.5 for the extra wheat and barley (Allen 2004, p. 17). Brunt (1999, p. 10) puts the fodder of an acre of turnips at about 500d and of a fallow at 300d, about 1770.
- Counting the fodder needs turnips and the fallow's grazing on the same prices as the corn and hay. Allen's 1815 prices have none for turnips; Brunt's are in the money of about 1770. Joining them would take a price index I would be choosing. Not done.

**For y.**
- Days worked an arable acre rose from 11.1 in 1700 to 13.4 in 1750, 15.1 in 1800 and 16.0 in 1850 (Allen 2005, Table 4), as turnips and clover went from 0.9 of 11.0 million arable acres to 4.2 of 14.6 million (Table 1). Allen reads it as little extra employment (p. 11). These are the whole country's, drains and the potato among them; taking the rotation's part would mean choosing a share. Not done.
- Young's farms record their men (300 acres with 3 men, 1 boy and 4 labourers at Snettisham, vol. 2, p. 23), but nearly all had the rotation, so they give no "before". Young counts hoed turnips and clover as fallows when he compares courses (*Six Months Tour* vol. 4, Letter XXXI, pp. 104-114).

**Against a large lift.** Brunt (1999) reads Young's farms on the rule that a farmer earns the same at the margin from an acre of each crop: turnips raised the next wheat by about 7.3 bushels and clover lowered it by about 1.1 (his Table 1). Where farmers chose their courses by what paid, the rotation's gain is the part above the margin.

### The lift on the pasture: none

None of the works gives permanent grass a lift from the rotation. Its turnips and clover feed stock from the arable (Allen 2004, pp. 2 and 17); the grass's gain came from laying land down to pasture and from leys (pp. 15-16). So the pasture gets no lift from husbandry under the switch.

### The yearly cost

| item | stands for it in the game | read | not read |
|---|---|---|---|
| the seed of roots and clover | grain | clover "but 10 lb. of seed an acre" where it is mown (Young, *Farmer's Tour* vol. 2, p. 4) | the price of clover seed; turnip seed, its amount and price |
| marl, or clay, and its carting | clay | 60 to 100 loads an acre at a first marling, 80 to 100 common and 40 to 60 more lately, renewed with 20 to 35 loads after about 20 years (vol. 2, pp. 154-155); a dressing lasts 14 years (p. 30), 14 to 20 (p. 17), about 20 (p. 155) or 25 (p. 1); filling and spreading, 25s. the 120 loads (pp. 21 and 40) | its whole cost an acre: "60 loads an acre, at the expence of near 30/." (p. 33) reads either 30 shillings or 30 pounds in the OCR, *unchecked* |
| lime | lime | lime raises the release of the soil's nitrogen for a while (Allen 2004, p. 19) | its amount and cost |
| the extra stock lost in a year | grain (feed) | nothing | everything |
| enclosure | timber (fences) | not a condition of the rotation: open and enclosed villages of the south midlands had the same yields, and open fields took up the new crops too (Allen 1992, ch. 1, pp. 15-16; Allen 2004, p. 20) | nothing needed |
| drainage | bricks (tiles) | an improvement of its own, of the heavy clays: hollow drains raised yields there by about a quarter (Allen 1992, ch. 1, pp. 15-16; Allen 2004, p. 19) | nothing needed here |

An outlay counts as what wears out of it in a year, as machinery does. Interest belongs to capital ([works.md](works.md), W4). The line keeps the machines' `life_months` (96): the sources give the marl's life, not the rotation's, and a farm that stops sowing turnips loses their gain within a course.

### What waits

- **The stock.** The rotation's gain lies in the sheep and cattle its fodder feeds. In the main line meat, milk and fodder are goods of their own (the "Hay meadow" sector makes fodder in `data/matter/content.toml`), so the whole farm's output must count them at one set of prices. A herd giving several goods at once is [goods.md](goods.md), piece 8.
- **Drainage of the heavy clays,** with tiles for its cost. Not built.
- **Managed woodland** (`woods.rs`) has the same fault: a free lift the moment it is known.

### What is still to read

To finish the line, each from a work that gives it for the same farms with and without the rotation:

1. **Hands an acre before and after.** Most likely in Allen's *Enclosure and the Yeoman* (1992), whose chapters compare the direct labour of a fallow-wheat-beans course with a Norfolk course on the same land, from Batchelor's costs of 1808; or Allen, "The growth of labor productivity in early modern English agriculture", *Explorations in Economic History* 25 (1988).
2. **The whole farm's output an acre before and after, at one set of prices,** turnips and the fallow's grazing included. Allen (1992) values farms on Parkinson's and Batchelor's prices of about 1806; Overton (1996) compares the courses.
3. **The prices of clover and turnip seed, and the cost of a marling an acre,** in Young's tours read from the page images rather than the OCR.
4. **The stock's loss a year,** from Young's farms or Batchelor.

Then the lift goes on the line with each item's cost a unit of the farm's output, and the switch is taken.

## Crops by climate

[goods.md](goods.md), piece 5: each crop has the months, warmth and water it needs, and grows on land; cotton in the hot south and wheat in the cool north is a reason to trade. This is what exists toward it.

**The climate is in the region.** Every cell of a region carries its planet's twelve months (`globeland::Months` in `Landform::climate`: `temp_c`, `rain_mm`, `runoff_mm`, `koppen`, `lat_deg`). `globeland::season` reads them into a `Season`: the coldest and warmest month, degree-days over 5 °C, wetness (rain over Thornthwaite's evaporation), and the water plants use. `Months::growing_degree_days` takes any base.

**One crop reads it: corn.** `globeland::corn_climate` is a year's growth from the water used (Lieth and Box's Thornthwaite Memorial model, 1972, `growth`), against England's year (`island_season`, Central England 1961 to 1990), times how far corn ripens (`ripens`: none below 600 degree-days, all from 1,100). Flood plains get the water the warmth would take up. `landcells::make_world_in` cuts it at `CORN_BEST` (England's) and folds it into `World::fertility`, the field the farm sector reads. Grass (`World::pasture`) reads the warmest month and wetness; woods read `trees_grow` (a warmest month of 10 °C, a year not arid). These are the only places climate reaches the economy.

**Matter has no climate for crops.** `crates/isostate-matter/src/crops.rs` and `data/crops.toml` hold wheat's operations (sickle, reaper, tractor) and yield gates by idea, measured on the field, with no month, warmth or water. Flax, hemp and cotton are made by works from inputs and need no land at all (goods.md's census).

**What piece 5 needs, in order:**
1. **A table of crops, each with what it asks of a year:** degree-days over its own base, the coldest month it survives, the length of season it needs, the water it uses, and its yield where all are met. Each number read from a source and named, in a data file of matter's. None is read yet. Nothing on this page gives them.
2. **One function, beside `corn_climate`, that reads a crop's needs against a cell's `Season`** and gives the share of the yield that cell can give. Corn's present thresholds become corn's row in the table.
3. **A field for each crop,** made with the land as `fertility` is, and a farm sector for each crop reading its own field. Cotton, flax and hemp then grow on land, and the compile refuses a crop with no ground under it ([goods.md](goods.md), piece 3).
4. **Fish** from the sea and the rivers, which nothing holds yet.

The weather from year to year stays `harvest.rs`'s; it multiplies whatever the climate gives.
