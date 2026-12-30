# What buyers would pay (30 December 2026, evening)

Stella: "you are a little bit predicting the future ... second order, third order, fourth order effects ... that's the thing we want to avoid with our agents. But ... first order effects, ... it's not just the price, but the demand"; "just because the price seems really, really high right now, that doesn't necessarily mean it's a good time to build something if it's a small good".

## The answer, in one place

`cost/src/more.rs`, `Market`: one good in one town or in all towns within reach. It has the price of today, how much is bought to be used, how much is brought, and who goes without. It answers four questions, all of the first order: how much would be bought of somebody new at a price (`room`), what one would fetch if so many more came (`fetches`), how much could be carried off at a price (`spares`), and by how much it gets dearer for whoever wants so much more (`dearer`). If it costs less more is bought, others bring less, and those who had none take theirs. What people would turn to instead, and what the others would do about it, nobody reckons.

| Who asks | Before | Now |
|---|---|---|
| a founder, of what he makes | his own sum (`works/demand.rs`), which was sound; the curve and the count of those who go without have moved to the shared place | the same |
| a founder, of what goes into it | the price of today, however much he wanted. The middle new works paid a quarter more for a run than its founder had reckoned | `dearer`, and never more than it costs to make |
| a founder, of stuff that he makes for himself | what it takes to make. So he burnt coking coal worth 90 pence under a kiln for a coal of 97 | what others would still give for as much of it |
| a founder, of what falls off beside it | the price of today for all of it; since this morning a makeshift limit | `fetches` |
| a promoter of a pipe or a wire | the gap of the day before; where nobody had any what the keenest offered, times all that would be used; and everything else in the pipe paid as much for a tonne as gas would | the gap that is left with his own load in it, between two `Market`s; no load pays more than its cart costs it now; and nobody pays more than what a proper plant on the spot would ask |

Thirty-five pipelines in Stella's country had promised 8.5 million pounds a year and taken 0.4. In the same country in 1910 the best one that anybody could think of promised 481,000 a year; now it is 2,700, and nobody lays it. So little oil and gas goes there that this is how it was in life as well. **To be looked at once a country burns natural gas in earnest, after 1960:** pipes must come then.

## What it did not explain, and what did

It was asked of 455 founders in the country of 1836 what they had counted on: what was missing that day, people who would buy more, rivals who would stop, those who go without. Two years and more later their works made 4 in 100 of what had been planned, and the middle one nothing. **It made hardly any difference what they had counted on**: whoever planned for less than a twentieth of all that was used around him, or for what was missing that very day, made 11 to 13 in 100.

The ten largest plans had all been reckoned with stuff from a mine of one's own. The founder put a third of the coin into the mine and a third into what stood above it, and borrowed the rest for both. What stood above opened after a season, bought at the market's price what it had been reckoned to have for a tenth of it, and closed; the mine came after years or not at all. So now the mine comes first, with all of his own coin; what is to stand above it is begun when it stands, if it still pays then; and the years that it takes stand in the sum (`works/begin.rs Stage::Digs, build_above`).

## What came of it

| Country | Lives and years | By whole years, new beside old |
|---|---|---|
| planet 1 from 1836 | two lives of six years, the last three | made in an hour -1.7 and +2.1 %; invested -12 and -8 %; plants in use +4 and +8 % |
| a small country from 1750 | one life of 25 years, in halves | made in an hour +3.2 and +0.8 %; invested +1 and -32 %; plants in use +4 and +8 %; hungry -51 and -24 % |

Of the founders after 1836, two years and more later: 333 plans for 742,000 pounds a year instead of 455 for 1,823,000; 58 in 100 of the works open instead of 51; made of what was planned 8 in 100 instead of 4. **The middle one still makes nothing.** So the greater part of the riddle is not what buyers would pay. It is why a works that stands, in a place where the price would pay it, does not run.
