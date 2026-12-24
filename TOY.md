# Few towns, with villages and posts

Built on 22 and 23 December 2026: a region opens with some fifteen towns, up to three market posts and
some three thousand villages. This page says why there are so few and what the numbers rest on.

Its first form also asked for houses and streets fifteen times life size. That is **not** built.
Stella, after the first real pictures: "They look absolutely incredible [...] maybe we don't want it.
Maybe we don't need it." The earlier version suffered from being cramped, large outlines would hide a
sixth of the land under towns, and they would be baked into every game. In their place the picture
alone draws what people built fewer and larger as the eye goes out, as it does with woods. The old
plan is in the history of this file.

All figures are sums made outside the game. † is a guess.

## Why some fifteen

**About ten in the settled half in 1750, 20 to 40† on the whole land in 1900, 25 to 50† by 2000.**
No rule says so. The draft makes 110 because it says a market needs 24 hands: an inn, a smith, a baker.
That is a village.

**The cause.** A full market has somebody in every trade, and where so many people come there are two of
each who compete for the sale, with a hand beside each and a boy between them: five hands to a
trade (`comparison/reading/markets.md`; it was three hands to each *good* before, but a mercer sold hundreds
of goods). In 1750 those are 69 trades, by craft and workshop (Cirencester had 70 in 1791). Seventy hands† more keep
the weights, council, court, bank, post and inns. Together that is some **415 hands**. A town stands where such a market saves the
country round it more hours of walking and carting than those hands cost.

| Hands a market needs | 400 | 500 | **600** | 700 | 900 |
|---|---|---|---|---|---|
| Towns in the settled half | 11 to 14 | 10 to 12 | **8 to 12** | 8 to 11 | 7 to 8 |

So the answer does not hang on my guess. It hangs more on carting: if a cart costs four times
what the files say, there are 16 to 21.

- **One town's country** in 1750 is about 2,000 km², 25 km in every direction. Some 80,000
  people live on it and 11,000 in the town.
- **A pit or works village becomes a town by itself** at 10,000 to 13,000 people, because by then
  it keeps most of those dealers busy anyway. At 15,000† it would keep all of them.
- **On new land,** more than 60 km by road from any market, the old 24 hands are enough for a post:
  nobody there can go anywhere else. That takes about 1,200 people, and fewer where what they
  sell is dear and light, like furs or gold.
- **A town ends** when it no longer saves its keep and also has fewer than 15,000 customers,
  in the town and round it. Cheap lorries alone end no town. It ends as well when those have left who kept it.

**Somebody has to keep it** (24 December 2026). Until then the 415 hands stood in the sum and in no house, and a
village of 300 farmers had a full market overnight. Now two dozen hands who do not farm have to live near
the place, somebody with coin has a hall built, mostly one who lets land round there, and merchants
who sell to those villagers already say that they will come. When half of the hall stands a post opens.
It is a town when six in ten† of the 415 live in its own streets, and is none any more when half of those have gone.

**Hours, and not pounds.** Carting was counted by what a carter asks beside what an hour of common work was paid.
When wages fell and oats did not, it seemed to take ten times the work, and 16 towns became 49 in four years.
It is reckoned in the carter's, the horse's and the wheelwright's own hours now, some 1.35 for a tonne and a
kilometre in 1750.

| Whole region of planet 7, towns and posts | first day | after 1 year | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| before | 22, 4 | 26, 4 | 29, 3 | 35, 3 | 39, 3 | 41, 3 |
| now | 20, 4 | 20, 4 | 20, 4 | 21, 4 | 21, 4 | 21, 4 |

In the small region (120 by 160 km) five towns stay five, with one post more, for twenty years, where they were twelve.
Nothing in the code says how many. What holds the number: after five years the sum says of 26 villages of the whole region
that a market would pay there; the 12 that `iso-run towns` lists have hardly anybody in them and lie 60 km from any. In 11 of them too few live who do not farm, and
in 7 nobody of their town has the coin for a hall. Nobody has looked at what keeps the other 8 from beginning, and
only one run of luck was counted for so long.

**What is bought once a year.** People go to a larger town for a clock, a coat or a plough, if that saves them more
in a year than the journey costs (`people/journeys.rs`). Those who spend much go first.

**Villages.** Some 2,400 in the settled half, 330 people each. Each has a name, a card and, where
300 people live, a church. None has prices of its own: what it buys costs the town's price and the
carriage, and what it sells brings so much less. A town is only ever founded by raising a village, and it keeps the village's name.

**A market is not the same thing as a town** (Stella's idea, 22 Dec: "town is something that is
for the player [...] a market node could be a single work in the middle of nowhere"). There are
three kinds of place where things are traded, and only one of them is a town:

- **A place on a town's land:** a village, a lone works, a pit. It trades at the town's prices, more
  or less by the carriage. Every place has this, at no cost, so there can be thousands.
- **A post:** a market of its own, small and dear, where nobody can reach a town. A camp of hunters
  over a wide country, a mine across the range, the first houses at a landing. It has its own prices
  in the books, and the map shows it as a post and not as a town. It needs the old 24 hands.
- **A town:** a full market, with a name everybody knows.

A post that grows until it feeds a full market becomes a town. One that comes within reach of a
better market ends as a village. So the player counts ten towns, and the economy has as many
markets as it needs.

**Who carts what how far.** The village does the weekly errands. A farm family goes to town some
nine times a year†, 22 km by road on average, seven to eight hours with a cart. A tonne then costs
a carter 22 hours: about 2 parts in 100 of what wheat was worth, and nearly half of what coal was
worth at the pit (both from memory). So corn comes from the whole country, coal hardly leaves its
valley without water, and von Thünen's rings become wide enough to see. Beside 110 towns this
costs the country about one hour of work in a hundred.

## The numbers

In `towns/given.rs`:

| Name | Was | Is | Reason |
|---|---|---|---|
| `HANDS_A_TRADE` | – | 5 | Two rivals with a hand each, and a boy |
| `HALL_HANDS` | – | 70 | Weights, council, court, bank, post, inns |
| `FIRST_HANDS` | `MARKET_HANDS` 24 | 24 | The same number, for a post |
| `MOST_OF_THEM` | – | 0.6 | Of the hands of a full market, those who have to live there before it is one. A guess |
| `OPENS_AT` | – | 0.5 | The part of a hall that has to stand before a market is held there. A guess |
| `FEEDS_A_MARKET` | – | 15,000 people | They keep a full market busy: 600 hands at 25 heads to a hand. From memory: a shop to some 40 people in 1759, two hands each. It stays the same later, when people buy more kinds of things and more of each |
| `MARKET_TRIPS`, `TONNES_A_HEAD` | 6, 1.0 | 2, 0.6 for farm people | The village does the weekly errand; its own bread and firewood never go to town. Whoever lives from works keeps 6 and 1.0 (`WORKS_TRIPS`, `WORKS_TONNES`) |
| `FAR_KM` | 30 | 60 | Two days with a cart. At 30 a dear market pays nowhere. It stands in `cost` now, since no farm sells further off either |
| `IN_TOWNS` | 0.22 | 0.12 | The other tenth lived in small towns that are villages here. England without London, from memory |
| `STREET_LEAST_M`, `STREET_MOST_M` | 60, 500 | 250, 600 true | 375 and 900 on the map: two and nine houses a side past the corner. The lanes of `first.rs` (90 to 260) likewise |

Goods that count: those that can be made with what is known in the town and that a want or a known
recipe asks for. By my count 173 in 1750, 209 in 1850, 247 in 1900, 276 in 2000. So the keep grows to
some 900 hands.

## What is least sure

- What a hall costs and how long it takes hangs on timber, which is scarce: one waited two years for it.

- The three hands, the seventy, the two journeys and the 0.6 tonnes were chosen by people who knew that ten was
  wanted. They can be defended and have no source. A trade directory of one old county town would check them.
- Real coasts and hills will move the first count by a few either way.
