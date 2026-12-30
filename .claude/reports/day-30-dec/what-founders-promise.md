# What founders promise themselves, and what comes of it (30 December 2026)

Asked of the region of planet 1 (170 by 238 km, 790,000 people) on New Year's Day 1836, of every works that somebody had founded since 1750: `iso-run fears --take-up late/p1-1836.world --days 2 --founded`.

| 19,125 works that were judged for a year or longer | a tenth below | a quarter below | the middle one | a quarter above |
|---|---|---|---|---|
| promised in a year, of the outlay | 0.12 | 0.40 | **1.05** | 2.8 |
| kept in a year, of the outlay | -0.02 | 0.00 | **0.00** | 0.00 |
| promised in a year, of the takings | 0.07 | 0.19 | 0.34 | 0.56 |
| kept less promised, of the takings | -0.82 | -0.55 | **-0.33** | -0.18 |

All of them together promised 253 in 100 of their outlay a year and kept 1.3. Of 1,730 founded in the last six years 65 in 100 stood cold, were ruins or were gone. In the three years from 1836 on, 1,747 times a firm founded since the first day could not pay:
974 of these had no orders, 486 no price that pays a run, 120 no stuff, 108 no coin (`iso-run ventures --years 3`).

**Those that are flats now are among them.** 1,058 of the works that seemed to be open in 1836, and 2,350 in Stella's country of 1885, are old walls in which people live. They keep nothing and take nothing, and make the old years look worse than they were. Without them the picture is hardly better. Of the 1,730 founded in the last six years
16 are flats; of the others the middle one had promised 99 in 100 of its outlay a year and kept nothing, and only the best tenth kept more than 9 in 100. Of the works that are open, what they took in the last year as a part of what was promised:

| open for | works | the middle one | a quarter above | all together | kept of all takings |
|---|---|---|---|---|---|
| 1 to 2 years | 276 | 0.08 | 0.23 | 0.10 | -0.01 |
| 2 to 4 | 283 | 0.13 | 0.33 | 0.12 | 0.19 |
| 4 to 8 | 327 | 0.17 | 0.51 | 0.19 | 0.27 |
| 8 to 20 | 448 | 0.22 | 0.52 | 0.12 | 0.16 |
| more than 20 | 449 | 0.13 | 0.52 | 0.05 | 0.19 |

So a works that lasts keeps a fair part of what it takes. What is wrong is how much it sells: a tenth to a fifth of what its founder reckoned with.

**Everybody believes his sums all the same.** What came of works is told and heard (`judging/hope.rs`), but it was weighed for each pound that those firms own against ten years of the belief that sums are right. New works are a small part of what they own, and so people
reckoned with 2 to 6 in 100 less than the sums where 35 to 40 in 100 would have been true.

**It was tried to let them believe it, and that made the country poorer.** The weight of the first belief (`judging/told.rs`, `Heard::hopes`, where `REMEMBERS` stands twice as a weight) was set from ten years to one and to a tenth of one; people then reckoned with 24 and 35 in 100 less. Six years each, one luck, means of the last four years:

| | from 1790: ten years | one | a tenth | from 1836: ten years | one | a tenth |
|---|---|---|---|---|---|---|
| hungry | 2,603 | 6,618 | 10,390 | 1,894 | 10,910 | 8,326 |
| output, millions | 4.08 | 3.89 | 4.31 | 3.10 | 2.28 | 2.34 |
| without work, share | 0.136 | 0.139 | 0.145 | 0.164 | 0.179 | 0.180 |
| building under way, thousands | 793 | 450 | 481 | 776 | 412 | 423 |
| real wage | 0.478 | 0.471 | 0.380 | 0.713 | 0.692 | 0.674 |

Whoever founds too much loses his own coin and gives everybody else work and cheap goods. So people were left as hopeful as they were, and this is not in the game. To be more cautious is no cure for a sum that is wrong.

**What is to be asked in the architecture review:** why the sums are so far off in the first place, and whether a country in which the middle founder keeps nothing can grow as one should. More than half of all failures are works without orders, so what a founder takes for the room in a market (`works/demand.rs`, `Buyers::room`) is the first place to look: several who see the same gap on one day each reckon
with the whole of it, and whoever comes first has filled it when the others open.

## The morning of 30 December: six causes, one after another

Each was found by asking the works themselves: a line for each founder on the day he decides, for each works in its first year, and for each bid that found nobody (`D:/WS/isostate-work/scratch/probes/*.py` set such lines in, `git checkout -- crates` takes them out; the scripts that read them are in `scratch/night/`).

1. **Founders built for wishes and not for custom.** 84 in 100 of what they laid out in 1836 went into works that were to make more than all their towns used. A zinc works for £37,639 was to make 768 measures a month where 13 were used; 1,352 had been "asked for in vain". One builder wants zinc for one roof
   and asks at every market until he has it; ten merchants each want weeks of what lacks in the next town; families at their benches want stuff for these. Mended in three places: a builder's want counts as one order (`market::ONCE`); a first lot at a bench is no larger than what the family has the coin for
   (`people/making.rs`, `first_lot`: coal sold under another name is two minutes of work a sack, and a family with £280 asked for £8,039 worth of anthracite every week); and whoever founds counts what was asked for in vain for no more than as much again as is bought (`works/demand.rs`, `lacking`).
2. **An engine was worth a tenth of its price to those who had to have one.** In the cost of a run stand its wear and the waiting for the coin in it; in what a works would give for one only the wear stood. Of 133 works that opened in 1839 the middle one never ran in its first year, with engines for sale in its own town
   (`works/machine.rs`, `worth`).
3. **The first coin went up to the owners in the first month.** A works keeps as many weeks of coin as its bad weeks have taught it, and a new one has had none. Of £16,810 with which 46 works opened £10,081 was taken out within eight weeks (`works/memory.rs`, `holds`).
4. **New hands do less than old ones,** and a new works paid four tenths more in wages than its founder had reckoned (`works/prospect.rs`, `hands_know`).
5. **Who makes part of his stuff himself reckons wrongly.** Where a run does not pay with bought stuff he adds a pit or a tannery in his head, whose stuff costs him less than the market's, and now it pays. When it stands its stuff could be sold at the market's price, and what is made of it is a loss still: a run costs 2.4 times what
   he thought (31 works), against 1.33 times for those who buy everything (30). **But a country without them is worse off:** with `works::given::MAKES_ITSELF=0` 15,000 went hungry in a year instead of 9,000 from 1790 on, and 26,000 instead of 1,200 from 1836 on. So nothing was changed. It wants a better sum, in which the second step has
   to pay with what the first could be sold for once there is more of it.
6. **Runs that cost more than they fetch from the day a works opens** are the largest group that is left (22 of 83 works after eight weeks), most of them of the fifth kind.

What came of it, four and a half years from New Year 1836 on, of works judged for a year or longer: shut or gone 50 in 100 before, 44 after 1 to 4; by what was laid out 69 and 52. From 1790 on 40 and 35, 47 and 40. **The middle founder still keeps nothing, and those that are open take a tenth of what was promised.**

**A better sum for the fifth cause was tried and is not in the game.** Own stuff stood in the sum at what it could be sold for once so much more of it came to market (`own-stuff.patch` in `D:/WS/isostate-work/scratch/probes/`). Three small countries for thirteen years: wages 4 in 100 higher, output 2 lower, hunger 42 higher. From 1790 and 1836 on, six
years each: output 10 and 13 in 100 lower. In the same three small countries nothing got clearly worse with `MAKES_ITSELF=0` either (wages 8 higher, output 1 higher, hunger 32 higher); hunger differs by several times from one life to the next, so that the harm in the two old countries above rests on one life each.
