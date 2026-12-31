# New land that could not begin

31 December 2026, after midnight. Stella had played new land with 0.18.31, "The middle lands of Averil", 1750 to 1918, 4,200 settlers who became 279,000: "it looks like they never made cast iron and skipped straight to wrought iron, and that may have meant some of the ideas never got unlocked, and they got kind of stuck without like railways and stuff." She asked for more than one way to an idea, or simpler requirements, and whether a second town could find it by itself. A copy of the game was opened with `iso-run opened`; `stuck_ideas.py` says for each idea what it waits for, and `iso-run never` what was never made and why.

## What was found

She was right, and it was worse than she thought: **not one tonne of cast iron in 168 years**. But the ideas were only half of it. In 1918 the country *knew* 116 ideas, the coke furnace, the rotary engine and the steam railway among them, and used 45. Three locks of the same kind:

1. **What was never made could never begin.** Nine hundred tonnes of cast iron a month were asked for in vain, by some at 98 pounds where it costs 3 to make. A founder counted what is asked for in vain for no more than as much again as is *bought* there, and where nothing is bought for one order a year (`cost/more.rs lacking`): five tonnes a month, where the smallest furnace makes fourteen. The rule is of December and keeps an old country from building on words. No old country ever showed the fault, for there cast iron is made on the first day.
2. **Ideas came far too late.** Their pace went by the root of the number of people: with 4,000 settlers one of an idea's chances in fifteen. The coke furnace came in 1897, 188 years after its year, the pumping engine in 1879, puddling in 1916. And of 42 ideas whose year had come 17 waited only for goods that nobody used, 11 of them for electricity.
3. **What a farmer wanted and nobody had he could wait for for ever.** The horses that had been landed were gone in 1759. There was no sheep, no hen and no goat in 1918, though the first farm of the list had meant to keep 170 sheep since it was broken.

## What was done

* **No idea is locked** (`knowing/coming.rs`). For each forerunner that nobody knows and each kind of good that nobody uses it comes four times more rarely: the rule by which one town understands another was there already (`UNFOUNDED`). It has only one gate left, its year.
* **It can come again.** An idea came once to the whole region and then had to travel. Now a town that does not know it can find it by itself as well.
* **A small country is no slower than the calendar.** A large one still finds more.
* **Hardly bought is no longer not wanted** (`more.rs`, `ON_THEIR_WORD`): where less than a twentieth of what people need is bought, a founder counts on a quarter of it. As soon as the first has opened the old caution holds again.
* **Beasts come by ship** (`fields/ground.rs by_ship`): whoever comes by sea to stay brings a few of each kind that farmers want and nobody has.

## What came of it

**The copy of her game**, taken up on New Year 1918 and lived on to 1928: cast iron from 1924 on, 735 tonnes in 1928; horses again, three grown a year, and wool. In a first trial that ran to 1931 the ideas in use went from 46 to 66. No steam engine was built in either: it would pay, and the town would put up nearly all it costs, but not quite.

**Two new lands** (planet 3, quick, 120 by 160 km, settlers by sea), old rules beside new:

| | ideas known 1800 | ideas in use 1850 | works running 1850 | hands in works 1850 |
|---|---|---|---|---|
| first | 17 → 30 | 41 → 42 | 1,460 → 1,860 | 9,690 → 9,010 |
| second | 13 → 30 | 35 → 43 | 1,080 → 1,530 | 7,840 → 9,450 |

In both cast iron and engines came with the old rules as well, so whether new land sticks as hers did goes by its ground. Beasts by ship were tried apart for thirty years: horses for good, hens, and more than twice the oxen.

**Old land** (planet 1 from 1836, three histories of four years): homes use -0.2 in 100, works running -1.3, made in an hour -0.6, in no clear direction. In a first form the quarter counted everywhere, and homes had less in all twelve years (-1.2); so it counts only where hardly any is bought.

## What is left

* The steam engine on her land: founders' purses in towns of ten thousand people.
* Of 61 things that would have paid from 1750 on and that nobody ever did in her game many are pits of hematite, limestone, gravel and fireclay that would have paid for themselves several times a year. People dig there for themselves; whether that is why nobody opens a pit has not been looked into.

## Added in 0.18.34: money from more than one town

An engine works would have cost 1,190 pounds, and the town that thought of it could put up 249. A founder laid out his list only at home; a company for a railway had always laid its lists in every town that had heard of it. Now whatever is wanting at home is asked for in the towns within reach, which put in half as much for a stranger (`works/found.rs town_puts_in, where_from`; `FROM_AFAR`). In the copy of Stella's game the first cast iron came in 1921 instead of 1924. On old land (three histories of four years) made in an hour +1.2 in 100, up in 9 of 12 years, laid out +6, hungry 33,500 → 29,600 in all years together. Still no steam engine on her land: water and wind are cheaper there (0.0022 against 0.0024 pounds a kilowatt hour).

And by chance, because a test met other ground: the station of a line and the goods yard beside it could be planned on one spot. Then the line stood in its own way, "taken", and was given up after three tries, also when a player had drawn it (`building/promote.rs stop`, `begin.rs ends_again`). How many railways were never laid for that reason nobody has counted.
