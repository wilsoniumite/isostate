# 21. What it must carry

The other pages say what the game is. This one says how much of it there is, what the player is promised, which things have to be one thing, and what is likely to be added or changed later. An architecture can be judged by this page: take a line of it and ask where in the design it would go.

## How much there is

Sizes to plan for. They come from games already played, and from what the later pages ask.

| Thing | How much |
|---|---|
| Planet | About 350 km from the middle to the surface, and 2,200 km round. Other sizes are a setting |
| Region | 170 by 238 km by default, 120 by 160 and 240 by 336 by name. Larger and oddly shaped ones follow, up to two coasts with an ocean between |
| Ground | About 40,000 square kilometres, 80,000 in a large region. One house, one pit and one street each have their own place in it |
| Time | 300 years, 3,600 months, 15,600 weeks |
| People | About half a million in 1750 where half the land is settled at England's density of the time, twice that in a large region. Some two million by 1950, four to six in a large one |
| Towns | About ten at the start and 40 to 80 by 2050, as the earlier version had: "The game should still be a game, and 110 towns is too many for a person to feel like they can understand" (Stella, 22 Dec). England had some 700 market towns in 1750, so one town here stands for several there. Places smaller than a town, a village with a church, an inn and a smith, are many and have no market page of their own ([14](14-towns-and-land.md)) |
| Goods | About 300 |
| Ways of making them | The earlier version had about 300 found in works and 100 done by hand at home. Most goods should have several, so plan for a thousand or two† |
| Ideas | About 200 |
| Works | Some thousands that matter to a region. Shops and workshops too small to be seen are counted together by kind and town |
| Groups of people | From a few in a village to some hundreds in a large town |
| Works large enough to be seen on the map | Hundreds, each one a place that can be pointed at |
| The computer | An ordinary home computer or a good laptop, with Windows, Mac or Linux. The look has been aimed at a middling graphics card of a few years ago |
| What is remembered | Every price, wage, amount made, used and carried, by town and by good, and whatever a map view can show, for every year since 1750; the last ten years by month; every work, way and building with the year it came and went |

The memory is not an afterthought. Every graph, map view, leaderboard and card draws on it, and so does going back to an earlier year. What it does not hold of a month can be lived again, because the same game gives the same history.

## What the player is promised

- **It is quick.** The bar is another game about a century of economics: "consider how long victoria 3 takes to run its 100 year game. Lets say we want 10 times faster per year at least, that's our worst case bar" (Stella, 15 Dec). That bar stands, and how far off it is stands in `SPEED.md`, with an aim for each size of region that something leads to. The three and six seconds that this page once promised for every year of every region were not to be had. What years really take is said on the page on which one begins, for the computer at hand.
- **It never stutters.** The view moves, turns and answers while the world works. If something has to give, the date slows.
- **One can go back.** Any earlier year can be looked at again, at once, with its map, its prices and its people. From there the player may let time run on again as it did, or change something.
- **Two histories can be compared.** After a change, the region as it would have gone without the change can be played beside the other, and both lines drawn on every graph.
- **The same choices give the same history,** on every machine and every time. A planet's number can then be shared, a fault can be found again, and two histories can honestly be compared. This one is hard: a program made for older Macs and run on a newer one sometimes took another course, and nobody found out why.
- **A game can be left and picked up** in the month it was left, exactly as it was. Until Stella says otherwise, a new version of the game need not open the games of an older one (22 Dec).
- **It says what it is doing** whenever it makes the player wait.
- **It leaves the computer in peace.** Paused, with nothing moving, it draws little; behind another window, next to nothing. A setting limits how many pictures a second it draws.

One property of any world like this has to be known from the start. The smallest change, one coin more in one purse, grows into a different history. After a hundred years such a region has nearly the same number of people as the untouched one, but its wage can stand a sixth higher or lower, and most of its works stand on other ground. So two lines that part are no proof that the player's change did it. The comparison therefore carries its own measure: a handful of further histories, in each of which nothing was changed but one coin, show how far lines part by themselves. One such history is too few to tell.

## What has to be one thing

Each of these is asked for from many places in the game. It has one answer, worked out in one place.† The earlier version worked several of them out in a dozen places, and every new thing then had to be put into all twelve.

| The one thing | Who asks |
|---|---|
| **What a thing costs** here, now, by the cheapest way known here, and with it what an hour of each kind of work costs | Households, works, builders, governments, the player's card |
| **How money moves:** out of one named purse into another, never more than is there, and in a known order when a purse cannot pay everybody. What a purse can pay is its coin, the savings it can draw and the credit it has been granted | Whoever buys, hires, lends, taxes or shares out |
| **What something is worth:** what it will earn, against what it would cost to build again. The sum is one, and each who does it puts in what they themselves expect | Its founder, its lender, its buyer, its owners' books |
| **A project:** what it still needs, who pays, who is at work on it, and when it is finished | A house, a works, a mine, a school, a bridge, a canal, a railway |
| **What it takes to get from one place to another** | Traders, travellers, settlers, whoever sites a works or a town |
| **Who holds a piece of ground,** since when, and what it would cost to have it | Everything that is built, and the picture |
| **What belongs to a town:** its people and their purses, its works, stores, ways and debts. When a district comes under another town, all of it goes along | Markets, councils, banks, the books |
| **What is known here** | Every way of making, building and curing |
| **How one judges,** where several ask the same question ([23](23-how-people-judge.md)) | Families, farmers, owners, merchants, builders, banks, councils |
| **What the player has changed** | The world, the undo, the save, the comparison |
| **What has happened** | Every graph, map, table, news item and card |

## What stands apart

**Physics, planet, game.** "before running a sim, you can generate matter systems (which get saved for themselves), and then on those generate planets (also saved individually, attached to a matter save), and then on those go into sims" (Stella, 10 Dec). Each of the three can be made, saved, named and looked into by itself. Each one is made from the one before and keeps a copy of it, so that a change to a planet never alters a game already begun on it.

**The economy and the picture.** The economy runs as well with nobody looking. The picture shows what has happened, and asks for more when the player opens a card. The economy knows nothing of trees, roofs and colours. The picture decides nothing that anybody in the region would have to pay for, and never works out a second time what the economy already knew.

## What will be added or changed

This is a list of things that are wanted later or that have changed more than once already. A good architecture has a place for each of them, and adding one touches that place and little else.

| What may come | What it asks |
|---|---|
| One more good, material, recipe, machine or idea | Its facts, written once |
| One more kind of building, and the look of another climate | Its bill, and its picture |
| One more kind of way: a motorway, an airfield, a pipeline, a power line | What it costs, what it carries and how fast |
| Another way of dividing people: by trade, by schooling, by sex, by age, by what they own | The groups change. Wages, wants, schools and maps follow without being told |
| A new law or tax, or one that the player invents | Who pays, who gets, what it forbids |
| Another way for prices to be found | One part replaced. This one has been replaced many times |
| Another service of banks: notes, bonds, shares, insurance | One more kind of promise from one purse to another |
| One more map view or graph | A choice of what to show, not a new machine for showing it |
| Regions of any shape and larger planets | Nothing may assume a rectangle or a size |
| Two regions side by side with a sea between them: "maybe we can take the two islands and physically put them side by side (but perhaps with variable sea cost between to model different distances), where emigration pressure from one could influence immigration to the other" (Stella, 26 Nov) | A region is one of several |
| **The family game** | Named families that own things and marry, one of them the player's, with the powers of a family and no more |
| **Politics with a seat for the player** | Groups that want laws, and ways to win them |
| **Plants and animals that descend from one another** | Kinds that change over generations and places |
| **Other physics,** made by the player on the last screen of all | Nothing in the economy may assume Earth |
| Years after 2050 | Nothing may assume an end |
| Other languages | Every word the player reads is kept apart from what uses it |

## How it will be worked on

One designer steers, mostly by playing and by speaking. Several builders work at the same time, and most of them are AI models that know only what they have just read. The shape of the program should suit that.†

- Two people can work on two parts for a day without meeting in the same place.
- Each part can be tried alone: a planet without an economy, a market with three made-up towns, a building in a showroom, a screen filled from an old game.
- A builder can understand one part from its own page and its own door to the others.
- What a part has to remember when a game is saved, the part says itself, once.
- A change can be seen running within a minute or two.
- The whole game can be run without a person: start with given settings, play to a given year, open a given view, take its picture, print its numbers, and stop. Many faults in the look and in the economy have been found this way.
- Tests are few, quick, and about whether it works at all: "the game has to start after a compile, and you need to be able to load into a world, and it needs to get through 5 years, and that's it" (Stella, 22 Dec). Beside them runs the one check that is never switched off: the books balance.

## Signs that it works

- Ask of any row in the table above where it would go. The answer is one place and one sentence.
- Take out banks, or government, or schools, and the rest still runs, poorer.
- A new builder adds a good, a building and a map view on their first day.
- The largest region in its busiest year still turns smoothly under the mouse.

## Open

- **Whether the economy reckons the land in a grid.** The earlier version did, in squares of about two kilometres, with much smaller ones where towns stand. Stella thinks the game suffers from it ([20](20-what-we-learned.md)): "I don't know how easy it would be to get rid of it, but maybe it would be worth trying that" (22 Dec). Squares are easy to count, to compare and to save. They also cut across every stream, slope and field. What would serve better, and at what cost, is for the architecture to say.
- The least computer it has to run on.
