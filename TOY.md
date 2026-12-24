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
| now | 20, 4 | 20, 4 | 20, 4 | 20, 4 | 20, 4 | 20, 5 |

In the small region (120 by 160 km) five towns stay five, with one post more, for twenty years, where they were twelve.
Nothing in the code says how many. What holds the number is the sum itself: after five years a market would pay in 21 of the 4,122
villages of the whole region. In 20 of those 21 nobody has a room in any village within an hour's walk, most of them out on new
land, 60 km from any market. For want of a smith and a baker there was no market in one, and for want of coin in none. Only one run of
luck was counted for so long.

**What is bought once a year.** People go to another town for a clock, a coat or a plough, if that saves them more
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

## What a small region leaves out, and when to help it (a thought for later)

Nobody works on this now. It is written down on 24 December 2026, when it was found that no airfield pays in a region of
this size, for the time when the systems are in and the economy stands.

**Stella's thought.** Matter, bodies and sums in the game are of true size, and the region is not: it has few people, little ground and no
abroad. So some things that happened in reality will not happen here, and airports are "a great example of that". For most of them that is fine: "I'm quite
happy with the fact that airports don't pay in a region this small. That sounds very intuitive to me". But where something is
wanted for its own sake, the game may step away from reality and say so: "a real true representation of this region wouldn't have these
airports, but we're making a diorama here. We want to have that plane, even if it looks kind of like a silly distance for that plane
to be flying." Where to put such a change is the interesting question. It could go as deep as gravity, "but that might have odd counter things";
or into one place, "just the airport recipe is slightly adjusted". And there may be no planes for a second reason: nobody travels for
pleasure yet. "I'm not sure, of course, and we can investigate it more later once we have more of the systems down and more of the economy
stabilized."

**First ask whether it is the size at all.**† "The region is too small" explains everything, so it can hide a fault. On the
day this was written three airways did lie in 1990, by a wrong sum that counted everybody on a road as somebody who might fly; and before that
none lay, since nobody had asked for one. There is a test: open the same country with the ways between its towns five times as long, or with
five times the people. If the thing comes then, it was the size. If it does not, something is broken, and it is mended and not helped.

**Three places to help, the general one first.**†

| Where | What it would mean | What speaks against it |
|---|---|---|
| **How far a kilometre between towns goes** | one figure: on the way from town to town each kilometre stands for some. Trains, lorries and planes then come one after another for the same reason as in life | corn, coal and letters get dearer to send as well, so it moves everything and has to be tried for everything |
| **People who come and go from outside** | the region has an abroad for travellers only, which most real airports live by | the region is closed on purpose (page 1 of the design), and what they bring and take is coin |
| **The one thing itself** | its recipe is made a little cheaper | quick and harmless, but each thing needs its own, and after twenty of them nobody knows what is true |

**Two modes, and one's own** (Stella, the same evening). "A realistic mode, which is kind of, I think, I'd argue what we're building right now, and
airports don't turn up. A diorama mode, where we've kind of tuned things specifically to make things like airports turn up. And then, of course, it's a
sandbox, so people can make their own modes. That's what the physics editor will be, hopefully." It will not be as clean as that sounds: "it's not super
easy or clear to do", but "I do maybe feel like we should split it along those lines, like conceptually".

* **A mode is a named set of changes to what is given,**† and nothing else in the program knows of it. Realistic is the empty set, diorama is the visible list below, one's own is
  whatever somebody has edited. The page on which a game begins has a place for it already: "Rules: the game's own".
* **Every change on the list says** what it is for, how large it is, and what would be true. One switch turns all of them off. A change that is hidden in a
  recipe looks like a fact.
* **Realism is no excuse for a country that dies.**† Stella wonders whether the realistic mode may be "so realistic that, I don't know, the economy collapses and everyone
  dies". But real countries of this size did live in 1750, on this much ground and with these tools. So if ours dies on ordinary ground the
  realistic mode is not too real, it is wrong, and it is mended there. Help belongs to the diorama alone, or the two are soon the same.

**Sorting what goes wrong.** "You can begin to sort certain faults into these buckets", for "what kind of things have been happening that is less a problem with our
fundamental principles and more a problem with the scale of our simulation. That's like the interesting question you're often going to be asking." Whoever reports something that
is not as in life says which of these it is, and how that was tried:†

| | What it is | How to tell | What is done |
|---|---|---|---|
| **broken** | a rule or the code is wrong | a real place of this size had it | mended, in every mode |
| **small** | the region is too small, too empty or closed | it comes when the ways are longer, or the people more | nothing in the realistic mode; a line on the list for the diorama |
| **hard ground** | this planet or this region is so: hills too steep, an ore that is not there | the same rules bring it about elsewhere | nothing, it is the story of the place. The page on which a region is chosen says it beforehand. (Stella thought of richer ore in very high hills: that would be a line on the list) |
| **not there yet** | something people do in life has no place in the game | nobody in the game could want it | built, or left out on purpose |

**The goal, and when to be suspicious** (Stella, the same evening): "our goal is that all the technologies do get discovered in the realistic mode on a nice, sensible
region." On hard ground nobody has to die, and yet it may be "a really boring game". So one can also be suspicious without reason: "you run such a game out to 2000 and you're
like, huh, it didn't discover 90% of technologies. That sounds like a fault, but it may not be a fault, right?" So the ground is looked at first:

| Mark of a risky region | Sensible ground, about† |
|---|---|
| little dry land | 15,000 km² and more, eight parts in ten of the piece |
| rough | most of it under some 500 m, with level ground for lines and fields |
| ores | coal that gives coke, iron, limestone and fireclay within reach |
| goods that can never be made there | ten or fewer |
| poor soil and sky | four parts in ten temperate, and corn that bears |

`iso-run look` says all of it, with a `!` before what is risky. The page on which a region is chosen says it too, in part; a sentence such as "Rough ground and no coal: industry will hardly come here" is
wanted there. A fault in how a country grows counts only when it shows on sensible ground; what kills people counts anywhere.

**Our own test ground was a risky one.** Nearly everything until 24 December 2026 was tried on planet 7, `--quick --cut 120,160`: half of it sea, 9,792 km² of land, no black coal, no
coke, no peat, no fireclay, 21 goods that can never be made, thirteenth of nineteen such pieces. The best of them is **planet 5** (`--quick --number 5 --cut 120,160`): 17,088 km²
of land, coal with coke, iron under a tenth of it, limestone, fireclay, 8 goods. Its whole region is the best of the nineteen as well. Whatever is said about works, ways and ideas is tried there from now on, and on 7 as the
hard ground beside it.

**And the other end: a land of plenty** (Stella, for the tuning phase; "really not right now"). "It might be nice to generate an ultra surplus region [...] where the richness of
ores and stuff is like super, super high and land is mostly flat. And there's like lots of water and canals and high fertility". Her guess, "entirely speculative": it "explodes in terms
of population and then hits a sort of cap, and then it just sort of sits there waiting for the tech to come along, right? Because our techs are exogenous."

* **What it would show:**† a ceiling that rises only when a new idea arrives is what Malthus saw, and no run has shown it yet. And whatever still goes wrong on perfect ground cannot be the
  ground's fault: it is the sharpest of the tests for *broken*.
* **How to make one:**† the planet has settings for most of it: `coal`, `ore` and `oil` up to 20 times the usual, `rain`, `warmth`, `wear` high and `young_ranges` low for flat land, `land`. Nothing sets
  how fertile soil is; it comes out of rock, rain and ice. What it gives has to be looked at with `iso-run look`.
* So there are three grounds to try things on: **plenty** (still to be made), **sensible** (planet 5) and **hard** (planet 7).

**The first fault that was sorted by a trial:** the hunger. With people really eating (`piece/feeds-itself`) this many are left after two years, 1750 and 1751:
planet 5, 295,000 to 248,500 and 226,400 (two kinds of luck); planet 3, 372,400 to 298,800; planet 9, 364,000 to 299,900; planet 2, 342,400 to 310,100; planet 7, 189,400 to 150,000 to 162,500. A tenth to a quarter die
on every ground. So it is broken, and neither small nor hard ground.

**A first sorting,**† from what was known on 24 December 2026; but for the hunger none of it has been tried by the tests above:

| | Bucket |
|---|---|
| People starve once they really eat what they eat | broken: tried on five planets |
| Small shops close within weeks; doctors die out; clerks are learnt four times over | broken, but only planet 7 was looked at |
| No airfield in 1990 | small, and not there yet: nobody travels for pleasure or beyond the edge |
| Nearly every town of 1950 gets an acid or cement works of its own that runs at one or two in a hundred: the smallest there is makes fifty times what a town uses | small, and broken: one works for the region would do |
| The price of a thing leaps a hundredfold for one market day | broken, and perhaps small: few towns and few sellers make thin markets |
| Hardly a railway lives past 1950 or so | not known: seen on planet 7, which has no coal to carry; the hours of a lorry are in doubt as well |
| No limestone, and with it no steel or cement | hard ground |
| Roads round towns lie empty after some decades | not known |

**An ore that the region does not have** is another matter. There the answer is not to help, but that every need has a second way (`every_need`, page 6): going
without is part of the story of that place.
