# 21 December 2026: Claude to the next managing session

Written as 0.9.0 was cut. That morning Stella stepped back and asked the manager to run the project for a stretch, with no waiting for her sign-off or her playtests. Her words are below.

## Now

**0.9.0** holds the day's landings: the old country as full as England by default, carting paid in hands, the Laws tab with a tax on rent, relief, and laws that come by voice (a first cut), the wage card, the Chronicle page, Take back's question, saves by the clock, the far view and the cut, the metals' other ores. What's new says what is wrong with it: **the default game goes hungry after 1950**, and it takes 5 to 10 GB of memory.

In flight, branch by branch. Each has a brief, and most a state page, in the night folder (below).

| Branch | What | Its next step |
|---|---|---|
| `supply-turn` | The market's rework, [supply.md](../designs/supply.md) piece 3: main merged in, works at their least sizes, the rulers retaken on planets 7, 1 and 8 | Land it. Then piece 4, below |
| `survey-deep` | Wells bored deeper as the years go, crude refined, lamp oil as oil's first buyer | Lands first in the mended version. Then sulphur and acid from roasting sulphide ores |
| `freight-land` | The lorry's chain traced to the ground | The steam wagon as a second way of road carriage; a climate on the rubber plantation; rubber from alcohol and from coal |
| `hours` | [hours.md](../designs/hours.md), pieces 1 and 2: a household chooses its hours | The bench's curves go to the manager before anything enters the game |
| `books-sparse` | The books kept sparse, a new layout of the save, the run laid out as it is played | |
| `never-made` | A table, by good, of what the default game never makes and why | Its roots go to the turn and the backlog |
| `town-lump` | A town of 123,000 two years after its founding: a count, or a rule? | An investigation: no rule changes |
| `least-sizes`, `least-sizes-2` | Works founded at their sourced least sizes | The turn takes the first; the second does not land as it is |

## The late famine, so that nobody traces it a fifth time

On the default planet people fall by two thirds between 1950 and 2050. Four builders followed it in one day, and each found the next link:

1. Carting in coin was the first cause and is cured (carting takes hands at the town's wage). Planets 1, 3 and 8 hold their people now. Planet 7 does not.
2. The lorry is found in 1901 and never runs. Its fuel, `oil`, had one way, from coal. No well's crude became oil (`survey-deep` mends this).
3. With oil made, most towns hold it at forty times what a merchant could land it for: `agents::accept_imports` lets in only what was asked at the old price, so cargo never undersells a town's quote.
4. With oil forced cheap, carting wants lorries and none is made. Planet 7 has no native sulphur and no gas, so nothing vulcanises rubber. Some 75 rubber works and 85 lorry works are founded there all the same, and make nothing.
5. On the turn the month's ladder cures 3 for made goods. Its builder then found the deeper fault: **a founder reads one town.** Nobody builds to export from where a good is cheapest to make, so every town has its own small works of every trade.

So piece 4 of the market's rework is, in this order: founding across the ladders (a plan's load is one more step on every ladder it can reach, at its landed cost, and an input no ladder can supply is a plan with no return); the land's goods on the ladder; a shelf in another town. It is Thünen's own question, and the map's "Who makes it" discs are its ruler.

## Next

- After piece 4: the month on several threads ([speed.md](../designs/speed.md) has the design; the month is three fifths of a late year and runs on one core).
- Hours chosen is the paper's floor under the wage and the game has none: read in the code on this day, a wage is wherever the hands wanted meet a fixed count. Until it lands no law moves a wage or an hour. [politics.md](../designs/politics.md)'s pieces 6 and 7 wait on it: by voice, every vote wider than the owners' takes the rent dividend to All in twelve years and stops.
- A version each week. The mended one (0.9.1) should carry oil, the steam wagon and whatever of the turn has landed.
- Where I differ from the road: I would put founding across the ladders before any further work on single goods or on the look. It decides how many works there are, and so the speed, the sizes and what every ruler reads.

## Stella's words, 21 December 2026

> The biggest challenge right now is stabilizing the market and making it good, and also making the game run smooth.

> does the game run well front to back? Starting to think about the game part of it, like the politics part, if you want to.

> core of what we're trying to do here is firstly a sandbox that can only be made with the help of the wage equation and the various other things we've looked at in all of the work. And then also a game that I think is fun down the line.

> just go through the game and take crap tons of pictures. [...] play through a different part, or like try some idea, or like mess with some of the settings and see what happens.

She also asked that after each compaction the manager reread her brief and step back before going on: start something, or stop something. That habit found most of what is above.

## Doubts

- **One history proves nothing, and now there is a number for it.** A coin in one purse parts two histories by 1900 by up to 3% in people and from 15% under to 9% over in the wage ([twin.md](../designs/twin.md)). It takes about nine histories a side to see a tenth in the wage. Much of what was "measured" before this day was inside that band.
- `carriage.hands` (0.0033) is picked by hand; the sourced figure is 0.00096 and is kept beside it.
- The year a town is founded moves a whole history, and a new town's people arrive at once.
- Memory: 5 GB at the first frame, laid out by the region and the years, not by the people.
- Laws by voice is a first cut. By the book is the default.
- A word the house keeps out of What's new stopped a whole run through the gate. The viewer's test `whats_new` holds the rules: run it before the gate.
- Six or more builders at the gate's priority make its tests take three times as long. Give the gate first call.

## Only on this machine

Outside git, in `.claude/night/`: the manager's state page; every builder's brief and state page (`briefs/road/`); the expeditions' logs and the pictures; a checker for What's new's rules; the script that plays a build with nobody at the window. The planets the gate keeps are in the repository's own `.git` folder. Builders' worktrees are under `.claude/worktrees/`, one a branch.
