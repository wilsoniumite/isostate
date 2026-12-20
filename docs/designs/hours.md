# Hours: a household's day

Written on 18 December 2026 by Claude. Stella had asked that day: "are we missing some bigger system? Is there something that we need for 1.0 that we have to solve to actually like make the system behave properly?" This page is one of two answers; the other is [rate.md](rate.md). She said yes to both designs the same day. Most of piece 4 is built (below, "Built"); the rest is not.

## Today

- A fixed share of each age works (`who_works.rs`): 0.25 of those aged ten to fourteen who are not at school, 0.70 of those aged fifteen to 64, 0.55 of the old, 0.08 of the pensioned. The shares are the same in 1750 and in 2050, at any wage. Schools and pensions take people out by rule (`purse.rs`).
- One wage a town clears the hands wanted against that count (`econ.rs`).
- Free land lifts births and founds hamlets (`frontier.rs`). It does not hold a wage up.
- The old and the rich buy care by a rule with a cap (`care.rs`).
- Nobody works for themselves. Every hour worked is hired and every meal is bought.

So the wage has a ceiling, since a machine takes a task when it is cheaper than a hand ([rules/tasks.md](../rules/tasks.md)), and no floor but hunger. Nobody can choose time over goods, at any income.

Planet 7 on this day's `main`, both starts played to 2050:
- On the settled start a wage buys 16 times in 1950 what it bought in 1750 (the chained real wage), and each age works the share it worked in 1750.
- On the colony the same wage falls to a third of its opening by 1850, with 314,000 people on a region of 168 by 240 km. How much of its land was still free then was not measured.
- Nothing a player may change (a pension, rent paid out by head, a shorter week) changes how much people work, except by taking them out by rule.

## The idea

A household has two things to spend: shillings and hours. [incomes.md](incomes.md) gives the rule for shillings: the next one goes where it does most good. **The next hour goes where it does most good too.** Rest is a need like food and warmth: its first hours matter most.

An hour can go three ways:
1. **Sold** at the town's wage, for shillings that are spent by the rule for every need.
2. **Worked for the household itself**: on land it may use without rent (free land in a colony, a common), and in the house (fuel, water, cooking, washing, minding the young and the old).
3. **Kept** as rest.

With no further rule that gives:
- A household short of a bare living sells every hour it has. The share of households in that state, who cannot refuse, is a number the game can show.
- As a wage buys more of what a household still lacks, it sells fewer hours. When the gains go to goods it has enough of, and the need it lacks (room) grows dearer, hours stop falling.
- Where land is free, nobody hires out for less than a farm of their own would give. That is the floor under a colony's wage, and it sinks as the land is taken.
- Money that comes whether one works or not (rent paid out by head, a pension, a dividend) lets hours be kept.
- Piped water, gas and a washing machine give hours back, to sell or to rest.

## How it is reckoned

- **Once a year,** at the year's end, for the year to come, from the year just lived: the wage, the prices, what came in without work. Within a month the supply of hands is then a fixed number, as now, and the wage search finds one crossing. A supply that answered the month's own wage would bend back near a bare living and could cross the demand twice.
- **By group and town.** The groups are those of incomes.md. Within a group, households differ in mouths to each worker, which the ages give. The share that cannot refuse is counted over that spread, with no spread picked by hand.
- **One scale for shillings and hours.** The rule for every need gives the good of a household's next shilling. Rest has a curve of its own. A household sells hours until the wage times the good of the next shilling equals the good of the next hour of rest, or until it has no more hours to sell.
- **A hand is a year of work as worked in 1750.** A town's supply is its people in work times their hours over those of 1750, and pay is by the hour. Nothing else in the month changes.

## Numbers it needs

Each needs its source opened before it is written down.

- The most hours a person can work in a year: sleep and meals taken out.
- The curve of rest: one number, read from how far hours fell as wages rose where people could choose (Boppart and Krusell 2020; Huberman and Minns 2007; from memory).
- The house's hours, by what the town has: water carried or piped, fuel cut or bought, washing by hand or by machine (time-use studies; Ramey 2009; from memory).
- What free land gives needs no new number: it is the land's own yield for the hours put in, with no rent while land is free.

## What goes

The four shares of `who_works` become outcomes. Care's rule and its cap go: care is given at home or bought, whichever costs the household less. Free land holds a wage up, where today it only lifts births.

## Pieces

1. **The bench.** Single households, poor, middling and rich, with and without free land, with and without money that comes by head, choosing shillings and hours by one rule. It is the bench of incomes.md, piece 2, and is built with it.
2. **Hours in the game.** Hours a worker by group and town, set at each year's end. The supply of hands is people in work times hours. Two gauges: hours a worker, and the share who cannot refuse.
3. **Work on free land.** The colony's floor, and the old country's too once the two share a map ([opening.md](opening.md)).
4. **The house.** Its hours by what the town has; care given or bought. The 0.70 goes.
5. **The old and the young.** Leaving work when savings or a pension allow, and school as waiting that pays later. Built with saving ([rate.md](rate.md), piece 2).

## Built

On 18 December 2026, on the branch `earners`, most of piece 4: **the 0.70 went.** Men, women and children work at history's rates by age and sex, and a hand is a man's year of work, each counting as much of one as their pay is of a man's ([rules/hands.md](../rules/hands.md)). The rates are the life cycle Horrell, Humphries and Weisdorf (2020) read for working families: men the year through to 65 and half of it after, women the year through until about 25, then one day a week while the children are young and two once they are older; women at half a man's pay (Humphries and Weisdorf 2016); boys of ten to fourteen at 42% and girls at 24% (the census of 1851), at a quarter of a man's pay. At England's density in 1750 that is 0.40 hands a head where it was 0.49 at full pay.

Not built: the house's hours by what the town has, and care given or bought (the rest of piece 4); and hours chosen (piece 2), which is where the rates stop being history's of about 1800. Until piece 2 the women of 2050 work one day a week while their children are young, and children work until school takes them. Where piece 2 touches this: `WhoWorksParams::rate` is the one place a group's hours are read, and piece 2 replaces its fixed shares with the year's choice, group by group.

## Done when

- No share in `who_works` is picked by hand.
- A colony's wage does not fall below what free land gives while free land is in reach.
- Hours a worker fall while a wage buys more of what households lack, and stop where it does not.
- The core's old switch that pays rent out by head (`--regime commons`) is played beside the game as it is, on eight planets, and what happens to hours and to the lowest wage is written down, whatever it shows.

## Rulers

To read beside a run, never to steer by.

- Hours a worker a year, from about 1830 to 2000.
- The share of women in paid work, 1850 to 2000.
- What a colony's hand earned against the old country's, while land was free.
- How much less people earned when given money with no conditions for three years (Vivalt and others 2024; from memory, to be opened).

## What it touches

- **Incomes** gives the groups and the rule for every need. Rest is one more need in it.
- **The rate** gives saving. Old age is saved for, and school is waiting.
- **Works:** a step done "at home" ([works.md](works.md)) is a household working for itself or for sale. It is the same hour.
- **The state:** a pension becomes money that comes anyway and stops being a rule that takes people out of work. A week set by law waits for politics, after 1.0.
- **Births** read living and schooling, as now.
- **The window:** hours a worker and the share who cannot refuse are measures for the map and rows of the People screen.

## Open

Whether custom sets the week as well as choice. Works want their hands at the same hours, so a week is partly agreed and not chosen house by house. The bench may show whether that matters before 1.0.
