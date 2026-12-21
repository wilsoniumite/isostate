# Works: shops are counted, works are named, steps share a roof

Written on 17 December 2026 from Stella's idea of that day and the stock-take beside it. W1 and W2 were built on 18 December 2026 ("Measured", below); the rest is not. It replaces "Capital as a market, built of plants" (step 5 of the old order).

## The idea, in Stella's words

> I think the smallest ones can be hidden so that, like, I don't know, it's some inventor doing it in their own home. And then in a lot of cases, works can be combined. So, like, something that's crushing the ore and splitting it and then refining it into steel, that can actually be [...] one work, sorry. And then that creates interesting sort of vertical integration, emergent behavior, and also like wasted products, I don't know, and also even for the asset system that could like tell the asset system, okay, this is actually like 5 works in one. So take this plot of land and like place out the components to make it look like that works.

> And then like you could have an ore refinery that just refines the ore and ships it out to a lot of other places. And I think that could be an interesting sort of thing that could force the sim to find what's optimal, and what's optimal might change over time as new things are discovered.

The rest of this page is Claude's.

## Today

- A works has one method and makes one good. 300 goods therefore need 300 kinds of works, and a chain from ore to steel crosses the market at every step.
- Every shop is simulated by itself. Settled 7 had 33,850 works for 225,322 people in 1800, one for every seven. A year costs about 84 microseconds for each open works, whatever else happens. The colony has 165,000 of them in the 1920s, and its slowest year, 1965, takes 24.5 seconds of processor time.
- Half of that year is one loop: a works that has outgrown its plant looks for a sister by reading every works ever opened (`works::extend_sister`). An index for each town and method mends it, and nobody has to wait for the rest of this page.
- Who may open, where and how large is settled by about a dozen numbers picked by hand: a return of 12%, tripled when a town has "too many"; a year's building held to 15% of last month's trade; a new works at 10% of it.

## Words

- **Step**: one way of making something, a row of matter. Crushing ore is a step. It takes goods, hours, heat and plant, and gives one good or several.
- **Works**: a site with a name, a purse, a plot of ground and one or more steps.
- **Shop**: a step too small to name. A town has a number of them.
- **At home**: a shop with no building. Spinning, sewing, a first trial of something new.

## Three sizes, and what decides between them

A step is cheapest at some size, and matter knows it: the least size and the plant bill of each row (`plant_bills.rs`, `least`). At that size a smithy has about 5 hands and a steelworks hundreds.

- A step whose best size is under about twenty hands is **counted**. For each town and step the game keeps how many shops there are, what they can make, their money and their skill. Shops open while the trade pays better than the going rate of interest, and close while it does not. Nobody's single decision matters, so nobody's is simulated.
- Above that a works is **named** and simulated by itself.
- A step that needs only hand tools and a hearth can be done **at home**. A new idea starts there: the first maker of anything is one person in one house.

Twenty is the computer's number, and it must not change the story. The test: the same trade played counted and played one by one gives the same prices, output and hands within a few per cent. If it does not, counting is wrong, and the number is not to be tuned until it looks right.

## One roof

A works with several steps runs each of them as a single works is run now. Before the market opens, the yard hands goods from step to step. What is left over goes to the merchants at the gate. What is short is bought.

**What a shared roof saves**, each from a cause the game already has or matter can give:
1. The merchant's margin, the handling and the cart. This is large for anything heavy and cheap.
2. Heat. Metal that goes on hot does not have to be heated twice. Matter knows the temperature each step needs.
3. Waste with a use next door: gas from the coke ovens fires the furnace, offcuts go back in the pot.
4. Goods that cannot leave the yard at all: molten iron, steam, wet pulp. These never had a market. Matter must say which they are; it has no such mark today.

**What it costs:**
1. Each step has its own best size. Put a huge crusher beside a small furnace, and the crusher stands idle half the week, or sells what the furnace cannot take. That second case is the refinery that ships to a lot of other places, and nobody has to write a rule for it.
2. One place. The ore is here and the coal is there. A step that throws most of its weight away wants to be at the pit.
3. Money tied up in plant, at the rate of interest, and the ground it stands on.

No bonus and no penalty for being large is to be added. If everything ends up under one roof, a real cost has been left out. Find it before adding a number. The first place to look is the clerks and overseers, whose hours matter already counts by the kinds of goods a place handles.

## Make or buy

Once a year each town does matter's own sum, with its own prices. For every good it takes the cheaper of two costs: buying it delivered, or making it there from inputs that were costed the same way. A step asked for less than its least size costs more for each unit, so buying wins when little is needed. That is a few thousand small sums for each town and year.

The answers drive every choice:
- **A founder** opens with the steps that are cheaper made than bought, and buys the rest.
- **A works at its yearly review** takes the best move open to it: more of a step it has, the step before, the step after, a use for its waste, or closing a step and buying instead.
- **A discovery** changes the sums the year it arrives in town, so what is best changes with what is known.

**One reckoning.** The same sum is made in two other places. The prices rule being built holds a stock's worth to what the cheapest maker would ask, and the gauges follow every good through its whole chain once a year ([rules/gauges.md](../rules/gauges.md)). Make it in one place, with the rate in it, and show it on the goods screen: what a good costs to make here, in hours, ground, waiting and carriage, beside what it sells for. Since 18 December 2026 that one place has a page of its own, and is built first: [reckoning.md](reckoning.md).

## What ought to come out

Rulers for reading a run. None is a target, and no number is to be moved to reach one.

- Where the market is thin, works do everything themselves. Where it is thick, they split up and specialise (George Stigler, 1951). New England's first cotton mills spun and wove under one roof while Lancashire's spinners and weavers were separate firms.
- Ore is broken and dressed at the pit.
- Iron moves from the woods to the coal as furnaces need less ore and charcoal for a ton. After the converter, furnace, converter and rolling mill stand together, because the metal stays hot. Electric furnaces fed on scrap stand alone again.
- Coke ovens and gasworks throw their tar away until somebody finds a use for it.
- Late in a history, when few new ideas come and the market grows no more, the largest concerns take their suppliers back under one roof for the sake of cost: Stella's third phase ("Made at home", below). A ruler for W5 and W6, read on the share of each chain under one concern by decade.

## Waste

An output nobody buys goes on the works' tip. The tip takes ground, is drawn at its real size, and is there to be worked again on the day somebody learns what to do with it.

## The picture

The viewer is told the works' steps in order, with each one's size, how busy it is, its real stocks and its tip. The generator lays them out on the plot along the way goods travel: in at the gate, siding or wharf, through each step's building, out at the other side. A tramway, a pipe or a conveyor joins them. They share one boiler house, one chimney stack where one will do, one office and one fence.

Today `site::plan` (in `crates/isostate-gen/src/works/site.rs`) takes one kind and one process. It becomes a list. The kit has 69 parts already, and the plot becomes the sum of what the steps need.

## Building it

Each piece ends in something to look at, and replaces what it makes pointless in the same commit.

| | Piece | Done when |
|---|---|---|
| W1 | **Steps and sites.** A works holds a list of steps. Every list has one entry. The 124 reads of a works' method and 59 of its one output go through two functions. | Both starts play the same to the byte |
| W2 | **Shops are counted.** Number, capacity, money and skill for each town and step; opening and closing as a flow. | The counted and the one-by-one trade agree; the colony's slowest year takes under 3 seconds |
| W3 | **Plant at its real size.** Bills, least size and life from matter. A large works takes months or years to build and is paid for as it rises. | No return over 100% lasts five years; a power station takes years |
| W4 | **Savings and interest.** A piece of its own since 18 December 2026, built before W3: [rate.md](rate.md). | As rate.md says |
| W5 | **One roof.** Several steps on a site, the yard before the market, heat kept. | A works with three steps balances its books and is cheaper than three works by exactly what it saves |
| W6 | **Make or buy.** The yearly sum, founding with a chain, adding and closing steps. | The four rulers above are read on eight planets and written down, whatever they say |
| W7 | **Several goods from one run, and tips.** `joint.enabled` is built and tried; its rules come on here if Honest goods has not turned them on before. | A coke oven's tar goes from tip to market when its use is found |
| W8 | **The site drawn from its steps,** and the works' card as a small flow. | A picture of one works with five steps that Stella likes |

W1 comes first. W2 gives the speed that bigger regions wait for, so it comes next. W8 can be built beside W2 and W3, on made-up lists of steps. W3, W5 and W6 are one line of work for one builder after another. W3 waits for two things: the rate (rate.md, R1), since plant is paid for as it rises, and a region peopled as its land feeds ([regions.md](regions.md), towns by cause), since a plant at its real size wants a market of its size.

## Measured

W1 and W2, 18 December 2026, Claude.

**W1** moved no hash: both starts of planet 7 played the same to the byte.

**W2, how it was built.** A step is counted where its hands at its least size are under 20: `K0`, which matter's export writes from the plant bill's `least` where a source names the least works and otherwise as the usual size, times its hands a unit at that size. That counts 121 of the 133 steps that had works open in the colony of planet 7 in 1900, and 25,466 of its 27,779 works; named are the services' offices, steam sawmills and breweries, soap boilers, the limestone crusher, the machining shops, hand looms, the post, saw pits and the mule. The shops are counted by town, step **and cell**, not by town and step: a cell's delivered prices, walk to work, ground and neighbours are the same for every shop on it, so nothing the month reads is averaged away, and the map still shows what is simulated. A town's shops of one trade stand on about two cells each, so this keeps a third of the records rather than a ninth.

Three things had to be right before counted and one by one agreed. Each was found by playing both and reading where they parted, not by moving a number:
1. A new shop's building must not hold back the shops already at work. While it did, a record that kept taking shops in never grew: the counted trades' plant fell to half of the one-by-one game's.
2. Shops close as a flow. A record closed whole after three years of loss: the island's salt shops (eleven of them on one cell in 1753, a return of minus 1 per cent) went at once, where played one by one the new ones stayed. Now a third close after the first year of loss, half the rest after the second, the last after the third: the same three years, with the shops' years spread.
3. A shop on order counts at the size it is building. Counted at nothing, it made the shops look small, and a record of small shops closes as "tiny".

Two things that should have helped did not, and were taken out: running costs at the size whose root is the shops' mean root (shops of uneven size cost less than shops of their mean size), and a new shop starting half used. Each moved the six islands further from the one-by-one game than the plain mean, mostly on the two landfalls of planets 3 and 7. Why is not understood.

**The test** (`tests/works_counted.rs`). A history to 1900 is chaotic: the hurdle moved by one part in a million million moves the islands' output, prices and hands by about a third. So the six islands (planets 3, 7 and 11, both starts, to 1900) were each played four times: one by one, counted, and one by one with the hurdle nudged up and down. Distances are over the last decade: output weighed by value, prices as the mean distance of the logarithms weighed by value, hands by step.

| Island | works one by one | counted records (shops) | counted: output, prices, hands | nudged: output, prices, hands |
|---|---|---|---|---|
| planet 3, settled | 17,790 | 6,343 (20,076) | 0.29, 0.18, 0.38 | 0.24, 0.18, 0.27 |
| planet 3, landfall | 25,630 | 7,846 (21,649) | 0.70, 0.93, 0.44 | 0.55, 0.60, 0.44 |
| planet 7, settled | 24,530 | 8,348 (26,014) | 0.52, 0.31, 0.36 | 0.33, 0.44, 0.44 |
| planet 7, landfall | 27,779 | 10,022 (28,053) | 0.29, 0.26, 0.40 | 0.43, 0.33, 0.21 |
| planet 11, settled | 18,080 | 6,221 (19,448) | 0.29, 0.27, 0.20 | 0.21, 0.27, 0.28 |
| planet 11, landfall | 27,636 | 7,608 (21,695) | 0.16, 0.20, 0.34 | 0.28, 0.19, 0.42 |
| mean | | | **0.38, 0.36, 0.35** | **0.34, 0.33, 0.34** |

Counting moves the islands 11, 7 and 2 per cent further than a change that means nothing, on the mean of the six. The test holds it within a quarter. "Within a few per cent" in the brief cannot be had at 1900: two games one by one that differ in the last digit of one number are a third apart.

**Speed**, the colony of planet 7 (landfall, six families, as the stock-take's `stock_speed`), 1750 to 2000, processor time a year, each build timed twice side by side on an otherwise quiet machine; the two runs of each build were the same game and within 1 per cent of each other.

| Years | before, s a year | after, s a year | works before | records after (shops) | people before | people after |
|---|---|---|---|---|---|---|
| 1750-1774 | 0.19 | 0.17 | 1,334 | 513 (1,115) | 27,658 | 28,072 |
| 1775-1799 | 0.45 | 0.27 | 4,997 | 1,717 (4,150) | 80,870 | 80,248 |
| 1800-1824 | 0.63 | 0.38 | 6,211 | 2,359 (5,470) | 193,481 | 188,011 |
| 1825-1849 | 0.96 | 0.57 | 10,842 | 3,845 (9,197) | 378,508 | 354,790 |
| 1850-1874 | 1.66 | 0.91 | 19,040 | 6,373 (16,338) | 602,355 | 545,056 |
| 1875-1899 | 2.37 | 1.43 | 26,777 | 9,420 (23,982) | 896,481 | 802,966 |
| 1900-1924 | 4.37 | 2.24 | 30,774 | 10,120 (28,841) | 1,176,930 | 1,084,190 |
| 1925-1949 | 5.55 | 2.52 | 33,592 | 11,021 (32,376) | 1,465,238 | 1,398,110 |
| 1950-1974 | 6.56 | 2.48 | 35,529 | 11,480 (33,901) | 1,586,377 | 1,592,296 |
| 1975-1999 | 6.37 | 2.68 | 36,852 | 10,735 (34,905) | 1,543,165 | 1,707,050 |
| 2000 | 5.98 | 2.89 | 36,711 | 10,780 (34,959) | 1,540,494 | 1,708,059 |

Slowest year: **7.02 s before (1960), 2.89 and 2.91 s after** (2000 and 1937), under the aim of 3 s by a hair. The whole 251 years: 734 s of processor time before, 344 after. People and works are the last year of each span; the people differ because the two are different histories, not because counting moved them (see the test).

Measured again on 19 December 2026, when the great families left the core (no game the viewer begins had any, and a game without them is the same game to the bit): the same colony, landfall, 1750 to 2000, by `report --seeds 7 --start landfall --end-year 2000`. Slowest year **3.64 s of processor (1963)**, 1.56 s a year in 1900-1924, 3.21 in 1950-1974, 350 s for the 251 years; 2.30 million people and 42,044 works (shops counted one by one) in 2000. It is another history from the table's, after who earns and before the reckoning, and it was timed once on a machine shared with other builds, not a quiet one.

What the time still goes on: before, the slowest year cost about 205 microseconds of processor for each works open; after, about 270 for each record. Part of a year does not scale with the works at all (the households, the land, the year's end), and is now a larger share of it. Counting by town and step alone would leave about a third as many records again; it was not done, for the reasons above.

**The report**, `report --seeds 1-3 --start both --end-year 1900`, its 1900 row (people, real wage, output a head, towns, works, slowest year of processor time). "Works" counts shops after.

| Island | before | after |
|---|---|---|
| planet 1, settled | 389,137; 4.77; 5.69; 25; 18,503; 3.73 s | 365,593; 4.09; 5.26; 30; 17,684; 3.11 s |
| planet 1, landfall | 964,066; 0.81; 2.19; 27; 23,883; 4.53 s | 862,104; 0.66; 1.97; 30; 30,319; 2.20 s |
| planet 2, settled | 396,723; 3.50; 5.42; 27; 16,686; 3.59 s | 463,850; 3.72; 5.66; 34; 22,902; 3.00 s |
| planet 2, landfall | 900,820; 0.94; 2.05; 23; 17,874; 3.45 s | 989,236; 0.93; 2.24; 24; 18,743; 1.95 s |
| planet 3, settled | 336,558; 4.46; 5.83; 28; 17,790; 3.59 s | 383,942; 4.42; 5.52; 30; 20,076; 2.91 s |
| planet 3, landfall | 1,272,152; 0.35; 0.84; 32; 25,630; 4.84 s | 792,709; 1.38; 3.35; 30; 21,649; 2.34 s |

Planet 3's landfall moves most, and it is the island a nudge moves most too (its people by 30 per cent). The money check held every month in all twelve.

**The plant loop**, 19 December 2026. Built: the opening's trades follow the content's recipes (`opening_chain`), a works asks for what it would run if it had its inputs (rules/works.md, M), and a town's ceiling never stands under the reckoned cost (longrun.md). Not built, and found by the trace: a plant order still asks at any price (a part nobody makes is dear because nothing comes), and capacity comes by each delivery's share of the order's money, as before. W3's bills at their real size are where the machining rows' tools, a month of their hands' wages, should be read again.

## Made at home, 19 December 2026

Stella, 19 December 2026, spoken:

> at the beginning, you have like just a dude in their house who like needs to eat. And in some sense, there's curiosity maybe. So like people just make stuff for the fun of it. And this is actually connects back to leisure time. So if they have leisure time, they might just like pick up some rocks from the nearby field and then turn them in their little workshop into just like things. And then through doing that, develop an ability to turn it into something more special.

> the hope would be that in the start of the game, there's a lot of vertical integration to kickstart things. And then as industries really, really begin to grow, they begin to separate into competing industries that specialize. And then actually in the late part of the game, I wouldn't be surprised if like monopolies and very, very large companies go back towards vertical integration for need of efficiency.

The rest of this heading is Claude's. The workshop she describes is the last way on every line of [supply.md](supply.md): "Made at home, by hand". Its piece 2 is matter's part, and was built the same day. The game's use of it, a way on the line that sets the price and starts a chain, is piece 3's. Her three phases are Stigler's rule run forwards and then back: the whole chain under one roof where the market is thin, trades split off as it grows, and the largest concerns taking their suppliers back once growth and discovery slow. The first two are what supply.md's line and W6's make-or-buy should give with no rule written for either. The third is a ruler for W5 and W6 ("What ought to come out", above).

**Built.** Matter marks every row a person can work with hand tools and a hearth (`crates/isostate-matter/src/hand_way.rs`): no engine and no current, no heat over 1,200 C, no key but the hearth's crafts, no shaft or well, and the work of a wheel or a horse done by a person at matter's own row for a man's work. The choices are in `data/choices.toml`, `[hand]`, each with its reason. A hand's way has no plant bill and no least size; it holds its hands' tools. The export writes, for each good a works makes, the first decade from its own first year in which a hand could make it, the cheapest such way, and every good it takes that is none of the world's folded through that good's own hand's way (`data/matter/by_hand.toml`). The world's goods it takes are bought. Each entry has its hours, inputs, heat and tools, and two readings: the hours wholly by hand from the ground, and by matter's cheapest way.

**The count.** 82 of the 209 goods a works makes have a hand's way; **65 of the 83 known in 1750**. The 18 of 1750 with none: beer, building, services, care and rails, for which no good of matter's stands; cast iron, porcelain, coke, zinc and a lining for 1,400 C, which want more heat, a coke oven or a retort; flax cloth, cotton and hemp, whose crops matter ploughs only with a beast; and the hand press, the slide rule, the seed drill, the stage coach and the coal cutter, whose rows need the key of their own idea.

**Read against sources.** A day of ten hours, the hand file's (Rankine 1858). Matter's hours are those of its rows by hand in 1750.

| | matter's hand's way | the source, read | matter against it |
|---|---|---|---|
| Yarn | wool 8 hours a kg, cotton 10 (`living.rs`) | commentators' "sturdy woman" spun a pound a day, 22 hours a kg; most spinners' own records show under half of that, over 44 (Humphries and Schneider 2019, Economic History Review 72:1, as the Economic History Society's summary gives it) | 2 to 5 times too quick |
| Cloth, the weaving | 2.5 hours a m² | "a very good hand weaver" wove two pieces of 9/8 shirting a week, "each 24 yards long" (Baines 1835, p. 240): 45 m² a week, 1.3 to 1.9 hours a m² at 60 to 84 hours a week | 1.3 to 1.9 times slow |
| Nails | the smith's wrought iron implement, 4.0 hours a kg of iron worked | a common smith 200 to 300 nails a day, a smith used to nails 800 to 1,000, boys who made nothing else over 2,300 (Smith 1776, I.1); a sixpenny nail at 7 lb a thousand (Jefferson's Farm Book, p. 110): 10.5 to 15.7, 3.1 to 3.9 and 1.4 hours a kg | between the common smith and the nailer |
| Pins | none: matter has no pin, and its nearest step, iron wire drawn by hand, takes 0.28 hours a kg (0.46 wholly by hand) | ten men, twelve pounds a day, 18 hours a kg; one man alone "certainly could not make twenty" a day at 4,000 to the pound, over 4,400 (Smith 1776, I.1) | matter lacks the pinmaker's steps |
| Bar iron | the bloomery, 0.54 hours a kg wholly by hand, with 1 kg of charcoal and 2.8 of ore a kg | 14.6 kg of charcoal and 12.3 of ore a kg of iron (Sim and Ridge, as Devereaux 2020 gives them); a cord of wood, about 254 kg of charcoal, takes a day to cut and three to ten to burn: 2.3 to 6.3 hours a kg of iron for its charcoal alone | 4 to 12 times too quick before the ore, the smelt and the forging |

What it says, Claude's reading: matter's hand rows are too quick where they are not the main trade's own source (spinning, the bloomery and charcoal), and right for the smith. Against matter's cheapest way of 1750, bar iron wholly by hand costs 2.0 times as much (9.8 hours a load against 4.9), where Smith's nailers and pinmakers stood 3 to 240 times apart from the lone hand. If piece 3 reads these rows as they stand, the hand's way will undercut the bloomeries and the spinners far too often. The rows are to be mended in matter from the sources, before piece 3, and no factor put on them.

**Mended, 20 December 2026.** The rows were read again from these sources and others, in matter, with no factor (the devlog of that day has the table): spinning by Jefferson's trials, wool 30.6 hours a kg, flax and hemp 24.1, cotton 114.6 with its carding and roving (Guest 1823); silk reeled at 13.3 (Chandra Reddy 1993); the colliers at Devereaux's two and a half days a cord; the bloomery at Cleere's smelt of 1969 and the smith's 4.04 hours a kg, 15.2 hours and 14.6 kg of charcoal a kg of bar; pins in two rows, Smith's lone hand (4,409 hours a kg) and his small works (18.4, a key of its own, `manufactory`); flax, hemp and cotton dug with a spade; the hand press, the slide rule, the stage coach, the seed drill and the jenny counted as a hand's work. Bar iron wholly by hand now costs 61 times matter's cheapest way of 1750, and 70 of the 81 goods known in 1750 have a hand's way. Weaving, nails and the finery were not mended.

## Small works live in houses, 20 December 2026

Stella, 20 December 2026, after a playtest:

> There's just too many small works. I think when the works are small, they shouldn't be visible. They're kind of a workshop in someone's house. And it's only when something really significant is being made in a town that can sort of become its own works, I think.

The rest of this heading is Claude's. The map drew a building for every record the core keeps: every named works however small, and every counted record (a town's shops of one step on one cell) as one works of their whole size. On planet 7's settled start that was 5,039 works standing in 1800 and 8,805 in 1900; Granbourne, a town of 6,000, had 266.

**The line.** A works, counted or named, has a building of its own from the year its hands at its capacity first reach twenty: its step's hands at its least size (`works::least_hands`, written into the record's methods as `hands`) times its capacity over that size. Under that it works in its makers' houses, and the town shows houses. Built, it stands until it closes, cold and then derelict as before, though it shrink under the line: a building is not pulled down for a bad year. The cards, the goods window and the map views read the core and are untouched: hidden from the map, not from the books.

**Why not the counted line itself.** W2's twenty sorts steps by their least size, and that is the computer's number, not a picture's. A coke blast furnace, a pottery, a brickworks and the textile mill are counted steps (a least works of under twenty hands), and in 1900 their records stand at 100 to 300 hands on a cell. Hiding every counted step would hide the furnaces. Make machining soft is named and sits at nought hands in 1,483 records. So the line is read on each record's own hands, with the same twenty. A record of twelve smithies with sixty hands on one cell is drawn as one works: a street of forges is the trade's works there, and that is what a player should see.

**Counted** (`isostate-viewer` `scatter::built_from`; the islands' totals by ISOSTATE_TIMING, the towns' by ISOSTATE_TOWNS; `ISOSTATE_WORKS=all` draws them all again, as before), planet 7 settled, one history, the scenery of January:

| | 1800 | 1850 | 1900 |
|---|---|---|---|
| the island, before | 5,039 | 8,028 | 8,805 |
| the island, after | 341 | 1,188 | 1,583 |
| Granbourne (6,000 to 8,800 people), before | 266 | 266 | 224 |
| Granbourne, after | 33 | 47 | 32 |
| Kelthorpe (13,000 to 22,000), before | 407 | 392 | 305 |
| Kelthorpe, after | 21 | 84 | 78 |
| Glenwick (56,000, then 20,000 and 36,000), before | 588 | 336 | 311 |
| Glenwick, after | 121 | 57 | 89 |

`examples/works_drawn.rs` counts the same in the core, at work in the year.

**Not done.** No sign of a trade on a house: a smith's chimney or a sign board would need the houses to know which trade is theirs, which they do not, and a sign on a house picked at random would say nothing true. The ground the core counts under works (`Replay::works`) is still drawn as yard ground where a works stood: with the shops in houses, some of it lies bare between the town's streets in 1900 (Glenwick's south-east). Either the houses take works ground no works stands on, or the ground follows the yards drawn.

## W3's numbers: least sizes and the gain from size, 21 December 2026

Claude's (least-sizes). **Built:** every row's least works (`K0`) is now a source's or a rule from one ([goods-choices.md](goods-choices.md), "The least works in hands"); the measures are in the devlog of that day. **Proposed, not built:** the form of the gain from size, which lies in `econ::unit_factors` (`econ.rs`, another builder's while the market is reworked).

**What a unit of a trade's own size is.** K, and K0 with it, is loads of the trade's good a month of capacity; matter's bill is goods for each such unit. A card's labour is written so that a works at K0, at the skill it is found with (A0), spends matter's own hours a load (`compile::labour_at_usual_size`: hours over a month's hours, times A0 over 1.8; `unit_factors` gives 1.8 at K0). So the hands of a works at its own size are K0 times matter's hand-months a load. Until 21 December 2026 K0 was a value (450 hours' worth of output a month) with no tie to the hands: a trade whose load takes little work (bricks, 0.0007 hand-months a load) had a least works of a tenth of a hand, one whose load takes much (medium machining, 247) of 890 hands. Since then K0 is set from the hands (or a source's plant), so the factor of `unit_factors` reads against a works somebody worked.

**What it is today.** A works of capacity K pays `1 + 0.8 r` times its book labour, `1 + 0.2 r` its heat and `1 + 0.1 r` its inputs, r = sqrt(K0/K) capped at 10. At K0 that is 1.8 times; at four times K0, 1.4; with no end, 1. Picked by hand.

**What the sources say.**

1. *Plant.* A process plant's cost grows as the 0.6 power of its capacity: R. Williams Jr., "'Six-tenths factor' aids in approximating costs", *Chemical Engineering* 54 (12), December 1947, and F. T. Moore, "Economies of scale: some statistical evidence", *Quarterly Journal of Economics* 73 (1959), pp. 232-245, both as Wikipedia's "Economies of scale" gives them (read 21 December 2026; the papers themselves were not opened). The exponent for coal-fired power stations is 0.7 to 0.9 and for nuclear ones 0.4 to 0.6 (D. L. Phung, *Theory and evidence for using the economy-of-scale law in power plant economics*, ORNL/TM-10195, 1987, abstract read).
2. *Labour in a process plant* (chemicals, refining, cement, paper) is "not greatly influenced by changes in plant capacity" (the same Wikipedia article, read; its source not opened). The 0.2 to 0.25 power often quoted for a chemical plant's operating labour is from memory, not opened.
3. *Labour in manufacture.* In American establishments of 1850 to 1880, with capital a worker held fixed, labour productivity in a steam-powered establishment rose 0.011 in logs for every ten workers more (standard error 0.004), and a steam factory of 16 hands or more stood 0.140 above a shop of the same power (Atack, Bateman and Margo 2008, Table 3, column 3 and 4, p. 193; establishments over 1,000 left out). Among shops of the hand the gains of dividing work "were exhausted at relatively low levels of output" (p. 187, after Sokoloff).

**Proposed form, by kind of plant,** for the builder of `econ.rs`, with s = K/K0 (and no gain or loss beyond what is written):

| Kind | Labour a unit | Plant a unit | Source |
|---|---|---|---|
| A shop of the hand (no plant bill, worked by hand) | 1 at every size | 1 | ABM 2008 p. 187 |
| A factory (plant bill, or needs an engine or current) | s^-0.15 from K0 to 60 × K0, then flat | s^-0.2 | ABM 2008 Table 3: 0.011 a ten hands from 16 to 500 hands is a factor of e^0.53, about s^-0.15; plant from Phung's 0.8 |
| A process plant (furnace, kiln, chemical works, power station, gasworks) | s^-0.75 (labour as the 0.25 power: from memory, so picked by hand within source 2) | s^-0.4 (the six-tenths rule) | Williams 1947, Moore 1959 via Wikipedia |

Under K0 the curve goes on as written (a works at half its least size pays 2^0.15 = 1.11 times a factory's labour a unit), with no cap of 10 and no 1.8 at K0: a works at its least size pays its book. The kinds can be read from matter: the plant bill and `hand_way`'s marks say shop or factory (`compile::Sizes`), and the process rows are those whose bill's kind is a furnace, kiln, oven, works of chemistry or a power station.

**What the founding and growth rules need of these sizes** (`works.rs`, `plans.rs`, `firms.rs`; not changed here):

- *Found at the least works, or not at all, where the plant cannot be divided.* `entry_K` founds at a tenth of the town's trade and never under 0.4 × K0. A factory of 16 hands founded at 6 is a shell that pays 1.26 times its labour today; under the form above it would pay 1.15. A works that cannot be divided (the bill's plant) should be founded whole or wait.
- *Growth by the works' own earnings, not by the town's room.* The year's room (`year_room` 0.15 × `room_share` 0.34 = 5% of a month's trade a year for one works) holds a leader down while new small works take the trade. With least sizes of 16 and more, the room's floor of "one smallest works" grows; the room should go, as the design says, once plant is paid for as it rises.
- *Close what never reached its least.* A shop under 0.03 × K0 closes; with K0 counted in hands that is half a hand for a factory, so the rule keeps its sense, but the review should also close a works that stays under its least size and loses.
- *Count hands by the shop, not by the record.* Least sizes over `counted_hands` (20) turn rows into named works (fewer, larger records); the speed bar should be read again after this lands.

## What else it touches

- **Honest goods** ([goods.md](goods.md)) supplies the steps. A good that cannot leave the yard has no market, so the count of goods follows from matter.
- **Incomes from work and property** needs to know who owns a works. Until that piece, owners are the households and landlords of its town, as now.
- **The goods screen** shows what is made and used inside a works apart from what is sold, with the same bar hatched.
- **Saves** must keep the steps of every works. Build W1 after saves keep the world, or change both together.
