# The case against the new architecture

For Stella. My task was to argue against the new design as hard as I honestly can. I ran neither program. The old figures were measured, the new ones are read from the code, and sums marked *mine* are by hand.

**My verdict:** I would not go back. But one large bet and one large number look wrong to me as they stand, and both should be looked at before more content goes in.

## 1. The bet: free prices, on yesterday's news

In the new game a price may leap in a week, and everybody decides by last night's board. On 18 December the old project tried something close to that, in six rounds. On its test bench the rule passed. In the game the region died: about **6,000 people in 1800, where the usual game kept 229,000**. Everything else still chose at last month's prices, and the old slow price had hidden that (old folder, `docs/designs/market.md`).

The new draft has answers the old trial lacked. Households bring a list ("so much at this price, less at that one"), markets meet weekly, and people mix last week's price with older ones. Works are weaker:

- **A cliff in what they bid.** For what it needs now a works offers its whole gain, and for the rest 5% over the usual price, with nothing between. So a good that is slightly short leaps to all that the buyer can bear. The market's own file warns of such cliffs and has a tool against them, which works do not use ([works/sums](../../crates/works/src/sums.rs), `list`).
- **All or nothing.** Between 8% under and 8% over its costs, a works goes within weeks from standing still to full work.

*What I would do.* Give works the market's own list, and share their gain among all they buy. Then, as soon as the program runs, **let it live a hundred years with no picture and look at it once, before speed and before content.** No test, no tuning. I would change your order here because I think it more likely than not that this run goes badly, and a dead region is easier to understand with little in it.

## 2. The number: far too many small markets

| | Old game | New draft |
|---|---|---|
| Market towns at the start | 9 (1760) | about 110 in the settled half (*mine*) |
| People to each | 111,000 | about 8,000 |
| Late in a game | 31 to 74 | 400 planned |

Each small town holds its own market for some 330 goods and 28 trades. By the draft's own sizes it has 25 works and 75 groups of people. Most goods will have one maker there or none. A price is then one person's guess: in a village with three buyers, says the market's own file, "the cliff is real, and stays".

- **It costs the most time.** Markets, costs and routes all grow with the number of towns.
- **It blinds founders.** Whoever plans a works counts buyers in his own town and the ten nearest: some 90,000 people, fewer than the old founder saw in his single town. In 1950 it would be 150,000, who use perhaps 50,000 tonnes of steel a year (*mine*, from memory of Britain). The smallest oxygen steelworks in the facts makes 100,000. So the "couple big steel mills" you described on 6 December would hardly be founded.

"Several hundred towns" carries a † in the design, so it was Claude's idea and not yours. Page 14 also lets people go to larger towns for what they buy once a year. That was not built: everybody buys in their own town.

*What I would do.* Begin with fewer, larger market areas. One guess decides it, the hands it takes to keep a market: 100 in place of 24 gives about 45 in the settled half (*mine*). Let founders look as far as the road still pays. Build the second half of page 14 later.

## 3. One question, six answers

Page 21 says that what an hour of work costs is worked out in one place, because the old game did such things in a dozen. The draft does it in six. What does a mason cost in a town that never hired one?

| Who asks | The answer |
|---|---|
| `works`, `trade` | a labourer's pay |
| `state` | a labourer's pay, and something for each year of learning |
| `building` | the mean of all towns |
| `fields` | what the nearest town pays |
| `cost` | what somebody would ask who had to learn it first |

In towns this small that will be the usual case. The parts also have 28 agreements on paper ([TREATIES](../../TREATIES.md)). When I read, at least four were not kept (3, 4, 5 and 20). Mending goes on, but **nothing in the program notices** such a thing.

*What I would do.* One shared sum for a wage, an expected price and paying owners. And let the compiler, which turns the code into a program, refuse any part that does not say what it does with each message, even if that is "nothing".

## 4. Speed gets harder with every week of building

The speed page expects 15 to 45 seconds for a late year. I checked two of its main reasons, and they hold. Outside the markets, one hand writes every payment and every deed. And no row ever leaves the lists of people, works and purses. Both touch every part, so mend them before content.

Speed also decides the tuning. Of **975 declared numbers, 11 are marked as read** in a source. The old game found that it takes nine histories on each side to see a tenth in the wage. Eighteen histories, one after another, take 22 to 67 hours at that pace, and 4.5 hours at three seconds a year. So a sourced number lifted now saves days later.

## 5. The look you love is not in it yet

Houses stand about six times smaller against the land than before (2.5 times life, where the old code draws nearly 15), as bare blocks in 50 plain colours. Nobody has seen the new drawing on any computer, and it has to work on Windows, Mac and Linux without an engine's help.

*What I would do.* Bring the old houses over right after the first run. You steer by looking, and nobody can judge a town of blocks. Open the first picture on all three systems in the same week.

## Where the new one is simply right

- No purse goes below nothing, and no month is heavier than another.
- News climbs a chain of makers by the week. In the old game each step took a month.
- A railway's line is found from end to end, and the visible grid is gone.
- The market is one small file that can be replaced alone. If I am right about the first point, that will save it.

## Where I would correct the other pages

- *Founders who read many towns* count as solved there. With towns this small they are not.
- *A shelf's dearer ask "comes on top" of a scarce price.* The higher of the two counts, not their sum.
- *Well-off people would stop working all at once.* Only free hours are held back. A job is never weighed against rest, and the works renews it. So the fault is the opposite: until they are old, they cannot choose to work less.
