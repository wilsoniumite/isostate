# The numbers of the world: what to lift

For Stella. The list itself is [numbers/world.csv](numbers/world.csv): 400 rows in four parts. 76 numbers I would change, 96 that agree and only need their source written beside them, 193 to read beside a run and never steer by, and 35 of the old game's numbers that were fitted by hand and must stay behind.

## In short

The new draft states 976 numbers in its rules. On my count 11 are marked as read in a source. The old game is less well founded than it feels, too: its own rules page counts about 350 numbers picked by hand. But it also did real reading, and that reading lies in places its rules hardly use: the tables of `isostate-matter/data`, the page `docs/designs/pops-sources.md`, and six branches never merged (`wants-sourced`, `coal-dear`, `rail-true`, `steep-2`, `hours-2`, `carriage-sourced`). That is what I took. I opened none of the sources again. "Read" in the list means the old page says somebody did.

What surprised me: where both have a number, they mostly agree. Wheat and barley, digging, the steepest railway, the years of 54 ideas, give or take one. For those, lift the source line and change the mark. The trouble sits in a dozen numbers that decide a great deal.

## What I would change first

1. **Too many people on the land in 1750.** The draft puts 78 in 100 people in the country and lets 78 in 100 of those live from the land: 61 in all. Broadberry and others have 37 in 100 of all workers in farming in 1759. An older reading, from memory, has 45. Everything a town makes on the first day hangs on this.
2. **Medicine is far too weak.** I worked the draft's death rates through by hand. The best fed family in open country, with every idea up to 1998 and good care, lives 68 to 72 years. All of England and Wales lived 81. From the healthy districts of 1850 to the whole country in 2018 the real tables cut the yearly danger of the young to a 46th, where the draft's ideas together cut it to a sixth. For ages 15 to 64 it is a sixth against two fifths. The list gives the product for three stretches of years, to be shared out among the ideas.
3. **How long people work is said six times, with five values:** 2,500, 2,800, 3,000 (twice), 3,130 and 3,150 hours a year. Voth read 2,576 for 1760. He also found that hours then rose by a third to 1830, before they fell to 1,650 by 2000. One number, in one place.
4. **The first wage is said five times, with three values.** A building labourer had 13 pence a day in 1750, not 16. That is 0.0054 pounds an hour, which only the farms have right.
5. **What a year of learning is worth** is 0.06 in two places and 0.08 in a third. A craftsman earned one and a half times his labourer in every decade from 1750 to 1910. With the draft's four years for a mason that asks for about 0.11.
6. **What households spent.** The weights of the wants were aimed at 55 in 100 on food in 1750, and gave 20 in 1900. Labourers' own accounts say 75 to 83 in 1796, a dear year, and 63 in 1904. The file admits the second. I would aim again before anything else about wants is touched.
7. **An open fire warms half as well as the draft thinks:** about an eighth of the coal's heat, not a fifth. A fifth is what Rumford's narrow fireplace of 1796 gave, which could be an idea of its own that halves the coal. Gas boilers gave half in 1970, not four fifths.
8. **A farm horse worked 1,020 hours a year, not 2,200,** and ate all year. An hour behind the plough then costs about twice the feed. (New York farms, 1911 to 1914, so not certain for 1750.)
9. **The sea holds too few fish.** The North Sea gave about 6 tonnes a square kilometre in 1995. The draft's two numbers can never give more than 1.6. They must be changed together.
10. **Royalties.** The draft pays 6 in 100 to the owner of the ground and expects 10, for every ore. Coal paid 2, limestone 2, lead 10, iron ore 6 to 17.
11. **A slip.** `PLOUGH_HA_HEAD` says 0.5 hectares a head, while the note beside it gives 4.5 million hectares for 6 million people, which is 0.75.

**Tunnels and locks look too cheap.** Six real tunnels came to about 4,600 hours of common work a metre, everything in it. The draft has 844 and a brick ring. A canal lock came to about 127,000 hours; the draft has 7,920 and its walls. These compare a price in money with hours, so hold them loosely, and look once the program can add up a whole bill.

One of the draft's guesses did better than it knew. Its viaducts grow with the 1.9th power of their height. I fitted the masonry of seven real viaducts, 29 to 78 metres high, and got 1.9.

## What the old game learned by running

- **The price of one thing can wreck another.** School and births were read off how many loaves a wage bought. Where grain was cheap the people read as rich, schooled their children long and had few. Planet 7 fell from 4.4 to 3.0 million after 2000, while planet 1, with dear grain, grew from 7 to 11. Read a family's living off all it buys.
- **No sum of money that stands still.** Carriage cost a fixed coin. When prices fell to a ninth, carting cost nine times as much in goods, and the region lost two thirds of its people. In hands or fodder it did not. The draft already does this.
- **A share guessed too large hides as something else.** The land's share of coal was 0.3 by hand. A big pit then dug a fifth of what a small one did a hand, and a tonne took 45 to 180 hours where history took 6 to 9.
- **Do not work a quantity back from a price.** The branch `carriage-sourced` turned a freight rate of 1680 into hay and oats. By its numbers a horse would eat a day's feed to move one ton one mile. In the played history I read, the meadows doubled in 1750 and a third of the people of 2050 were gone. Lift the freight rates it read. Leave the hay.

## What has to stay behind

The 35 rows at the end of the list, with file and line. The largest: the smoothing of prices and hiring, the growth of money at 1.75 in 100, the hurdles for railways, the saving that founds a town, the size of every mine's yield, the spread of tasks from easy to hard, and the sales of the opening, which were measured on the old game's own islands. Also `abroad.toml`: its years are when the old game found things. The good list is `abroad_history.toml`. Of the eleven ranges in `history_ranges.toml`, eight were written from memory, and one of them, the share on the land in 1750, the old game's own later reading disagrees with.

## The new guesses that matter most, with nothing better in the old game

Nobody has a sourced number for these. They are where a few hours of real reading would pay best, in my order:

1. **How readily people move** (`MOVES`, `STRANGER`, `KIN_ENOUGH`). It decides whether towns grow. The old 5 in 100 a year was by hand.
2. **What a child costs a family, and how the wish for children answers.** The old game has rulers, such as 4.15 children a woman to hold a people still at 1681's deaths, and no price of a child.
3. **The weather** (`SKY_SWING` and its shares). It decides how often there is dearth. The old spread was picked because a test asked for it.
4. **How a price moves** (`MARGIN`, `STEP` and the four weights in `market`). The old ones were dampers.
5. **What crowding does to the living** (`CROWDING_KILLS`). London's bills and the registers would say.
6. **What a market costs to hold** (`MARKET_HANDS`), which decides how many towns there are.
7. **How an idea goes from town to town** (`PASSES`). How soon one is taken up at all agrees with a reading: 0.2 here, 0.18 there.
8. **How often somebody founds something, and how trade falls off with distance** (`LOOKS`, `TRADE_BENDS`).
9. **All of banking.** The old branch has 10 in 100, which is yours, and no other reading.
10. **Herds, grass and dung.** Both games wrote them from memory, and the new ones are better thought out.

## Doubts

- About sixty rows rest on a web page read through a tool, a summary, or a work that quotes another. Each says so.
- Nearly everything is England's. Hours, ages and spending elsewhere were different.
- The jobs table on how long trades take describes America of the 1970s. I trust it for the order, less for the years.
- My sums on death rates, freight and field hours were done by hand from the files as they stood this evening. Others were mending them.
