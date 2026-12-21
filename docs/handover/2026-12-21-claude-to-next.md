# 21 December 2026: Claude to the next managing session

Written late on 21 December. That morning Stella stepped back and asked the manager to run the project for a stretch, with no waiting for her sign-off or her playtests. 0.9.0 was cut in the afternoon. In the evening she played it and came back with notes, which are in the [backlog](../BACKLOG.md) word for word. Her words are below.

## Now

**Main is 0.9.1-dev and its saves are layout 31.** 0.9.0 wrote layout 28, the wells 29, the turn 30, the sparse books 31. There is no reader for an older layout, so a save of 0.9.0 does not open on main.

Landed since 0.9.0:

- **Wells and oil.** Wells bored deeper as the years go, crude refined. What a region's ground can ever make is read with no history played.
- **The turn**, the market's rework ([supply.md](../designs/supply.md), piece 3). A made good costs what the last way needed costs, and the month is played once. Works are founded at the sizes history built them. No good has a price without a maker. A burner burns what its town can get.
- **With this page:** the books kept sparse, the new game's card saying how many of the 237 goods a region's ground can make, a round of mends to what the screens say, and the five named planets chosen again.

**Do not cut a version from main until the made goods' half of the market has landed.** The turn alone leaves two of the three planets read hungry from 1870 (below).

In flight, branch by branch. Each has a brief and a state page in the night folder (below).

| Branch | What | Where it stands |
|---|---|---|
| `supply-buyers` | What the land grows (grain, wool, fodder, flax, hemp, cotton) priced on the month's line, with no anchor rule; the buyers' half of a scarce good's price | A first head was due this night: three planets to 2050, tests, pages. The night's most important piece |
| `buyers-made-f`, `buyers-made-o` | The made goods' half, given to two builders at once (below) | Starts from `supply-buyers`' first head |
| `coal-dear` | Everything dug took 4 to 12 times the hands of its catalogue row. A square's deposit from the planet's own tonnage; a pit opens where the land's share repays the sinking; the land hires at the price less the merchants' spread | Steps 1 and 2 built. Step 3, each sector's share from its source, is a patch beside the design page |
| `hours` | A household chooses its hours ([hours.md](../designs/hours.md)), with a permanent-income rule | Built, not proved on the merged tree. Saves become layout 32 |
| `sulphur-pyrites` | Sulphur from roasting pyrite, acid bought through the markets, the steam wagon, a climate on rubber | Its pieces are true. On the turn oil and acid are made for a few decades and fade: not traced |
| `wants-sourced` | Household budgets from sources | Waits. On the turn it starves the default start from 1850 |
| `view-smooth` | The scenery's yearly build is one thread: 37 seconds of processor at 1950, 20 of them in one loop over every drawn road | The loop is being mended with nothing drawn changed |
| `clock-paced` | The clock rolls through a year's end at the last year's pace and does not stand ([wheel.md](../designs/wheel.md), piece V) | In flight |
| `january-step`, `january-step-f` | What steps the wage up every January (a trace, given to two investigators at once) | In flight |
| `month-threads-f`, `month-threads-o` | The month on many threads with no result moved (given to two builders at once) | In flight, from `year-threads`' proved first step |
| `rail-true` | A railway's promoters pay for what its course needs (tunnels, viaducts, earth); upkeep; a viaduct's price by its height; the least radius where two links meet | In flight, from Stella's playtest |
| `look-21dec` | Roads drawn by their traffic, fewer locks drawn, the frontier's squares | In flight, from Stella's playtest. The look is hers: pictures to her before it lands |
| `globe-ux` | The globe page shows the rivers' wear as it runs, the flat map while it is made, the chosen place while it loads; a design page on regions of any size | In flight, from Stella's playtest |
| `ready-planets` | Which planet a first game opens on | Planet 7's ground makes 145 of 237 goods, the poorest of those counted. Planet 4 is recommended. **The choice is Stella's, on pictures** |

## The famine, so that nobody traces it again

On the default planet people fall by half between 1950 and 2050, and since the turn two other planets stall from 1870. What is known, in the order it was found:

1. Carting paid in coin was the first cause and is cured.
2. The lorry never ran for want of oil; wells and refining are in.
3. A town held a good at many times what a merchant could land it for, because cargo is let in only by what was asked at the old price. The turn's ladder cures this for made goods.
4. A founder reads one town. Nobody builds to export from where a good is cheapest to make.
5. **Grain's price did not ration.** The old rule for the land's goods is a slow anchor with a markup on the stock's gap, and a farm's hands follow the expected price to the power 4.5. Together they make a two-year cycle of glut and dearth. Towns stood 15 to 25 times apart in the same month. People starved with money in their purses while the land went to pasture. `supply-buyers` takes the anchor away: nothing integrates.
6. **A made good's price where every way is full** has to be found where the buyers who read it take what there is. Without that, gas is quoted at the cost of a well that gives nothing, and households ask a hundred times what comes. The code is built on `supply-buyers` for the land's goods, and one line turns it on for made goods.
7. **Why the wage never buys more**, read on the turn: the hand sets the price of three fifths of made goods by value; a month's work at home is a pool apart from the wage and is priced at 2 to 7 times it; towns are not one market; plant is the neck and its price cannot say so. This is the paper's floor under the wage, and the game does not have it yet as one margin.
8. Everything dug takes far more hands than its catalogue row (`coal-dear`).

One reading is the manager's own and is not proved: the paper's ceiling on the wage, the rent embodied in what a wage buys, does not act on food in the game until item 5 is mended.

## Three tasks given to two models at once

Stella, on the evening of 21 December: "could you, when you have a really hard task, give it to both fable 5.2 and opus 5.6, send me both results plus your assessment of which is better. Do this only 3 times, and after that continue with opus 5.6 for everything except this managing session."

The three chosen by the manager: the January step (a diagnosis), the month on many threads (engineering), the made goods' half of the market (modelling, the hardest). Each pair has one brief and two worktrees, and neither builder reads the other's work. Both reports and the manager's assessment go to her. After the third, every builder is Opus 5.6.

## Next

- The order of landings: `supply-buyers`' first head, `coal-dear` steps 1 and 2, `hours`, `sulphur-pyrites`, then the view's pieces. `wants-sourced` only after the market's first head.
- [wheel.md](../designs/wheel.md) is a design from another session with Stella (branch `claude/admiring-thompson-s11fyd`, not on main): a finer clock, four ticks a month, on which every rule keeps its period and every actor gets its own date. The manager agrees with its central call and its order. Its pieces 0 and 1 wait for the market's first head. Its page on pops is work in progress: build nothing from it.
- How new towns are made, and prospecting, are Stella's to discuss in a session of her own.
- A version each week. The next one waits for the made goods' half.

## Stella's words, 21 December 2026

> The biggest challenge right now is stabilizing the market and making it good, and also making the game run smooth.

> does the game run well front to back? Starting to think about the game part of it, like the politics part, if you want to.

> core of what we're trying to do here is firstly a sandbox that can only be made with the help of the wage equation and the various other things we've looked at in all of the work. And then also a game that I think is fun down the line.

> just go through the game and take crap tons of pictures. [...] play through a different part, or like try some idea, or like mess with some of the settings and see what happens.

She also asked that after each compaction the manager reread her brief and step back before going on: start something, or stop something.

In the evening, after playing 0.9.0: "Adore the planet gen. It's better than anything I could imagine." And: "There's lots of things I haven't tried, so don't rush to chase all these points here, this is just from one small playtest I did."

## Doubts

- **One history proves nothing.** A coin in one purse parts two histories by 1900 by up to 3% in people ([twin.md](../designs/twin.md)). It takes about nine histories a side to see a tenth in the wage.
- **Builders measure against a main that moves under them.** Five branches change the month this night. Whoever lands second reads its rulers again on the merged tree, and a train's goldens are retaken there.
- The manager told Stella two things that proved too simple and corrected both: that grain's price "barely moves" (it cycles), and that long frames came from the memory allocator (they came from a busy machine; the real fault is the scenery's build).
- Oil and acid fade after a few decades on the turn. The manager's guess is the rule that a burner counts a fuel by what its town lately got: once deliveries dip, the fuel may be locked out. Not proved.
- A late year still costs 13 seconds of one processor. The bar is 6 by the clock.
- `carriage.hands` (0.0033) is picked by hand; the sourced figure is 0.00096 and is kept beside it.
- Laws by voice is a first cut. By the book is the default.
- A word the house keeps out of What's new stopped a whole run through the gate. The viewer's test `whats_new` holds the rules: run it before the gate.
- Many builders at once make the gate's tests take three times as long. Give the gate first call.
- A restart of the app stops every builder. Each keeps a state page; a message to a stopped builder brings it back from where it was.

## Only on this machine

Outside git, in `.claude/night/`: the manager's state page; every builder's brief and state page (`briefs/road/`); the expeditions' logs and the pictures; Stella's playtest notes with the manager's readings; a checker for What's new's rules; the script that plays a build with nobody at the window. The planets the gate keeps are in the repository's own `.git` folder. Builders' worktrees are under `.claude/worktrees/`, one a branch.
