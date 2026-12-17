# Works: shops are counted, works are named, steps share a roof

Written on 17 December 2026 from Stella's idea of that day and the stock-take beside it. Nothing here is built. It replaces "Capital as a market, built of plants" (step 5 of the old order).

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

## What ought to come out

Rulers for reading a run. None is a target, and no number is to be moved to reach one.

- Where the market is thin, works do everything themselves. Where it is thick, they split up and specialise (George Stigler, 1951). New England's first cotton mills spun and wove under one roof while Lancashire's spinners and weavers were separate firms.
- Ore is broken and dressed at the pit.
- Iron moves from the woods to the coal as furnaces need less ore and charcoal for a ton. After the converter, furnace, converter and rolling mill stand together, because the metal stays hot. Electric furnaces fed on scrap stand alone again.
- Coke ovens and gasworks throw their tar away until somebody finds a use for it.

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
| W4 | **Savings and interest.** Households and owners save for a reason; one rate clears what is saved against what is borrowed; merchants and works borrow within a limit. | The 12%, the tripling, the fixed shares invested and the year's room are deleted; no purse goes below nothing |
| W5 | **One roof.** Several steps on a site, the yard before the market, heat kept. | A works with three steps balances its books and is cheaper than three works by exactly what it saves |
| W6 | **Make or buy.** The yearly sum, founding with a chain, adding and closing steps. | The four rulers above are read on eight planets and written down, whatever they say |
| W7 | **Several goods from one run, and tips.** `joint.enabled` is built and tried; its rules come on here if Honest goods has not turned them on before. | A coke oven's tar goes from tip to market when its use is found |
| W8 | **The site drawn from its steps,** and the works' card as a small flow. | A picture of one works with five steps that Stella likes |

W1 comes first. W2 gives the speed that bigger regions wait for, so it comes next. W8 can be built beside W2 to W4, on made-up lists of steps. W3 to W6 are one line of work for one builder after another.

## What else it touches

- **Honest goods** ([goods.md](goods.md)) supplies the steps. A good that cannot leave the yard has no market, so the count of goods follows from matter.
- **Incomes from work and property** needs to know who owns a works. Until that piece, owners are the households and landlords of its town, as now.
- **The goods screen** shows what is made and used inside a works apart from what is sold, with the same bar hatched.
- **Saves** must keep the steps of every works. Build W1 after saves keep the world, or change both together.
