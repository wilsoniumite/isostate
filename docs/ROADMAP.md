# The road to 1.0

Written on 17 December 2026, with Stella's yes the same day. It is an order, with no dates. The small pieces are in [BACKLOG.md](BACKLOG.md).

## What the game is

One question: **why is that there?** Five things go in: the ground, what can be made of it, what people want, what they know, and what is already built. Prices carry the news between them, and everything on the map comes out.

The test for any rule: it is one of those five, or it follows from them. If it is neither, it goes. Stella's words for it, on 17 December: "how true to reality are they? Are they respecting truth in systems, or are they like putting arbitrary caps or arbitrary numbers, or are they like hard-coded?" [RULES.md](RULES.md) gives every rule its mark. On 17 December it lists 86: 13 true, 41 half and 32 made up. About 375 numbers are picked by hand, and in 13 places a year of the calendar decides what happens. Those counts should fall with every piece below.

## Now: the core systems (0.11)

Set by Stella on 22 December 2026: "0.11, I want all of these core systems finished. And then before we even do 0.11, I want to do a big review of all those core systems and decide if we really have them all in. And that's going to have to be a dialogue with me". That review comes when all of them are in the code, and none of them waits for it. The rest of this page waits for them, unless one of them needs a piece of it. Meanwhile a piece is judged by its design and not by its figures: [START.md](START.md), the first rule.

| | System | In the game today | Missing | Pages |
|---|---|---|---|---|
| 1 | **One bill for everything built.** A house, a works, a bridge, a viaduct, a cutting, a canal, a road, a railway and its trains each cost what matter says they are made of, at the town's prices, by the cheapest way it knows | Matter holds recipes for nearly all of them (`isostate-matter`, `templates.rs` and `carriage.rs`). The game uses matter for its 237 goods, and for the plant of 11 of 51 kinds of process. A home is two things at once: rooms that a town simply has, for a rent, and floor, walls and timber that each family buys by the month | Bridges, canals and railways take amounts picked by hand. Nobody pays for a worn road, or for a railway's tunnels and viaducts. No train is bought. Nobody pays to build a house, and the walls a family buys are left standing nowhere. A works with no whole bill is reckoned at a year of its running cost | [one-bill.md](designs/one-bill.md), [matter-plant-bills.md](designs/matter-plant-bills.md), [matter-card.md](designs/matter-card.md), [works.md](designs/works.md) (W3), [ways.md](designs/ways.md) |
| 2 | **Banks** | Loans inside one town, at no interest | A book for each town, loans against pledges, losses that land on somebody, savings that travel. The rate stays given at 10% | [rate.md](designs/rate.md), "The bank" |
| 3 | **People in groups** | Ages, births, schooling. Two groups, workers and owners, fixed in the code, and one wage a town | Groups as a list with a purse each, a wage for each kind of work, a count of who is learning what | [pops.md](designs/pops.md) |
| 4 | **Government** | The book of laws, who pays and who gets, relief, a rate on rent | Laws that come by cause and not by the calendar, a state that builds and borrows, laws on work and land | [politics.md](designs/politics.md) |
| 5 | **The rest of matter** | Ores from the crust, crops from the climate, ideas | Several goods from one run. What machines are used for, services, offices, brewing and care, which are still written by hand | [goods.md](designs/goods.md), [core-interfaces.md](designs/core-interfaces.md) |
| 6 | **A market that can say "short"** (Claude's addition to her list) | A made good and a crop cost what the last way needed costs | A good nobody can make enough of looks cheap, a works that cannot run counts as supply, and coal, ores, timber, stone, clay and fish keep an older rule. One design, chosen by reading | [market.md](designs/market.md), [supply.md](designs/supply.md) |

Each of them reaches to 2050 from the start, by best effort: the goods, machines and ways of 1900 to 2050 are part of it and not a later piece.

**The thread through all six is the cost recursion.** A thing costs what its inputs cost, all the way down. Cheaper diggers make earthworks cheaper, those make a railway's cutting cheaper, and the railway brings cheaper coal to the steel that diggers are made of. Stella: "I want all of those chains because that is a core part of the cost recursion in the paper that this whole game is about."

**Order.** The bill comes first: "until that's in, there's almost no point actually running the game even" (Stella). Banks, people and government can be designed beside it. After each system lands the whole is looked at again and cut.

**How much to put in.** What seems from history to have mattered: "this seems like it was relevant. And the thing is, if it turns out to not be relevant, we can cut it later" (Stella).

## 1. One game

So that everything after it is built once.

- [x] **The 300-goods game is the main line.** 0.6.0 is the record of the old one.
- [x] **The clear-out, the short gate, the short docs.**
- [x] **Saves that keep the world** · [design](designs/saves.md)
- [x] **One window** · [design](designs/front-door.md), piece 1

## 2. Before the big play

Four lines of work that can go side by side. Within a line, in this order. Since 22 December 2026 they wait for the core systems above.

**Window** · [design](designs/screens.md)
- [x] The layout: rail and panel on the left, time and layers on the right, the tray gone
- [ ] The kit and the goods screen
- [x] The map as layers · [design](designs/map-views.md)
- [ ] The People screen (when incomes are real)

**World** · [goods](designs/goods.md), [regions](designs/regions.md), [the opening](designs/opening.md)
- [x] Honest goods: one command, real names, what is false refused
- [x] Ores from the planet, and every ore dug from its deposit
- [x] Crops from the climate, and fish (20 December 2026; what a square gives, and to whom, waits on the land's season: [goods.md](designs/goods.md), "Crops")
- [ ] Who knows how: one number for all ideas (built on its branch; waits for one budget: [goods.md](designs/goods.md), "Who knows how, parked")
- [ ] The opening: a trial with nine times the people, which can be played now; then 1750 peopled as the land feeds, half of the land settled and half new, on towns by cause and the reckoning's resting state ([opening](designs/opening.md))
- [x] A region twice the area, begun half settled and half new (20 December 2026, on Stella's word ahead of towns by cause; the year at that size is 2.3 s at the median and 5.0 s at the slowest with three histories at once, the slowest the roads' courses: BACKLOG)
- [ ] Towns by cause

**Economy** · [what is given](designs/given.md), [supply](designs/supply.md), [works](designs/works.md), [incomes](designs/incomes.md), [hours](designs/hours.md), [the reckoning](designs/reckoning.md), [prices that ration](designs/market.md)

Ordered again on 19 December 2026, around given.md and supply.md. Stella, that day, of the two pages: "I think you'd be right. Go ahead and send them." One builder at a time on this line.
- [x] No price without a maker; nobody pays with money they lack
- [x] W1 and W2: works hold steps, shops are counted
- [x] One budget: purses by group, one rule for every need (incomes 1 and 2); a town's market cleared with the households' choice in one round
- [x] The reckoning watches: what every good costs to make in every town, in hours, ground, waiting and carriage (built 18 December 2026: the goods screen's Cost, the map's Cost to make and Price over cost, the gauges read it)
- [ ] The rate is given: 10% a year, in goods, a setting ([given.md](designs/given.md)). In the code with the turn
- [ ] Supply watches: every way of getting a good, cheapest first; each plan at the price it leaves; what must be made where (supply 1)
- [ ] Made at home: a hand's way for every good hands can make (supply 2; matter's, beside supply 1)
- [ ] The turn: the price is the cost of the last way needed. The old price rule, its ceiling, its brake, the year's room and the plans' price go in the same commit (supply 3)
- [ ] What the ground gives: the harvest at harvest, kept and sent. Prices that ration and the crops come back on it (supply 4; [market.md](designs/market.md))
- [ ] Hours chosen (hours, 1 and 2): the first thing let out again
- [ ] W3: plant at its real size (part of the first core system, above)
- [ ] The resting state (the reckoning, 3); the yearly table and the People screen (incomes 3)
- [ ] Work for oneself: free land and the house (hours, 3 to 5)
- [ ] W5 and W6: several steps under one roof, make or buy, as ways on the line

**Front door** · [design](designs/front-door.md)
- [x] The plates move while the planet is made (Lexi's round 171, 20 December 2026)
- [ ] The planet page, the flat map, planets with names

### The big play

Stella plays for some hours and writes down everything. It is ready when you can start on a planet you named, follow any good from the ground to the table, close the game and come back to it, and nothing on the screen is made up.

## 3. From the big play to 1.0

- [ ] What the big play taught
- [ ] **What if:** after an edit both histories go on, as two lines on every graph
- [ ] The slice: the ground cut away through the middle of the view ([design](designs/screens.md), 4), open pits and deep mines, and finding what is hidden ([design](designs/prospecting.md))
- [ ] W7 and W8: waste, tips, and a works' site drawn from its steps
- [ ] No dates left in the rules
- [ ] Water: irrigation, reservoirs, dams
- [ ] The look of the later centuries: canals you can see, highways, big yards, works gone cold
- [ ] The words: one pass over everything the game says. Stella: "to make sure that things actually sound good to read"
- [ ] Release: sound, settings and keys, credits and licences, Mac and Linux tried at a real desk

## After 1.0

Living things and their genealogy, the family game, the player's seat in politics ([design](designs/politics.md), piece 8; the government itself is a core system, above), trade with other regions, years past 2050, other worlds on the menu, translations.

A rate that is found, saving with a reason, what ground is worth and what a shilling is worth ([rate.md](designs/rate.md)). Until then the rate is given ([given.md](designs/given.md)). The bank is a core system, above.

**Last of all, Edit physics:** starting from what people need, on the same web of goods the goods screen uses. Stella, 22 December 2026: "that's actually something I really want last on the backlog. There's so many other things that need to come first."

## Not on the road, on purpose

- New designs for the shape of the land. Five were tried. The present one stays.
- History's figures as something a change must pass. They are printed beside a run, to read.
- An artificial limit on learning. If learning runs away, a cause is missing.
- A tutorial. Scripting. Anything made by a model while you play.
