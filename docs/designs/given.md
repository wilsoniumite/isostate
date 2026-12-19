# What is given, and what comes out

Written on 19 December 2026 by Claude, after Stella asked that day for a zoom-out of the whole project. Its other page is [supply.md](supply.md). She said of both: "I think you'd be right. Go ahead and send them." Nothing here is built.

## Why

Stella, 19 December 2026:

> "I want to question whether or not we keep trying the same ideas or going in circles a bit, or if we need some kind of more fundamental abstraction or something else."

What Claude found that day, read from the pages, the devlog and the builders' reports:

- **The window, the map and the world land. The price and the plans mostly do not.** Since 17 December, five pieces that would replace a made-up rule of the economy with a true one were built and failed in the game: prices that ration, crops by climate, more rounds of clearing, the rate (R1), and plans that read the reckoned price ([market.md](market.md), [reckoning.md](reckoning.md), DEVLOG.md of 18 and 19 December). A sixth landed late on 19 December: plans on the price's path. To 1900 it plays better than main in people, the real wage, hunger and rail, and a works' growth reckons 8% to 18% a year. A new works still reckons 190% to 450%, and the settled starts hold 0.60 to 0.86 of main's people in 2050.
- **Their waits make a ring.** The rate waits on plans that say what a loan is worth (BACKLOG.md, the rate's row). Plans wanted the year's room gone ([reckoning.md](reckoning.md), "What must go first"); it went and came back the same day, to stay until W3 (DEVLOG.md, "The year's room stays until W3"). W3 waits on the rate ([works.md](works.md)). Prices that ration, the land's season, more rounds of clearing and the opening all wait on the rate.
- **A change is judged at the size of the noise.** A history nudged by one part in a million million stands about 13 per cent from itself by 1900 in people, real wage and goods made, and main and a day's branch about 16 (DEVLOG.md, "Prices together").

Claude's reading: the game was working out two things that are not its to work out. One was when an idea is had, which went to history's calendar the same day ([schedule.md](schedule.md)). The other is the rate. This page says what the game takes as given, so that the rest can come out of it.

## The line

**Given: the planet, what can be made of it, and the human animal. Everything that is an arrangement between people comes out.**

[The road](../ROADMAP.md)'s five things stand: the ground, what can be made of it, what people want, what they know, and what is already built. This page sorts them. The ground and what can be made of it are given for ever. What people want is given too, and it is wider than goods: it has an order, it reaches over time, and it weighs work against rest. What they know is given by history's calendar. What is built, and how many people there are, is the state of a game, and comes out year after year.

| Given | Today | What is missing |
|---|---|---|
| The ground: rock, water, climate | the planet, made before the game | |
| What can be made of what, with what heat and hours | matter's rows | a plant bill from a source for each row that has a placeholder |
| What a body needs: food, warmth, shelter | the floors, checked against Allen's basket on 19 December ([rules/engel.md](../rules/engel.md)) | |
| The order of wants, and that a want has an end | food and drink have ends | ends for warmth, clothes and room (BACKLOG.md) |
| How long people live without medicine | the life table (`ages.rs`), with its source | |
| What a hand makes in an hour with hand tools | only where matter's row is a hand's way | a hand's way for every good hands can make ([supply.md](supply.md), piece 2) |
| Patience: what an owner asks for waiting | 12%, picked by hand (`hurdle`) | **10% a year, in goods, a setting** (below) |
| What rest is worth | not in: a fixed share of each age works at any wage | [hours.md](hours.md), pieces 1 and 2 |
| How fast people take up what can be known | 0.18 a year, read from the adoption lags ([schedule.md](schedule.md)) | how an idea goes from town to town is picked by hand |
| How many people one person can oversee | matter counts clerks' and overseers' hours | to be read as the real cost of size ([works.md](works.md), "One roof") |
| When an idea can be had | history's year, a floor ([schedule.md](schedule.md)) | |

**Comes out:** every price, wage and rent; what is made, where and by which way; where towns stand and how large they are; how many people there are; who owns what; whether and when a region takes up an idea; what an owner earns.

## The rate is given

Stella, 19 December 2026:

> "that rate is essentially the value of waiting, right? [...] that's something that should be innate to humans, like we live for 80 to 100 years or whatever [...] It's just like what we want in return, how patient we're willing to be."

> "the sort of interest rate could also be exogenous and fixed at about 10% because I think that's something to do with human patience."

**The rule.** An owner asks 10% a year of a works or a machine. It is in goods: a year's margin over the plant at the same year's prices, which is how `hurdle` is read already. It is one number, the same in every town and every year. It is kept with the settings, as `tree.pace` is, and a sandbox may change it.

Claude's reading of the number:

- Her paper's model takes the return an owner requires as given, and its worked example uses 9% with 5% wear. The game has 12% with 4%. Ten sits between two numbers already in use.
- It is patience and risk together. Shares and houses have returned about 7% a year after inflation in sixteen countries since 1870, and safe loans 1 to 3% (Jordà, Knoll, Kuvshinov, Schularick and Taylor 2019, "The rate of return on everything"; from memory). About 1750 consols paid 3 to 3.5% and the law allowed no loan over 5% (from memory). A works can fail, so its owner asks more than a lender on land.
- A lifespan gives a point or two of it: an adult of 1750 had a chance of one or two in a hundred of dying in a year.
- Whether patience is the same in every century is not known. The return on land and rent charges in England fell from about 10% in 1300 to 4% by 1800 (Clark 2007, *A Farewell to Alms*; from memory). Over the game's three centuries one number is a safe reading. It is given, as history's years are.

**What is asked is given. What is earned comes out.** A works earns more than 10% while its way is new and few have it, and its return falls toward 10% as works are built ([supply.md](supply.md)). The ruler is the profit rate of British industry: near 10% in the late 1700s, 15% early in the 1800s and over 20% by mid-century (Allen 2009, Fig. 3, read for the devlog of 19 December).

**What follows, and is meant.** With the rate given, nothing waits for want of savers. Whatever earns over 10% is built as fast as hands, bricks and tools can be had, and those have prices. A colony is poor in plant because plant takes years and goods to build, never because nobody would lend. That is the trade, and it is meant.

**What goes, and when.**

- **Now, on the road.** [rate.md](rate.md)'s R1 to R5 and the bank move past 1.0. R1 was built on the branch `rate-season` on 19 December and found the rate at its floor in every town, with nothing to say what a loan is worth. The branch keeps the bookkeeping of interest for the day it is wanted. Stella's hunch of 18 December stands in rate.md: "Although I have a feeling we might need banks, I'm not sure". Claude argued for banks that day and argues against them before 1.0 now. What changed is R1, built, with nothing sane to clear against.
- **With [supply.md](supply.md), piece 3.** `hurdle` 0.12 becomes the rate, 0.10. Its tripling where a town has "too many" works goes. The railway's 6% and the canals' hurdle stay as they are, picked by hand. Whether a line asks the one rate less a lower risk is for their own pages, with a source.
- **Not this page.** What a shilling is worth (rate.md, "Open") stays open, and the 1.75% stays until it is settled, after 1.0. The rate is in goods, so it does not wait for that.

## Ideas

When an idea can be had is given, and that is built ([schedule.md](schedule.md)). Stella, 19 December 2026, of why:

> "as long as you have some leisure time, people are sort of tinkering and they come up with new ideas, and that's kind of exogenous and like just linked to how powerful the human brain is, I guess. And then sort of the integration time of ideas and so on, which also is like a brain question."

Claude adds a second reason. The ideas of 1750 to 2050 came from a whole world. A region of half a million people could not have had them alone, so the calendar stands for everybody else. Whether a region takes an idea up comes out: its precursors in use, the town that finds it, the works that are built or not. No test of leisure is added. A poor region is late already, through its precursors.

## What is not given, though it could be

- **Births.** Stella, 19 December 2026: "fertility has to be endogenous, I think, because if we're going to chase sort of a Malthusian question, then that's, I think, very clear that, birth rates has to follow sort of the feeling of opportunity, how confident people feel in like the future life for their children". Claude's reason beside hers: the ground's scarcity reaches the wage through the number of people. With births given, the ground would stop mattering.
- **Hours.** Stella, the same day: "Hours is actually something that does need to be unpinned, you're right. Although for now it's fine if it's not." Today a fixed share of each age works, at any wage. That stays until [supply.md](supply.md) is built. Then [hours.md](hours.md), pieces 1 and 2, is the first thing let out.

## A test for the next thing that will not settle

When a quantity cannot be made to come out, ask in this order:

1. Is it the planet's, physics' or the animal's? Then read it from a source and give it.
2. Was it had by a whole world and not by a region? Then history gives it, as a floor.
3. Is it an arrangement between people? Then it comes out, and the fault is in what it comes out of.

A thing given has its source beside it in [RULES.md](../RULES.md), marked **given**, and is a setting a sandbox may change. It is never a cap on something that comes out.

## Rulers

To read beside a run, never to steer by.

- What a works earns, by decade, beside Allen's 10, 15 and 20%.
- All plant and buildings in years of the region's income (the gauge "Works in years of income"; Feinstein for Britain, from memory).
- Two games a nudge apart, read at 1900, with the rate at 7, 10 and 12%. Claude's guess is that the number matters far less than that it stands still.

## What it touches

- **The road:** the Economy line is ordered again around [supply.md](supply.md). The found rate, saving with a reason, the bank and the price of ground go after 1.0.
- **The reckoning:** its waiting is the given rate on plant. Its resting state has no rate to find: a wage for each town and a rent for each ground are what is left.
- **Works:** W3 no longer waits on R1.
- **Prices that ration:** "keep it" and "send it" read the given rate.
- **RULES.md:** a mark for what is given, beside true, half and made up.
