# Husbandry bought where it pays: what the sources give

Written on 11 December 2026, for stage 6 of step 4 of the order of work toward a stable core
(`docs/BACKLOG.md`, "The order of work toward a stable core"). It was written before any code of
the stage and before any island was played with the stage's switch on, so that no number on it can
have been chosen to make the game's results come out.

**What this page is for.** Today a town's farms and pastures get improved husbandry's whole lift
the moment the town hears of it, and nobody pays for anything (`econ::sector_tfp`,
`husbandry_boost` = 0.6 times the town's know of `improved_husbandry`). Stage 6 makes husbandry an
improvement of the ground like nitrogen and breeding: bought on the share of farms where its yearly
cost pays (`machines::uses`). For that it needs two things read from history before any island:
the lift an improved farm gets, and what the improvement costs it a year for each unit of output.
This page is the reading.

**The verdict, first.** The cost could be read in part. **The lift could not.** No work I could
open gives, for the same farms, both the output of an acre and the hands an acre with and without
the rotation, which is what the lift is made of. So the stage's code lands asleep, its line in the
content carries what was read and no lift, and the switch refuses to run until the lift is read
(`machines.husbandry_bought`, `docs/rules/machines.md`, "Husbandry bought where it pays"). No
stand-in number was put in its place. What is missing, and where it may be found, is under
"What is still to read".

Each number below names the work, the page or table it was read from, and how it was opened. What
I could not open is marked *unchecked* and is not used.

## The works opened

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

The brief named Overton's *Agricultural Revolution in England* (1996) as one of three sources. I
could not open it (the book, and its companion article in the *Agricultural History Review* 44,
whose copy on the society's site was not found). Its numbers are *unchecked* and none is used. Of
Allen's book only the first chapter, the summary of its findings, could be opened; the chapters
with its tables of the rotation's labour were not.

## The lift on the farm: not read

The brief asks for the rise in output per acre (x) and the rise in hands per acre (y) when a farm
takes up the rotation, read as the whole farm's output at fixed prices, and turns them into a lift
on the farm's productivity with its own labour share, 1 − `alpha` = 0.72:
`lift = (1 + x) / (1 + y)^0.72 − 1`.

**What the sources give for x.**

- The Norfolk course is turnips, barley, clover, wheat (Young, *Farmer's Tour* vol. 2, p. 156).
  The course it replaced was a three-course of wheat, barley and a bare fallow. The change takes
  the corn from two thirds of the cropped land to one half (Overton 1986, p. 4).
- The rotation added about five bushels an acre to the wheat and five to the barley (Allen 2004,
  p. 17 and its note 21, valued at 1815 prices).
- Before it, in 1700, wheat gave 19 bushels an acre and barley 29 in England as a whole (Allen 2005,
  Table 5). In Norfolk and Suffolk in 1700, wheat gave 14 to 17 (Overton 1986, Table 1).
- So in corn alone, an acre of arable gave two thirds of 19 bushels of wheat before (12.7) and half
  of 24 after (12.0): **the rotation did not raise the corn an arable acre gave.** Its gain was
  fodder, and the stock it fed. Clover gave two loads of hay an acre, worth over £9 at 1815 prices,
  against £3.5 for the extra wheat and barley (Allen 2004, p. 17). Brunt (1999, p. 10) puts the
  fodder of an acre of turnips at about 500d and of a fallow at 300d, on Young's farms about 1770.
- To count the fodder in the whole farm's output at fixed prices needs the turnips and the fallow's
  grazing on the same base of prices as the corn and the hay. Allen's 1815 prices have no price for
  turnips; Brunt's fodder values are in the money of about 1770. Carrying one to the other would
  take an index of prices I would be choosing. Not done.

**What the sources give for y.**

- Days worked an arable acre in England rose from 11.1 in 1700 to 13.4 in 1750, 15.1 in 1800 and
  16.0 in 1850 (Allen 2005, Table 4), as turnips and clover went from 0.9 of 11.0 million arable
  acres to 4.2 of 14.6 million (Table 1). Allen reads it so: the improved husbandry of the
  eighteenth century brought little extra employment (Allen 2005, p. 11). These are the whole
  country's, the drains, the new seed and the potato among them, not a farm with the rotation
  against one without. To take the rotation's part of them I would have to choose a share. Not
  done.
- Young's farms record their men, boys and labourers (for example 300 acres with 3 men, 1 boy and
  4 labourers at Snettisham, *Farmer's Tour* vol. 2, p. 23), but nearly all of his Norfolk farms
  had the rotation, so they give no "before". Young himself counts hoed turnips and clover as
  fallows when he compares courses (*Six Months Tour* vol. 4, Letter XXXI, pp. 104-114), and his
  classes of course give much the same wheat.

**A note against a large lift.** Brunt (1999) reads Young's farms on the rule that a farmer earns
the same at the margin from an acre of each crop. On those farms turnips raised the next wheat by
about 7.3 bushels and clover lowered it by about 1.1 (his Table 1). Where farmers chose their
courses by what paid, the rotation's gain over the old course is the part above the margin, and
its size depends on the stock. That is the same answer as the corn alone gives above.

## The lift on the pasture: none

None of the works opened gives a lift to permanent grass from the rotation. The rotation's turnips
and clover feed stock from the arable (Allen 2004, pp. 2 and 17); the gain in the grass of the
period came from laying land down to pasture and from leys (Allen 2004, pp. 15-16), which is not
husbandry's improvement. So the pasture gets no lift from husbandry under the stage's switch. (The
old rule gives the pasture the same 0.6 as the farm.)

## The yearly cost

The brief's items, each with what could be read.

| item | stands for it in the game | read | not read |
|---|---|---|---|
| the seed of roots and clover | grain | clover "but 10 lb. of seed an acre" where it is mown (Young, *Farmer's Tour* vol. 2, p. 4) | the price of clover seed; turnip seed, its amount and price |
| marl, or clay, and its carting | clay | 60 to 100 loads an acre at a first marling, 80 to 100 being common and 40 to 60 more lately, renewed with 20 to 35 loads after about 20 years (vol. 2, pp. 154-155); a dressing lasts 14 years (p. 30), 14 to 20 (p. 17), about 20 (p. 155) or 25 (p. 1); filling and spreading, 25s. the 120 loads (pp. 21 and 40) | its whole cost an acre: "60 loads an acre, at the expence of near 30/." (p. 33) reads either 30 shillings or 30 pounds in the scan's text, *unchecked* |
| lime | lime | lime raises the release of the soil's nitrogen for a while, a gain that does not last (Allen 2004, p. 19) | its amount and cost |
| the extra stock lost in a year | grain (feed) | nothing | everything |
| enclosure | timber (fences) | **not a condition of the rotation**: in the light arable lands of the south midlands open and enclosed villages had the same yields, and open fields took up the new crops too (Allen 1992, chapter 1, pp. 15-16; Allen 2004, p. 20) | nothing needed |
| drainage | bricks (tiles) | **an improvement of its own**, of the heavy clays: hollow drains raised yields there by about a quarter (Allen 1992, chapter 1, pp. 15-16; Allen 2004, p. 19) | nothing needed here: it waits |

So the cost too is short of what a line needs: the amounts of two items are read, but not their
prices, and the stock's loss is not read at all.

**No rate of interest.** An outlay counts as what wears out of it in a year, as machinery does in
the machines' rule. Interest on the stock, on fences and on drains belongs to step 5's capital, and
no rate is chosen here.

**How long it stands.** The machines' `life_months` (96) unless the sources give husbandry's own.
They give the marl's (about 20 years, Young vol. 2, p. 155), but not the rotation's as a whole: a
farm that stops sowing turnips loses their gain within a course. So the line keeps the machines'
96 months.

## What waits

- **The rotation's stock is in the farm's one good already; only its numbers are missing.** Its
  sheep and cattle, fed on the turnips and the clover, are where the rotation's gain lies (above).
  *Corrected on 14 December 2026:* this said that the stock is a second output of the farm, waiting
  for interface 1. It is not. In the game grain stands for all food ([units.md](units.md): a unit of
  grain is a month's food for one, and the island's grain is its only food), so the meat and milk
  of the rotation's stock count as grain, and the whole farm's output at fixed prices is the farm's
  grain. Nothing in the game's form stands in the way. What is missing is the numbers: the hands and
  the output of the same farms with and without the rotation, most likely in Allen's *Enclosure and
  the Yeoman* (1992), whose tables of labour were not opened (a library copy; below). Until they are
  read, `machines.husbandry_bought` stays refused, and the free lift of 0.6 that every town gets the
  moment improved husbandry comes by sea is kept as it is (with ideas by sea and history's year
  abroad, 1645, it comes in 1753 or 1754 on the settled island and in 1751 at landfall, on the gate's
  eight areas).
- **Drainage of the heavy clays** is its own later improvement (Allen 1992, chapter 1), with tiles
  (bricks) for its cost. Not built.
- **Managed woodland** (`woods.rs`, about line 88) has the same fault as husbandry had: a free lift
  the moment it is known. Named for after; not built.
- **Interest** on what an improvement ties up: step 5.

## What is still to read

To finish the line, these, each from a work that gives it for the same farms with and without the
rotation:

1. **Hands an acre before and after.** Most likely in Allen's *Enclosure and the Yeoman* (1992),
   whose chapters compare the direct labour of a fallow-wheat-beans course with a Norfolk course on
   the same land, from Batchelor's costs of 1808; or in Allen, "The growth of labor productivity in
   early modern English agriculture", *Explorations in Economic History* 25 (1988).
2. **The whole farm's output an acre before and after, at one set of prices,** turnips and the
   fallow's grazing included. Allen (1992) values farms on Parkinson's and Batchelor's prices of
   about 1806; Overton (1996) compares the courses.
3. **The prices of clover and turnip seed, and the cost of a marling an acre,** in Young's tours
   read from the page images rather than the OCR text.
4. **The stock's loss a year,** from Young's farms or Batchelor.

Then the lift is `(1 + x) / (1 + y)^0.72 − 1` on the line, with each item's cost in grain and clay a
unit of the farm's output, and the measure the brief asks for can be run.
