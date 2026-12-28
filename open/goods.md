# Goods, stuff and costs

What things are made of, what they cost to make, and what the facts have wrong (`facts`, `matter`, `cost`).

* **Sorting takes one tonne of fluorite for one of galena, though twenty go over the table; 300 ways are like it** | `matter/nature/kilns.rs` | broken | `iso-run matter --made-of` and `--ledger`, row nowhere | matter_stays
* **Every metre of a hole for a well or for ore wants iron pipe, so most stop for want of it; only loose ground needs a lining** | `facts/builds/ground.toml`, `borehole_metre` | broken | read in the facts | ways_rest
* **A land without clay goes without 253 goods, one without limestone without 187, one without building stone without 183** | facts/goods | hard ground | 24 Dec; every region offered on planets 1, 2, 3 and 7 has all three | every_need
* **Without chromite and platinum sand there are no jet engines, and so no airliners** | facts/goods | hard ground | 24 Dec | every_need
* **A plant of sun or wind needs its battery from the first kilowatt hour: the market has no hours of the day** | `works/sums.rs`; `cost/power.rs` | hard ground | read in the code | begins_together; read-features, A2
* **Nobody deals in old things: no shipbreaker, no wrecker by trade, no price for an old door beside a new one** | `building/ruins.rs`, `matter/makeup.rs` | not there yet | read in the code | matter_stays
* **Nickel, chromium, tungsten, rubber and leather cannot be won back, nor any stuff leaner than about 1 in 500 (metals 1 in 30,000)** | `matter/makeup.rs`, `THIN` | not there yet | `iso-run matter --made-of` | matter_stays
* **Herds, woods and people are on no scale: a calf or a felled oak comes out of air and soil on the day it is sold** | `world/weighed.rs` | not there yet | `iso-run matter --ledger`: in 1750 the air gives more carbon than it gets | matter_stays
* **By the facts things take 0.28 of the hours that their price once paid, meat 0.10 and light in 1800 0.03** | `facts/` | guess | `iso-run matter --real` | sourced_numbers; look-markets, relative-prices-hold
* **One number, a quarter, prices tallow, hides, straw, dung and slag, though tallow and hides stood above beef** | `matter/closing.rs`, `BESIDE` | guess | candles of 1800 cost a thirtieth of the real | sourced_numbers
* **A brick beehive makes charcoal in 14 hours a tonne and asks for no idea, so nobody of 1750 would build a clamp (77)** | `facts/goods/fuel.toml`, `charcoal.kiln` | guess | read in the facts | sourced_numbers
* **A hearth in the yard makes tools as fast as a smithy and without steel, so no smithy makes any on the first day** | `facts/goods/machine.toml`, `tools.hearth` | guess | small region | sourced_numbers
* **A tonne of lamp oil gives the light of a kerosene wick; a saucer of rape oil gives perhaps a third** | `facts/goods/fuel.toml`, `lamp_oil` | guess | from memory; a source is wanted | leaves_its_plan
* **Beer costs a sixth of its true price in work, so drink takes 1 to 3 in 100 of a purse where England gave 11** | `facts/goods/food.toml`; `facts/people/wants.toml` | guess | `iso-run purse` | households
* **An edit to a recipe made after another edit of the same morning may be reckoned with the old recipe until the evening** | `cost/page.rs`, `is_for` | small | read in the code, not tried | archive/speed-to-0.17.md
* **Scrap and broken glass are taken from a thing by its usual make-up, not by what went into this one** | `matter/makeup.rs` | small | `iso-run matter --ledger`: tens of tonnes a year at nowhere | matter_stays
* **What a fallen house was built of is taken from what is cheapest today** | `building/ruins.rs` | small | `iso-run matter --stuffs`: walls and heaps lie some parts in 100 apart | matter_stays
* **Current that a recipe names itself stops everything where there is none: without it a post office of 1950 sends nothing** | facts, `electric_kwh`; `cost/packed.rs` | small | read in the facts, 28 Dec | every_need
* **A charcoal clamp and a field kiln get rooms, since the facts do not say what is done under the sky** | `matter/spine/number.rs`, `with_hired_hands` | small | read in the code, 28 Dec | own_masters
* **What wants a roof goes by how it travels, so nails, looms, hides and lathes lie in the yard beside the coal** | `facts/catalogue.rs`, `under_a_roof_m3` | small | read in the code, 28 Dec | own_masters
* **`housing --rows` and `stuck` name the good of which least is there, also of a later part, and so blame glass for timber** | `app/alone/housing.rs`; `app/alone/stuck.rs` | small | held against a trace | houses_finished
* **What a thing costs in earnest takes engines at today's price, so coal that is dear for the engine alone is not seen through** | `cost/whole.rs`, `in_earnest` | small | read in the code | bold_founders; read-features, A1
* **A small step in the usual richness of an ore can move it into another class: nickel went from 129 to 638 hours** | `matter/spine/lodes.rs`, `classes` | small | 5.5 to 4.0 in 100, as read | sourced_numbers
* **Hewing and the sinking of shafts are paid as a labourer's hour, and no drill helps a shaft. Mend the miner's wage first, and keep tunnel machines out of the mines: `facts::Helper` can name no builds** | `matter/spine/hands.rs`, `who`, `building` | small | read in the code | none; look-money, miner-wage-frozen
* **A forklift may help the penny post and fishing boats, since their hauling falls to the labourer** | `facts/goods/machine.toml`:3181; `matter/closing.rs`:377 | small | read in the code; `does` holds for farm work alone | none
* **The logs of a cabin take no tree from any wood** | `people/roofs.rs`; `fields/forest.rs` | small | read in the code | own_roof
* **The young of milk beasts are priced by `BESIDE` too: a goat comes to 2 hours and a buffalo to 76, an ox to 901** | `matter/closing.rs`:867 | small | `iso-run matter` | sourced_numbers
* **Costs count whole machines on a farm of one size; farms spread the waiting for them over the season** | `cost/hands.rs`:66; `fields/tools.rs`:253 | small | read in the code | none; look-markets, farm-cost-too-low
