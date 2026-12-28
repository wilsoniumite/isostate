# Goods, recipes and machines as numbers: the old game beside the new

I read the files of both and ran neither game. Where two numbers stand side by side I did the sum apart from both. The table with every number worth taking is [numbers/goods.csv](numbers/goods.csv): 38 rows, each with its source.

## In short

The old game has fewer read numbers about making things than you would hope, and they are very good. It never read a source for most of its recipes. Where it did, the new draft is mostly **too quick**: pottery up to five times, porcelain seven, forest glass eight, charcoal two, a barrow two and a half. Where both only remembered, I believe the new draft, which knows more ways and says more about each.

So lift the 38 rows and the lines of history. Leave the old recipes, machines and plants alone.

## Why coal and iron come out too cheap in 1750

For coal the old data says why, from sources. For iron it says only a part.

**Coal: the hours are not the fault.** The new pit counts about 18 hours a tonne from 100 metres. History's count was about 4 in 1745 and 7.75 in 1914. The draft has too many, because it lifts coal by hand. What is missing is everything a price holds beside hours:

| What Clark and Jacks found (2006) | |
|---|---|
| Miners' pay, as a part of the price at the pit, 1717 to 1759 | 41% |
| Craftsmen and supplies | 27% |
| Price at the pit in the 1750s | 2.6 shillings a ton |
| Price in London in 1750 (from Clark) | 17 shillings |

- **A hewer earned twice a labourer's pay for each hour:** 17.5 pence for some 6.5 hours, against 12.9 for a long day.
- **A town's price is mostly the road.** By its hours alone, at its own first wage, the draft's coal costs half to nine tenths of the old price at the pit. Beside London's price it is seven to thirteen times too cheap.
- So do not raise the hours. Take the lift out of them, pay a hewer more, let the pit carry its other costs, and look at what carriage costs.

**Iron: one real cause, and a gap.** Bar iron made the draft's own way comes to some 600 to 670 hours a tonne, about £4 to £4.50 at the draft's first wage. A ton sold for about £17, but that price was remembered in the old files too, never read. Mending the charcoal burner's hours and the barrow brings it to between £5 and £6. The rest is not in the old data. I suspect what coal shows: rent of the woods, the master's return and the carriage of charcoal.

**What the old game learned when it was played:** cheap coal did not make cheap iron. The price of bar iron stayed that of the last maker needed, and that was the small home furnace at 15,200 hours a tonne. On one planet in 1900 there were still 4,867 people at such furnaces and 156 at proper forges. Watch who the last maker is before you touch a number.

## Take these first

In the CSV, `new_value` is what the draft has and `old_value` is what to put there.

1. **The barrow.** Wheeling a tonne one kilometre takes 12.8 hours (Rankine, 1862), not 5. One number, and it stands in nearly every recipe, yard and cutting.
2. **Charcoal.** About 77 hours a tonne, not 34. It is under all iron before coke.
3. **Spinning by hand.** Wool 38,600 hours a tonne, cotton 114,600. These come from the quickest spinners, closely watched. Your reason to build a mill grows by a third to two thirds.
4. **Pots, porcelain and forest glass.** All three rest on counts of real workshops.
5. **Tools from a smith.** 1,500 hours a tonne for axes and 4,000 for mattocks, not 820.
6. **Oil wells of 1880.** Six hours a tonne, not two, and a sixth of the oil from each well.
7. **Eight ores.** An ordinary tin vein is twice as rich as in the draft, silver a third as rich.

## Thirty goods, hours of all hands for a tonne

About 1750 unless a year is given. "Read" means the old file names a source it opened. "Guess" means it says itself that most of the number is estimated. The old furnaces also count some dressing of the ore.

| Good | New | Old | The old rests on | I believe |
|---|---|---|---|---|
| Wheat, with a horse team | about 240 | 535 | read, the whole farm's year | between: the old counts the cattle too |
| Coal, dug near the surface | 10 | 6 | a quarter guess | either |
| Coal, shaft of 100 m | 18 | 4 to 8 | read | old |
| Charcoal | 34 | 55 to 77 | read | old |
| Coke, brick oven | 5 | 25 | guess | new hours, old yield (1.9 of coal, not 1.6) |
| Iron ore, near the surface | 5 | 4 | a quarter guess | either |
| Pig iron, charcoal | 43, with 1.55 t of charcoal | 69, with 2.9 | guess, a formula | new |
| Pig iron, coke, cold blast | 34, with 2.6 t of coke | 66, with 1.6 | guess, a formula | new |
| Pig iron, hot blast, 1850 | 19, with 1.3 t of coke | 64, with 0.8 | guess, a formula | new, but a third of the output |
| Bar iron, small home furnace | 1,860 | 15,200 | read in part | neither: about 4,000 |
| Bar iron, forge | 167 | 72 | guess | new |
| Bar iron, puddled | 41 | 61 | guess | new |
| Steel, Bessemer, 1875 | 7 | 2 | guess | new |
| Tools, smith | 820 | 1,500 to 4,000 | read | old |
| Tools, power hammer | 341 | 219 | read | old |
| Machinery | 1,026 | 306 | one anvil read, the rest guess | new |
| Limestone, quarried | 3.6 | 1.4 | read, boring and filling alone | between |
| Bricks | 8.8 | 9.3 | half guess | they agree |
| Lime | 8 | 40 | guess | new |
| Window glass, blown | 64 | 53 | read (1925) | they agree |
| Forest glass | 163 | 1,333 | read | old |
| Plain pottery | 184 | 455 | read | old |
| Staffordshire ware | 123 | 619 | read | old |
| Porcelain | 324 | 2,160 | read | old |
| Paper, by hand | 1,750 | 1,900 | read | they agree |
| Paper with its pulp, 1909 | about 50 | 62 | read | they agree |
| Wool yarn, wheel | 30,000 | 38,600 | read, sorting and carding from the new | old |
| Cotton yarn, wheel | 70,000 | 114,600 | read | old |
| Cotton cloth, hand loom | 15,300 | 16,700 | read as a check | they agree |
| Crude oil, 1880 | 2 | 6 | read | old |

## What not to lift

- **The hours of machines and buildings in the old game's finished files.** The step that wrote them lost the work of putting things together. The old handover calls this suspected and never confirmed. I set the two files side by side and it is so: of 57 inventions, 36 keep less than a fiftieth of their hours. A steam shovel is written with 8,000 hours and sold with 62.
- **Machines and their hours of making.** 176 of the 216 inventions were never read, and no hours were found for any that were.
- **Coke and charcoal rates.** They come from a formula tuned to remembered figures.
- **What one worker minds** (kilns, vats, furnaces): nearly all guesses, and they say so.
- **Plant bills, except as rulers.** Overman's charcoal stack of 1851 weighs 1,360 tonnes for 690 tonnes of iron a year. The draft's smaller one fits it.
- **Hay and oats for a load.** The old number was worked back from a price of 1680. By my sum it would feed a horse before the draft's cart some 70 kg of hay a day.
- **Numbers fitted to a result:** how many units bring an invention, the opening stocks, the measured 1750, the task table's spreads. They belong to a game that is gone.

One thing to keep for later, as a ruler: how much better each new kind of machine was (coal faces 1938 to 1978, wheat 1800 to 1970), with sources, in `data/tasks.toml`.

## How the old files mark a number

The crate `isostate-matter` is careful, in three ways:

| Where | How it is marked | How many |
|---|---|---|
| Nine tables: elements, compounds, minerals, ores, materials, inventions, prices, years, potentials | a word in each row | 1,136 rows. 896 never read. 123 confirmed, 72 corrected, 15 where the source was wrong, 30 not found |
| Bills of works (`plant.toml`) | a source and page, or "estimated, because" | 104 lines: 18 read whole, 41 in part, 45 guessed |
| Lines of history (`rulers.toml`) | read, estimated or unchecked | 38 lines: 31 read, with 84 points in all |

Depths and wells, carting, farms, draught and warmth are marked the same way. The game's own `data/content.toml` was mostly picked or fitted by hand.

**When rows were checked, half stood.** Properties of pure stuffs were right in 60 to 88 of 100. Ores, inventions and materials, put together by judgement, in 0 to 36. The new draft is made the same way: 2,381 entries from memory, 378 chosen, 160 worked out, **none read**. Expect the same: trust its chemistry, doubt its hours.

I held the new heats of forming against the old copy of the American tables. Of the 160 it covers, 155 agree. Where pyrite and molybdenite differ, the new value cites the later book.

## Method worth copying

- **Write the arithmetic beside the number,** as in "23 hands, 6 days, 12 hours, 4.5 tons of clay". Anyone can then mend one step. One such note disagrees with its own row: two men, two days and 10 kg make 4,000 hours a tonne, and the row has 1,860.
- **Say what was assumed.** About a dozen of my 38 rows rest on an assumed working day or year.
- **Open one count of a real workshop for each trade** before tuning. Four such counts, for clay and glass, are what showed the widest gaps here.

The old game has files on the eleven missing chemicals. They are named at the foot of [matter.md](../archive/comparison/matter.md). I took nothing from them.
