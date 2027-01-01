# 18. The screens

One window holds everything, from the start page to the last tooltip. In a game the region fills it, with one panel on the left, the maps on the right, and three hundred years along the bottom. Whatever the player points at can be chosen, and panel, map and graph all turn to it. This page follows a player through the game and says which question each screen answers. The maps and graphs have [their own](19-the-map-views.md). [Pictures](pictures/README.md) show an earlier version.

## What holds on every screen

- **Three things are chosen at any time: a place, a good and a year.** With the town of Blackford, coal and 1861 chosen, the panel tells of Blackford's coal, the map shows what coal costs everywhere, and the graph shows Blackford and the region since 1750.
- **Labels on the screen, sentences in the tooltips.** "On any ui element there should be not much in the way of sentences, sentences go into tooltips" (Stella, 26 Nov). A panel holds terms with their numbers, bars, small graphs and links.
- **Nothing jumps while the years run.** A good that nobody makes any more turns grey and keeps its row. A ranking keeps the order it was opened with, marks the rows that have since risen or fallen, and is sorted anew when asked.†
- **A fact is told in one place,** and everything else links to it.
- **Every screen opens at once,** and says so if something has to be worked out first.
- **The screens speak of the region,** never of the program or of how it divides up the land.

## The start page

*Go on, or begin something new?*

Behind the page the game itself is running: a town growing, a railway seen from close by, a herd on the move. In front is a short list: Continue (with the last game's name, year and picture), New game (the planet page), Surprise me, Load game, What's new, Settings, Credits, Quit. Later, last of all: Physics.

**Surprise me** turns one number into a planet, a start, one change to the region, and a question to watch.† "Coal: none. What do people burn once the near woods are cut?" "The largest town's main trade: forbidden. Where does the trade go, and what do its workers do?" A card holds the question and names the pages and map views that show the answer. The change is an ordinary edit and can be taken back. A friend who types the same number gets the same game.

## The planet page

*Which world, and where on it?*

Making a planet, loading one, picking a region and starting there are one page: "maybe the planet screen and the game start screen need to really be the same" (Stella, 17 Dec).

| Where | What |
|---|---|
| Left | The kept planets, each with name, number, picture and the games played on it. Above them, New planet |
| Middle | The planet as a globe or a flat map, also while it is being made. Layers: ground, height, climate, plates, rock, ores. A click tells what a place is like |
| Right | The planet's settings. Under them the card of the region, and Start |
| Bottom | The planet's own past, age by age, which can be pulled back and forth |

Changing a setting makes nothing yet, but small pictures beside it show what it does. When the player presses Make, the planet forms before their eyes: plates drift, mountains rise, ice comes and goes, rivers cut their valleys. One line says how far it has got: "Age 6 of 10 · two continents meet". The making can be stopped at any age, which leaves a younger planet, or taken up again from an age with other settings ([3](03-the-planet.md)).

A planet gets its name when it is kept, and a changed one is kept beside the old.

The region is a rectangle of one of three sizes ([3](03-the-planet.md)). A click puts one down, and the player can move it, stretch it or draw another of any size. Its card says what a year of it takes on this computer, how much land it has, its climates, what lies in the ground, what is missing and what that rules out: "No tin. 14 goods cannot be made." Too much or too little land gives a large warning, and no more.

## Before the first day

*What kind of beginning?*

There are five choices, each already filled in: how large the region is, with what a year takes in each size; the start (half settled, settled, or new land, [15](15-three-hundred-years.md)), how full of people the settled part is, the name of the game, and the rules, which are folded away as "the game's own".

While the region is made ready the planet turns until the region faces the player, with its outline drawn on it, and a line says what is being done. Then the view goes down to it. "love the loading screen spinning the world!" (Stella, 21 Dec).

## The frame of the game

| Where | What |
|---|---|
| Left edge | A box that finds anything by its name: a good, town, works, idea, law, map view or term.† Under it a narrow rail of pages: Goods, Towns, People, Ideas, Money, Government, News. At its foot Edits, Rules and the menu |
| Beside it | One panel, which can be closed. The trail at its head, "Region › Blackford › Coal", leads back |
| Top right | The date, play and pause, the speed |
| Right edge | The maps |
| Bottom | The timeline from 1750 to 2050, with a tick for each great event and each edit. A graph grows out of it |

Goods, Ideas and News come further down. The others tell of the region or of the chosen town:

| Page | Question | What is on it |
|---|---|---|
| Towns | Which rise and which fall? | All towns with people, wage, growth and main trade. A click chooses, a double click goes there |
| People | How do people live? | The groups ([9](09-people.md)) with number, work, wage and what it buys. For one group: what it spends on each need, what it changed to when something grew dear, what it goes without, its hours, schooling and property. The ages. The machine nearest to taking over some of the work |
| Money | Who owns, who owes, what does waiting earn? | The year's making as wages, rent and return. Purses by group. What each bank holds, lends and asks. The largest firms, and those that failed |
| Government | Which laws hold, and who pays? | Each law as a question with its answers, since when, and what brought it. Who is for and against each answer, and what it would have cost or given them last year. Taxes in, spending out |
| Edits | What have I changed? | Everything done by hand, newest first, and the edits that touch the whole region |
| Rules | What is given in this world? | The given numbers of [page 2](02-principles.md), such as patience. Each has its unit, its source, and a dot where it differs from the game's own |

## Choosing a thing

*Why is that there?*

A click on the thing itself chooses it, and its card opens in the panel. Whatever can be seen can be clicked. "I can see some works that I can't click on. Oooop they just closed maybe that's why" (Stella, 21 Dec): a thing that has just closed answers as well, and says that it closed, when and why.

| Click on | Its card shows |
|---|---|
| A town, by its name or a building | When it was founded and why there, its people and market area, what a wage buys, what it sells and buys, with whom, and what carriage and merchants take in between, its rents, what it knows, its story |
| A works | Profit, margin, labour and capacity used; its inputs beside its outputs, with where they come from and go to in the tooltips; its recipe and its firm. The sum its founders did (price less materials, fuel, wages, transport and land), and what the next best place would have come to.† What it has done since, in order: grew, changed its recipe, laid off, closed, each with its reason |
| A firm, from one of its works | Its works and owners, its profits over time, what it holds, owes and is building |
| A road, bridge, canal or railway | When it was built, by whom and for how much, what passes each way, the toll, how full it is, what it saves against the next best way† |
| A mine, or ore on the map | The ore, how deep and how rich, who found it, how many years the known part lasts |
| Open land | Its use, soil, slope and weather, its rent and what that is made of, who works it, its market town and the cost of getting there |
| A street or a house | Who lives and works there, rent, storeys, since when |
| A train, cart, boat or animal | What it is, what it carries, from where to where. The view follows it until let go |

**How a card is built** (Stella and Claude, 26 Dec). What is wrong stands at the top, in red and in a sentence: it cannot find labour, transport eats a third of the price, people go hungry. Then up to four headline numbers, the same ones in the same places on every card of a kind, so that ten works can be clicked through and compared. Then what goes in beside what comes out. Every other row is shaded.

"Putting breakdowns in tooltips allows cards to be a lot denser with only headline numbers." So a sum shows only what it comes to, and its lines stand in the tooltip of that number. They have to add up to it. A heading that is hard to name is mostly a part that should not be there.

## Goods

*What is made, and out of what?*

Three hundred goods are too many to step through, so there is no next and no previous. A good is found by typing part of its name, by opening its family ([7](07-the-goods.md)), in the ranking, or by clicking its name anywhere.

**The ranking** is the page as it opens, and does here what the production page does in Factorio. Each good has a row: supply, demand and balance, each in the good's own unit and over the last twelve months, and the price. "Those, by the way, should be the terms we should use" (Stella, 26 Dec). Demand is what was used and what was asked for in vain. The rows sort by any of these, by weight, growth, or how far a good has strayed from its own trend, and a star keeps a good at the top.

Goods are held against one another by a **steady price**: the middle of a good's yearly prices over all years, with the rise of all prices taken out of each. "Use the historic all-time median price times the current throughput of that good" (Stella, 26 Dec). So the ranking and the lines above it move when more is made, and not when a price goes mad.

Above the rows the largest goods run as lines over ten years, fifty, or all. No graph with several lines is ruled by one that runs away: its scale reaches to twice the height that the highest line keeps below for nineteen years in twenty, and what goes beyond has an arrow and its number at the top.† With a town chosen, the ranking is that town's.

**The card of a good** begins with who makes it, where it goes and what it costs. Then:

- its price taken apart into materials, fuel, wages, ground, carriage and what the owners get, and how much each part has moved;†
- the recipes known, and what the good would cost by each;†
- what it is made from and what it goes into, each with its share.

**A chain** is followed one step at a time, from nails to wire to steel to iron ore, or from steel to all that is made of it. The whole web is never drawn at once, because nobody can read three hundred boxes.

**The making of a town** is a picture of flows as wide as their value: on the left the land, the mines and other towns, in the middle the town's works, on the right households, builders and other towns again. Its foot says how much of the whole it shows: "58 of 96 flows, 97% of the value". The region has the same picture, with the trade between its towns in the middle.

## Ideas

*What is known, and what does the next thing wait for?*

The ideas are a tree, "flowing from top to bottom, so that you can see clearly sort of precursors" (Stella, 20 Dec), with the years down its side. Each idea is a box with a small picture and a name, and hangs from what it needs. The box says how it stands: known in 12 of 40 towns, within reach, waiting for a named thing, or too early for its time.

With a town chosen the tree is that town's. What it knows is filled in. What is close is outlined, with what is lacking: "Engine works · known in Oldmouth, 40 km away · no iron in use here".

The same ideas can be laid out as lines over time, which begin where an idea was first had and thicken as it spreads, with a red mark at our own history's year ([13](13-ideas.md)). In both pictures the player can teach a town an idea, hold one back, or move its earliest year.

## News and stories

*What has happened, and how did it come to this?*

The region has its own newspaper. An item is a headline of up to eight words with one or two sentences under it.

A thing earns an item by being the first of its kind, by its size, or by passing a mark: a town overtakes another, a harvest fails, a price runs far from its usual level. The item's tooltip gives the number that earned it. The few in each decade that a history would keep are shown, and the rest on request.

The largest slide in at the edge as they happen, without stopping the clock or covering the panel. A click goes to the place and the year. The player picks the kinds: hunger, harvests, markets, towns, inventions, works, laws, edits.

**A story** is the past of one town on one page: a graph of its people, its turning points marked, and at each of them what had changed. Stella wrote one after watching a town:

> "Garing sat on the most fertile land in the region and so it grew a bit in the early 1800s as it could trade cheaply with other towns. When railways came along in the 1890s, it grew a lot more since that grain could move further cheaply, and Garings population peaked around 1950. However, because of improvements in agriculture, after 1950 other richer cities could support themselves on farmland nearby, and Garing went into a steep decline." (Stella, 6 Dec)

The game tells it from its own record: what the town sold and to whom, what carriage cost, when its buyers began to grow their own.† It names a cause only where the record shows one, and otherwise says that it does not know.

The region's story is its **chronicle,** which opens by itself when 2050 is over: the first year beside the last, one graph, the great events, and the player's edits among them. It can be kept as a picture.

## Time

The date shows day, month and year, and its tooltip the day of the year. The speed is one word with slower and faster beside it. If the computer cannot keep it up, the pace it does keep stands underneath. A click on the timeline ahead of the present runs on to that year and stops.

Pulling the timeline back shows an earlier year at once, with its map, cards and prices. Letting go returns to the present. The player can also stay, and let the years run on as they did or change something.

What a card says of an earlier day is what the line, the map and the tooltip say of it. Every figure is that of its month. Two steps lead there. At once the region is told from the end of that year, with what was written down of the month put back. Whoever stays has the month lived again behind the picture, out of the year that was kept before it, and some seconds later all of it is there: who worked where, what each group had, what each purse held. A line over the panel says which of the two one is reading.

The season can be held still, or set with a slider, while the years go on. The land then keeps the light of one June.

## Changing the world

*What follows if I change this?*

An edit stands on the card of the thing it changes. There is no bar of tools, "because there's just too much to edit, and I don't want that to be the method that people edit" (Stella, 17 Dec).

**Control and click** (⌘ on a Mac) changes a thing where it stands: "control clicking in the ideas panel for that town", and "control click in general could change a thing" (Stella, 26 Dec). While the key is held, whatever can be changed has a bright edge. A click opens its form beside the pointer, and Enter does it. In the idea tree of a town an idea is taught or taken away at once. A title, or a thing on the map, opens the list of all that can be changed about it. A result, such as profit, a wage or a price, cannot be set: with the key held it says what would move it.

The same edits stand folded at the foot of the card, for whoever does not know the key.

| On the card of | The player can |
|---|---|
| Anything with a name | Rename it |
| A town | Give or take money or goods, such as grain in a hungry year, bring or send away people, make a harvest good or bad, teach an idea, forbid a trade, found a university |
| Open land | Found a town, build a works, open a mine, raise, lower or level the ground, lay down or take away ore and woods |
| A works, a mine, a way | Close it |
| Two towns, clicked in turn | Build a road, canal or railway between them, after seeing its line and its cost |
| A good or a recipe | Forbid it, allow it, change what it needs |

Laws, ideas and rules are changed on their own pages. An amount is picked from a short list (a tenth more, double, half, none) or typed. A brush serves only for what is spread over ground: ores, woods, soil.

What an edit makes out of nothing, such as coins or a bridge, is entered in the books as made by hand, so that they still balance. Every edit has a tick on every graph, an item in the news, and a row on the page of edits.

An edit can be set for a later day, and a stake stands on its ground until then.

One key takes back the last edit. If years have passed since, they are played again without it, after the game has said how many and asked. On the page of edits any single edit can be switched off in the same way.†

## Two histories

*Did my change do that?*

An edit in an earlier year begins a second history there, and the first is kept. After an edit in the present the player can ask for one, and the game then also plays the region left alone. The timeline forks at that date.† The player goes on in one history and watches the other.

Every graph then has two lines and a shade in one ink: **solid** for the game as played, **dashed** for the region without the edit, and a **shade** round the dashed line. The shade is as wide as a handful of other histories spread in which nothing was changed but a single coin, moved from one purse to another ([21](21-what-it-must-carry.md)). Where the solid line runs well outside the shade, the edit most likely did something. Inside it, nobody can tell.

A card sums it up: "Since March 1860 · 40 years". It has a row each for people, what a wage buys, rent, output and the price of grain, with both histories, their difference, and how far the coin histories spread. A difference smaller than that spread is printed faint.

## Tooltips and words

*What is this, and how did it get there?*

Everything with a name or a number answers when the pointer rests on it. "You hover over something, and then you can see how that thing has moved over time" (Stella, 20 Dec). A tooltip holds, in this order: the term; its value here and now; its line over the years; the parts it is made of; one to three short sentences on what it is and what moves it; links.

It opens after a moment. If the pointer stays, a small ring fills and the tooltip locks. The pointer can then move into it, and a word inside opens the next. Escape closes them all. Together they are a small encyclopedia of the game, the region and economics.

There are three kinds of link. A term (blue, dotted) opens its tooltip. A thing in the region (brown, solid) takes the view there. Wikipedia (plum, with an arrow) opens in the browser.

A label is one to three words long and uses the ordinary term of economics or of the trade, always the same one. What these pages call hands, carriage, coin and waiting are *labour*, *transport*, *money* and *return* or *cost of capital* on the screen, and what is left over is *profit*. The player is *you*. Tooltips are matter of fact and in the present tense. News and names may use the words of their time, and a joke where it fits. Every number has its unit: tonnes or the good's own count, a price for each, shares in per cent. A number that stands by itself is short (£61.3M), and that it is by the year is said once, in the heading.

## Notes, kept games, settings

- **Notes.** One key opens a line to write in while the game runs. The note is kept with its date, its place and, if ticked, a picture. A list of notes leads back to each place.
- **Kept games.** Each shows its name, planet, region, date, people and a picture. A game keeps itself every few minutes, at every pause and edit, and on leaving. Earlier states are kept too. Games can be copied and deleted.
- **What's new.** A few short items for each version. "Anytime a changelog is funny, it makes it into the release notes" (Stella, 15 Dec).
- **Settings.** Window (everything fits one of 1280 by 720), picture quality, frame rate; how much taller than life the hills are drawn, up to three times; the loudness of each kind of sound; the size of all text, up to double;† which news slides in; every key.
- **Colours.** No map and no graph tells things apart by hue alone. Scales run from pale to dark, and lines carry their names.†
- **Credits.** They say plainly what an AI model did in the making of the game, and hold the licence of every recorded sound.
- **Keys.** Space plays and pauses, ↑ and ↓ change the speed, → and ← step a month, with Shift a year. The view moves with W A S D or the mouse, and zooms at the pointer. M opens the map views, C cuts the ground, N takes a note, Ctrl+Z takes back, Ctrl+F finds, Tab hides all but the region.

There is no tutorial. The game comes with a few planets ready made, so that a first game starts in seconds, each good for another kind of game: a middling one, one of lakes, one of mountains, one of great rivers, one of islands and straits. In its first ten minutes a road is laid, a works opens and an idea arrives, and the player has changed one thing and read what followed.

## The physics screen

*What if matter itself were different?*

Later, last of all. It begins with what people need: "start on the consumer needs. That might be the place to start, and then you'd be able to click and expand boxes and so on, a bit like a graph" (Stella, 17 Dec). Warmth opens into the goods that give it, a good into its recipes, a recipe into its materials, a material into its elements and properties.

The player changes what is true of the world or what a body needs: gravity, the strength of a metal, how common copper is, the heat in coal. Prices and wages cannot be set, because they are worked out. Small trials answer on the spot: how is a viaduct seventy metres tall built in this physics, and what does it cost? Before a game begins, the page lists the goods that can no longer be made and the recipes that are new or gone. A physics is named and kept like a planet. Earth's own can be copied and is never changed ([6](06-matter.md)).

## Signs that it works

- A player who has never seen the game gets from the start page to a running region by guessing.
- Click on any works, and three clicks later it is clear why it stands there.
- From a nail one reaches iron ore, and from coal everything that burns it, without going back to a list.
- With the years running at full speed a panel can be read, and only its numbers move.
- After a town has emptied, its story explains it to somebody who never saw it.
- When an edit cannot be told from chance, the game says so.

## Open

- How long the pointer rests before a tooltip opens, and before it locks.
- How the rest of the language should sound. Some six hundred phrases were put into ordinary words on 26 December, and Stella expects another pass.
- Whether a second card can stand beside the first, to compare two towns.
- How many histories of one game are kept, and how the timeline shows more than two.
- How two hundred ideas fold so that the tree fits a small screen.
