# Bigger regions, more towns

Stella, 17 December 2026: "just having bigger regions, because I want to make sure that the region can cover enough ground to have interesting geography, but also like, spread deposits out of different materials so that cities really need to trade and all this kind of thing. And I know that puts a lot of pressure on performance, but I'm hoping that just we can work on performance when it becomes a problem."

## Today

(Since 20 December 2026 a region is twice the area, 240 by 336 km, 120 by 168 squares, its settled start twelve towns and 270,000 people, and a game begins half settled: [land.md](../rules/land.md), "The region's size", and [landfall.md](../rules/landfall.md). Below is the page as written on 17 December.)

A region is 168 by 240 km, 84 by 120 squares of 2 km. It ends 1850 with 18 towns on either start. A bigger map would not get more of them:

- At most one town is founded a year, from six candidates, two of them tried. Towns that gave people away rest for eight years. There are 48 places for towns at most (`peopling.rs`, `params.rs`, `sim.rs`).
- A settled start has 135,000 people and six towns, whatever the land. On planet 7 that is about five people to a square kilometre. England had about nine times as many then.

## The size

| Sides | Ground | Share of planet 7's land | Degrees of latitude |
|---|---|---|---|
| 1 | 40,000 km² | 9% | 39 |
| 1.5 | 91,000 km² | 20% | 59 |
| 2 | 161,000 km² | 35%, about a continent | 79 |

**One and a half is the new size.** It crosses from warm to cold land, and on most planets it should hold some ores and lack others. Twice the sides wants a planet of 450 to 500 km radius, and making that costs more in wear at 500 m; measure it before offering it. The size is a choice on the planet page, with 1 kept for a quick game.

## What breaks past today's size

Three things go wrong quietly, so mend them first and test each:
- courses of roads and railways are kept in 16 bits at 1/256 of a square, which ends at 256 squares (`courses.rs`);
- lakes are numbered in 8 bits (`crossings.rs`);
- several walks along paths stop after 100,000 steps (`haulage.rs`, `ports.rs`, `highways.rs`, `canals.rs`, `ways.rs`).

The fixed size itself stands in about a dozen places (`globeland.rs`, the globe's `flat.rs`, the planet view, the small map).

What slows faster than the ground grows: one full search of paths for each town over every square (`transport.rs`), and everything that looks at pairs of towns. One search that spreads from all towns at once gives each square its nearest market in a single pass.

## Towns by cause

A market is founded where the carting it saves is worth more than what a market costs to keep. Every year each place is asked, over the whole map, and as many are founded as pay. No ration, no spacing, no rest for donors, no last place. The towns of 1750 come from the same rule, played on the land as it was farmed then, and so does the number of people: what the land feeds with 1750's farming.

Before any of it: log for twenty years which of today's limits refused each candidate. It takes an hour, and it says which one matters.

Then take the dates out: a town's reach from the cost of the daily journey, its density from how high it can build and what its ground costs, where its people live from where the work is.

How many people there are in 1750, and how much of the land they hold, is a page of its own since 18 December 2026: [opening.md](opening.md).

## Order

1. Shops are counted ([works.md](works.md), W2). The squares themselves cost little. The shops do: the colony's slowest year takes 24.5 seconds today, and a map with more people on it would multiply that.
2. The three quiet breaks, and one search for all towns.
3. Towns by cause, at today's size.
4. One and a half times the sides.
5. The other dates.

## Done when

A region of 252 by 360 km plays from 1750 to 2050 on both starts with the slowest year under 6 seconds, has several dozen towns, and at least one ore that everybody needs and only one corner has.
