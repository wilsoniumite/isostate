# The wheel: a week's tick, and a date of its own for every rule

**22 December 2026.** One piece is on main: the clock no longer stands still at a year's end. The step in the wage each January is traced: the woods grew a whole year's wood in one day, and the mend waits on a branch. The rest is not begun.

Written on 21 December 2026 by Claude, in a session with Stella away from the managing session. Nothing here is built. It holds her idea, what was measured for it on main (afb3888), and the order I would build it in. "The wheel" is my word for it, not hers.

Stella, 21 December 2026, of the year's end: "spreading it across the months would be really nice", so that "in general there's no big end of year computations". Of who acts first: "decision makers can act in some random order that might give them one-time advantages, but they're never guaranteed to be the first one to act next time." Later the same day: "I really would like weekly", and "standardize as much stuff as possible towards weekly", though "that doesn't mean that we have to compute the whole game every week": a thing may still be worked out once a month, "but then you spread them out over a week or even days." Spreading, she said, would "perhaps give kind of a front-running advantage", and though "it's an estimation trick, it actually might help a lot". My reading of that: whoever acts later in a round sees what the earlier ones did.

**After the turn** (fce0873, the evening of 21 December; this block and piece 2 were written then). What is measured below is main before the turn, at afb3888. The turn changes three things here.

- **The month is no longer cleared town by town.** A made good's line is found once a month for every town together, cheapest way first, and the goods are found in one order, from what households buy back to the raw (`line::sweep`). So what this page says of towns being nearly apart within a month holds for the wage, the households' choice and the land's goods, and no longer for made goods. Piece 2 is written again below.
- **The turn met "who goes first" itself.** Handing the hours at home out as the sweep went was tried and taken out: "the hours going to the goods found first", and ten to twelve hungry months a year (`sweep.rs`, at `BASIS`). One price that cuts every good alike took its place. That is this page's "no queue", found by the builder the hard way.
- **The reviews have run together further.** On the turn's game, by `examples/review_months.rs`: 34% of works are reviewed in their town's own month in 1751, 83% in 1775, 95% in 1800, 94% in 1850 and 98% in 1900 (14,653 of 14,992), with 98% of the plant. Each works in its own month has become each town in its own month.

**The same rulers on the turn's game** (planet 7, half settled, 1750 to 2050, one history, the same machine; `examples/january_step.rs`):

| years | a year | its twelve months | the year's end | December's call over an ordinary month's | the wage's step into January | into March to December |
|---|---|---|---|---|---|---|
| 1751-99 | 1.2 s | 0.70 | 0.49 (41%) | 10 | 2.9% | 0.9% |
| 1800-49 | 2.9 s | 1.91 | 1.00 (34%) | 7 | 13.4% | 1.3% |
| 1850-99 | 4.5 s | 3.37 | 1.14 (25%) | 5 | 21.7% | 1.7% |
| 1900-49 | 7.9 s | 6.50 | 1.39 (18%) | 3.5 | 16.8% | 1.5% |
| 1950-99 | 10.0 s | 8.41 | 1.62 (16%) | 3.3 | 15.2% | 1.3% |
| 2000-50 | 9.6 s | 7.96 | 1.61 (17%) | 3.4 | 16.7% | 1.4% |

- **The year's end** costs a little more than before the turn and is a smaller share after 1900, because the months have grown. Late, the month's line is 1.9 s a year and review and entry 1.75 s. The slowest year is 11.8 s and the slowest year's end, after 1750's, 2.1 s.
- **The wage's step into January is three times what it was.** Over the game the mean wage rises in 284 of 300 Januaries, by 14.4% on the mean, and January holds 77% of all its movement from month to month, where it held 40%. Then it falls in every other month: from 1850 to 1899 the wage stands 14% over its year's mean in January and 8% under it in December. The real wage does the same (17.4% into January against 1.6%), and the price level falls in three Januaries of four.
- **The first suspect is the land.** This is a reading of the series and no trace. The land's share of the hands at work rises in January and falls in every other month, and the works' does the opposite. From 1850 to 1899 the land holds 55.4% of the hands in December and 57.9% in January, the works 19.4% and 17.3%. Before the turn it was the same and smaller: 27.7% to 29.6%, and 21.9% to 20.9%. The land's part of each square is set once a year (`land::update_land_use`); the works hire, grow and are founded by the month. So one side of the pull for hands answers every month and the other once a year, and the wage carries the difference.
- The count of works steps hardly further into January than into another month (0.42% against 0.34%), as before.

## In short

- The year's end is a fifth to a quarter of a year's time, and a third before 1800. The twelve months are the rest.
- It is felt at Brisk and above. At Slow and Steady the clock asks for December early and never stands.
- The lump is not only time. The mean wage steps up in 88 Januaries of a hundred, by 6% on the mean, and February gives most of it back. On the turn's game it is 95 of a hundred and 14%, given back over the whole year. The count of works, which goes by month already, has no January step. What steps is, most likely, the land.
- Works are reviewed by month, but a new works takes its town's month. Within a town the reviews have run together again: 84% of works by 1850.
- The idea: every rule keeps its own period (a month for a town's market, a year for a review), and every actor gets its own date on a finer clock, four ticks a month and 48 a year. The same work, and no rule's number changes.
- Before the turn the market could not be dealt finer than a town, since one wage and one share cleared each town. Since the turn a made good is found for all towns at once, and what can be cut is the month's own order (piece 2). [pops.md](pops.md) is about slicing the wage.

## What was measured

Planet 7, half settled, 1750 to 2050, one history, on a cloud machine of four cores with the core's pool at three threads. Seconds are by the clock on that machine: read the shares. "How it was measured" is at the foot.

### Where a year goes

| years | a year | its twelve months | the year's end | December's call over an ordinary month's |
|---|---|---|---|---|
| 1751-99 | 1.2 s | 0.75 | 0.40 (35%) | 9 |
| 1800-49 | 2.7 s | 2.00 | 0.68 (25%) | 5 |
| 1850-99 | 4.5 s | 3.34 | 1.09 (24%) | 5 |
| 1900-49 | 4.7 s | 3.66 | 0.97 (21%) | 4 |
| 1950-99 | 5.9 s | 4.64 | 1.18 (20%) | 4 |
| 2000-50 | 6.8 s | 5.50 | 1.23 (18%) | 3.6 |

The slowest year's end was 1750's, 3.5 s, nearly all the first courses of the roads; after it none passed 1.7 s. Planet 7 is the mild one: speed.md has planets 1 and 2 at 2.4 to 2.6 s in their turnpike years.

### What the year's end holds

Seconds a year, by what reads it. A watcher is a step no rule reads, by the code's own comments or by who calls it.

| years | routes' rules | the land | people, towns, ideas | books the rules read | watchers: the roads' courses | watchers: the rest |
|---|---|---|---|---|---|---|
| 1850-99 | 0.43 | 0.17 | 0.06 | 0.05 | 0.20 | 0.19 |
| 1950-99 | 0.49 | 0.18 | 0.06 | 0.10 | 0.08 | 0.26 |
| 2000-50 | 0.54 | 0.18 | 0.06 | 0.13 | 0.04 | 0.29 |

- Routes' rules: the harbour trusts and the canals (0.16 s each, late), the paths from every town, the roads, the highways, the railways' promoters.
- The land: the bids, the mines, each good's delivered price on every square.
- Books the rules read: the accounts, the reckoning, tasks, owners, ages, the purse, who works.
- The rest of the watchers: traffic, the far cost, squares, gauges, pay, care, the observer, the chronicle, the record.

The watchers are 27 to 40% of the lump.

### The twelve months, late

Seconds a year, 2000 to 2050: review and entry by month 0.92 (entry 0.75); the works' coefficients 0.75; trade between towns 0.73; the asks 0.63; the money 0.53; the clearing 0.45; the make 0.39; the labour market 0.37; the bookkeeping 0.30; dividends 0.24; the land's hiring 0.05; what households want 0.02.

### Works by month, and the drift

A works is reviewed in its own month on its own twelve months of books, and a town founds new works in the town's month (`by_month.rs`). `by_month::founded` gives a new works the month it is founded in, which is its town's month of entry, and a sister takes her parent's.

| year | works reviewed in their town's own month | their share of the plant |
|---|---|---|
| 1751 | 19% | 10% |
| 1775 | 73% | 45% |
| 1800 | 83% | 69% |
| 1850 | 84% | 74% |

In 1850 the median town has 87% of its works in one month; town 0 has 588 of 632 in January. Over the region the months still differ little (the busiest holds 14% of the works, the quietest 5%). So the review is spread over the map and lumped in each town, and a town's orders for plant come in one month of the year.

### What the clock does with it

A model, not a window: the viewer's own rules (`clock::months_due`, `lead_years`, `frontier`, as the test `play` in `game.rs` has them) fed each measured year in turn, at 60 frames a second.

| speed | as now: the longest stand | the clock paced, the same work | the work spread evenly |
|---|---|---|---|
| Slow, Steady | 0.3 to 0.4 s, two or three times in a game | the same | none |
| Brisk | 1.9 s; a stand of about a second in two years of three | 0.6 s | 0.4 s |
| Fast, Fastest | 2.2 s at every turn | 0.7 s | 0.6 to 0.7 s |

"Paced" is the clock rolling through the year's months at the pace the last year took, so that it reaches December as the year's end is done. It changes nothing in the core. At Fast and Fastest a late month takes longer than the speed asks whatever is done, so the clock crawls either way; what changes is whether it crawls evenly.

If waits are seen at Slow or Steady, my guess is the builders sharing the machine: speed.md saw the clock at seven times the processor in the busiest hour. The view's own work at a turn (the year written into the run, the scenery) was not measured here.

### The January step

The series `wage` is the towns' wages weighted by their people, month by month (`observer::record_month`). Its step into January crosses the year's end; the other eleven do not.

| years | into January | into February | into March to December |
|---|---|---|---|
| 1750-99 | 2.5% | 3.6% | 1.0% |
| 1800-49 | 1.9% | 2.1% | 0.7% |
| 1850-99 | 6.1% | 3.1% | 1.0% |
| 1900-49 | 7.6% | 4.4% | 1.4% |
| 1950-99 | 8.2% | 4.1% | 2.3% |
| 2000-49 | 6.5% | 3.2% | 2.2% |

Each figure is the median size of the step, in logs.

- Over the whole game the wage rises in 88% of Januaries, by 6.0% on the mean. January's step and February's go against each other (their correlation is -0.79): what January adds, February mostly takes back.
- January holds 40% of all the wage's movement from month to month (the sum of its squared steps), and January and February together 61%. An even month holds 8%.
- The real wage does the same: 6.9% into January against 1.6% into another month. The price level falls in 77% of Januaries, by 1.5% on the mean.
- The count of works steps 0.08% into January and 0.08% into any other month. It is the one thing here that goes by month already.
- A town's people change once a year, so their series is a stair with every step in January.
- **It is not the weather.** The year's weather is drawn at the turn and half of it is seen at hiring ([harvest.md](../rules/harvest.md)), so some step is honest. With the weather off, to 1900: 2.5% into January against 0.9%, up in 67% of Januaries, and January holds 30% of the movement. With it on, the same years: 2.9% against 0.9%, 77% and 45%.

What steps it was not traced on this game (the block at the head has a first suspect, the land). That January everything changes at once is known: the people and who works, the land's units (made anew each year), the market areas, the works' productivity, the machines found.

## The idea

Two things can be meant by weekly, and they cost very differently.

1. **A finer clock to hang things on.** Every rule keeps its period and gets a date on it. The month's market is still found once a month, a part of it at each tick. A works is still reviewed once a year, in that works' week of the 48. The work of a year is the same and no rate is re-tuned.
2. **The market itself stepped weekly.** Four times the part that is four fifths of a late year, and every monthly rate (how far a price answers its stock, pace's share, a works' move toward its hands) turned into a weekly one and its behaviour read again.

Stella's is the first. I would leave the second until a named thing is shown to need it.

**What allowed it, before the turn.** These four are of the month as it was at afb3888, kept for what they measured. Since the turn the first two no longer hold for made goods (the block at the head), and the packing of towns into weeks serves only what is still by town.

- Within a month the towns are nearly apart. What households want, the wage and the clearing are by town; the coefficients, the asks and the make are by works. speed.md lists the sections one by one for the threads, and the same list serves here.
- Only trade crosses between towns, and a town already trades on another's posted price, which may be old (`market_news`, `quote`). A town whose week comes third reads its neighbour's price of the first week through the same door.
- What is region-wide in a month is small: the new money, the common fund's dividend by head, the treasury, the money's check, the books' month and the observer's series. Each needs a home: paid town by town in the town's week, or a quarter at each tick.
- Towns pack into four weeks. By works, the fullest week is within 4% of an even one from 1800 on (11% over in 1751, with eight towns). Into thirty days they do not: the fullest day is 2.8 times an even one in 1800, 1.9 in 1850 and 1.2 in 1900.

**What it should give.** A late year is eleven calls of 0.46 s and one of 1.7 s. Dealt out it is 48 of about 0.14 s. With the yearly rules on their own dates I expect the January step to go, since the works show none; that is an expectation, not a measure. Whether towns clearing in turn steadies trade between them is not measured either. It is the case for it: today every merchant ships on the same month-old prices at once, and two rules hold the herd back (`trade_cap`'s one share at the sender, `agents::accept_imports`' one share at the buyer).

## Who goes first

- **The market has no queue.** A short good is shared at one share among all who asked, imports into a town are cut by one share, and so are migrants. One share is what a random order gives on the mean, without its noise. Nobody gets a better price by coming first, and nothing there wants a shuffle.
- **Review and entry go best first**: the best earners for the town's room, the best returns for the town's pool. That is an order with a cause.
- **The calendar is the arbitrary part.** A town's month is its place times seven modulo twelve, for ever, and town 0 is always January. Today it gives nothing, since towns share nothing in entry but the works' table. It will once founders read other towns (supply.md, piece 4): the ideas, the roads, the land and the people all change on 31 December, and the January towns would always see the news first.
- **Two cures, and I would use both.** With the yearly rules on their own dates there is no 31 December to be first after. And dates dealt from a shuffled deck: each round every actor draws once, keyed by the game's seed, the round and the actor as `rng::idea_stream` is keyed, so no stream is spent and the game is the same on any machine and any number of threads. Being first five rounds running then takes luck of one in the fourth power of the actors.
- **Neighbours keep their order.** With fixed weeks town A is always a week ahead of town B. Dealing the weeks again leaves one town an interval of odd length, which needs a market that can take a length of time. I would start with fixed weeks and watch for a town that gains by its place.

## What it will not do

- **The cycles of several years.** When the review went by month the December spike in orders went, and bricks' swing fell a tenth and timber's not at all ([pace.md](../rules/pace.md), "With each works in its own month"). Those swings come from waits longer than a year.
- **The late famine**, which is a founder who reads one town (the handover of 21 December).
- **A rule that is yearly on purpose** stays yearly. [hours.md](hours.md) sets hours once a year so that the supply of hands does not answer the month's own wage and cross demand twice. Such a rule keeps its year and gets a date: each group decides on a year of books, on a day of its own.

## Pieces

**V. The clock paced** (the viewer only). Roll the months at the pace the last year took where the speed asked cannot be kept. Done when: at Fast, a year whose end is like the last one's shows no stand over half a second.

**0. The tick, with nothing moved.** Four ticks a month. Everything monthly runs on the month's fourth, everything yearly on the year's 48th, and the viewer asks for ticks. Done when: every golden is unmoved.

**1. The yearly rules on the wheel**, the surest first. Each moves every history, so each goes through the gate and is read with the twin ([twin.md](twin.md)).

1. A works' review on a date of its own, keyed by the works, no longer its town's. Rulers: the share of a town's plant reviewed in its fullest month (74% in 1850 today), and bricks' and timber's swings.
2. A trace of what steps the wage in January, beginning at the land (the block at the head). No rule changes.
3. People by the month: births, deaths and moving a twelfth at a time, on the month's own wage. Then `arrivals_max` is tried without, since a cap is what holds moving today ([who-moves.md](who-moves.md)).
4. The watchers out of the turn: the courses, the squares, the traffic and the rest worked a part at each tick. No rule reads them, so the game is the same and only the day a picture is ready moves.
5. The rules left, each on its actor's date: each harbour trust, each promoter, each town's paths, a twelfth of the goods' delivered prices, each town's land.

Done when: the year's end holds the books' close, the record's snapshot and the chronicle and nothing else; December's call is within a tenth of any other month's; and the wage steps no further into January than into another month, the weather apart.

**2. The month in four parts, in its own order** (written again after the turn; before it this piece was "a town's month in its own week"). The month is now played once, in the order things happen: costs are reckoned as it opens, the households choose once, each good is found once, a month at home's price moves once (`line::sweep`). Nothing found in a month changes a cost in that month. So the month can be stopped and gone on with: a part at each tick, the same sums in the same order. I expect the same game to the bit; that is a reading of `sweep.rs` and no trial. It asks nothing of the rules, only that the month can keep its place between ticks. A town clearing in a week of its own is no longer the piece: a made good's ways are shared out over all the towns at once, and a way must not be counted twice.

**3. Only then:** what should have a week as its period.

## What it touches

- **The market's rework** (landed as the turn; its piece 4 is next): piece 2 above is a cut of its month. Founding across the ladders, in piece 4, is where the order of towns first matters, so the shuffle belongs there.
- **Speed** ([speed.md](speed.md)): threads shorten a tick and the wheel evens the ticks. They do not compete. speed.md's cut by town was drawn for the month before the turn.
- **Pops** ([pops.md](pops.md)): many more deciders, each deciding on a date of its own. The town stays the market's smallest part.
- **The clock** (`clock.rs`): "The simulation has months and nothing shorter", and the clock never names a week or a day. The first stops being true at piece 0.
- **Saves:** each town's week and each works' date are kept; a new layout.
- **Orders:** an edit waits for 1 January today ([words.md](words.md)). With no lump at the turn that wait is a choice and no longer a need.

## Open, for Stella

- Whether weeks show on the clock or stay under it. A week here is a quarter of a month, 48 to the year, since 52 do not fit twelve months.

## Doubts

- One history of one planet, and one that goes hungry after 1950. The January step is a contrast inside it over 300 Januaries, so it stands; the weather's part is a contrast between two histories and is loose.
- The clock is a model. Nobody watched a window.
- The seconds are another machine's.
- Works are not the whole of a town's cost in a month (the land's units count too), so the packing is a first reading.
- What steps the wage in January is not traced. The series point at the land, set once a year while the works move by the month. If it is one fault in one rule, mending it is worth more than this page's first piece.

## How it was measured

Two examples, on the branch this page came from, written to be landed with the first piece that uses them:

- `examples/january_step.rs` plays a history a month at a time, times each month and the year's end, writes the monthly series, and prints the January ruler; `--calm` turns the weather off.
- `examples/review_months.rs` counts each town's works by the month they are reviewed in.

The tables of time are the means of each row's years. The packing puts the towns, heaviest first, each into the lightest slot so far.
