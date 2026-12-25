# 0. The systems

This is the list of what the game is made of. "For the game, for the like, I don't know what we call them, the abstract systems, like this is the canonical list" (Stella, 24 Dec). Every other page, every brief and every part of the program belongs to a line of it. Screens, saving and drawing are not on it.

It is here because of a worry: "if we start talking about all these systems and adding a bunch of new ones, then once again, we'll have a situation where the code architecture isn't actually reflecting the high-level designs correctly" (Stella, 24 Dec). So whatever is new is first given a place here. If it has none, the list is talked over before anything is built.

**A draft of 24 December 2026.** The sorting is Claude's. Stella saw it in short and said: "I like your systems list. It sounds very nicely general. At least off the top of my head right now, I like it" (24 Dec). The managing session then tried to break it with 225 pieces of the game, 104 faults of one week and two dozen stories (`.claude/reports/systems_tried.md`). The five kinds held. Several rows did not, and were changed.

## Five kinds of things

| Kind | How to tell it |
|---|---|
| **Given** | Known before the first day. The game does not change it |
| **A system** | Holds something about the world, or settles what nobody can settle alone. Every fact is held by one of them and by no other. What people want, remember or intend they hold themselves |
| **Somebody who decides** | Wants something, can do something, and remembers |
| **A judgement** | Goes on in one head. Holds nothing and answers one question ([23](23-how-people-judge.md)) |
| **A result** | Comes out of all the others. Nobody builds it |

This page says where a thing belongs. How it has to behave [page 2](02-principles.md) says, and there that page is right.

## Given

| | What it says | Page |
|---|---|---|
| **The planet** | rock, heights, climate, rivers, ores | [3](03-the-planet.md), [4](04-climate-and-water.md) |
| **Matter** | what can be made of what, with how much heat, work and wear | [6](06-matter.md), [7](07-the-goods.md) |
| **Human nature** | what a body needs, what people want and in what order, how patient they are | [2](02-principles.md), [9](09-people.md) |
| **Ideas and laws, with their years** | what there is to be known or decreed, what it waits for and what it gives, and the year before which it cannot come | [12](12-government.md), [13](13-ideas.md) |
| **The first day** | who lives where, what stands, who owns, owes and works for whom, what is known. It has no rules of its own: each line of this page answers for its part | [15](15-three-hundred-years.md) |

Of these the last is worked out by the rules of the others, and more faults have come from it than from any system. The rest is all that comes from outside: "the exogenous things for me were laws, tech, and human preferences, I guess" (Stella, 22 Dec), and the planet with what can be made of it. The region is closed ([1](01-the-game.md)). No goods come over the sea, and no settlers: "I kind of want to remove settlers generally" (Stella, 24 Dec). Then nobody sails away with their coin either.† New land begins with the people of its first day, and fills with their children.†

## The systems

| | What it holds | What goes on there by itself | Page |
|---|---|---|---|
| **The land** | the ground as it is today: weather and water, soils, crops, herds, woods and fish, the ore that is left, and what was cut, drained and dammed | it rains, grows, grazes, floods and wears out | [4](04-climate-and-water.md), [5](05-the-living-land.md), [14](14-towns-and-land.md) |
| **What is built** | houses, works, halls and dams, and whatever is half risen: what it is made of and how worn it is. Five parts of the program hold this today, and that may stay | it wears and falls down | [8](08-building.md) |
| **Ways** | roads, railways, canals, pipes and wires whole, with their bridges and their wear, and what it takes to get from one place to another | ice, mud, crowding and wear | [8](08-building.md) |
| **People** | how many there are, their ages, kin, health and skill, and where they live | they are born, eat, learn, sicken and die | [9](09-people.md) |
| **Ownership** | every coin, load and piece of ground, and every promise: debt, share, job, lease, pension. And whose it is | what is due falls due, and goods are made into others, eaten and worn out | [11](11-money-and-banks.md) |
| **The market** | where a market is held, which land and people belong to it, who offers and who asks there today, and what was paid before | they meet, and a price comes about | [10](10-work-and-prices.md), [14](14-towns-and-land.md) |
| **Knowledge** | what is known where, how old it is there, and who hears whom | news travels and is forgotten | [13](13-ideas.md), [22](22-who-hears-whom.md) |
| **Law** | which answer is in force to each question of law: what is allowed, owed and taxed, and in which towns somebody upholds it | nothing: it binds the others | [12](12-government.md) |

**What is meant, what is promised and what is had are three things.** Only what is had can be eaten, spent or lent.

## Those who decide

Families. Farmers. Owners of works. Merchants and carriers. Builders, and companies that lay ways. Landlords. Banks and attorneys. Councils and the government. Each is told by what it wants, what it can do, its temper and its memories ([23](23-how-people-judge.md)). Later a family with a name, and the player at its head.

One person can be several of them: a landlord founds a mill and lends to a neighbour. It is one purse, one temper and one memory.†

## The judgements

What does it cost, and what will it earn? What price do I reckon with? What will it fetch later? When do I take up something new? How much do I keep? How likely am I to lose this? What is a thing worth that nobody sells? How do I move my price? Who gains by a law? Perhaps how much to risk, and when to give up. The list is kept on [page 23](23-how-people-judge.md).

## Results: nobody builds these

Towns, as places that people talk about. How high prices, wages, rents and interest stand. Rich and poor. Trades, classes and fashions. The spirit of an age. Booms, crashes and famines. The rise and fall of a region.

Whoever writes a rule for one of these has missed its cause ([2](02-principles.md)). That a market is founded is somebody's doing: a hall is paid for, and dealers come. How large the town round it grows is not. Nobody decides for a town as such, only its landlords, its merchants and its council.

## Does it hold?

A story is followed through the list. Whatever turns up that has no line is missing.

| Story | Goes through |
|---|---|
| A loaf | the land, ways, market, ownership, people |
| A railway tunnel | planet, matter, what is built, ownership, market, ways |
| A bank fails | ownership, law, knowledge (who hears of it), what people judge a loss to be |
| An idea, from the first town to the last machine it replaces | ideas and their years, knowledge, matter, market, what is built |
| A hunger | the land, what people keep, market, people, knowledge (fear), people who move |
| A sickness | people, ways, knowledge (a cure) |
| A gold rush | planet, knowledge, people who move, what is built, ownership |
| A family that leaves the valley for a mill town | knowledge (who has heard of the wages there), ways, people, market |
| A law on schools | laws and their years, law, a council, what is built, people (skill) |

## Where later things go

Stella puts four of these near the end, for they are flavour and not what the economy stands on: "I see them as nice flavor that we might want to add for players to enjoy" (24 Dec). They are marked with a star.

| | |
|---|---|
| Fouled rivers and ground, more kinds of smoke * | the land. Clean water, drains and smoke over a town are there already and stay, for they decide how many die in towns |
| Theft and order * | law, and something that people do. A little of both is there already |
| War and conflict * | left out on purpose ([1](01-the-game.md)), until somebody knows how |
| Language and custom * | given, or carried by people. Who hears whom would go by it ([22](22-who-hears-whom.md)) |
| The family game | one more who decides |
| Politics with a seat | law, and a judgement: who gains by it |
| A second region with a sea between | a second world, and ways across the sea |
| Kinds of plants and animals that descend from one another | the land |
| Things that so small a region never brings about, such as airports | given, as a change that is named and can be switched off. The thought stands at the end of `TOY.md` |
| Other physics | matter |
| Insurance | one more kind of promise in ownership, and the judgement of a loss |

## Open

1. **Skill.** "It's the people that have skill, and that always just flows up into whatever the works employs, or then whatever people live in the town. That would be the general system for skill" (Stella, 24 Dec; Claude had come to the same). Against that stands the managing session: there are three facts, a *trade* that hands have learnt, the *practice* of a works that has run in, and the *know-how* of a town that can do a thing at all. Perhaps both are right:† three words, but they flow upwards. A new works begins with the trade of the hands it hires, and a town's know-how lives in its people and its works. Today a works begins with what its town can do, whoever it hires. It is not to be chased now. Its moment is when what a person carries gets one form ([23](23-how-people-judge.md)).
2. **New land without settlers.** Whether it fills by itself depends on how many children people have where good ground is free.
3. **The market and what a seller asks:** where exactly one ends and the other begins.
