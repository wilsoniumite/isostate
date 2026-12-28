> **Put away on 28 December 2026.** This is SPEED.md as it stood until then, unchanged: the diary of the nights in which the years after 1750 were made quicker, with every cut and what
> was tried in vain. All its tables are of small regions or of the first eleven years. How to measure, and where a day goes in a country that is a hundred years old, stands in `SPEED.md`.

# Speed: where a year goes, and what to change next

Measured again on 24 December 2026, with ground of their own, one plan for the first day, water and wires, money and true bills in; and once more by a second pair of eyes that morning, with lives, harvests and households in as well. The first two parts are for Stella, the rest is for builders.

## The night of 25 December 2026: second shops, and why each year took longer than the last

Small regions (`--quick --cut 120,160 --before 0`), luck 1, seconds of work on one thread (`--stopwatch --work`), main of that night before (558d1209) and after, side by side on a computer that others kept full: on a quiet one
all of them would be some third less, and a single run lies up to a tenth beside its mean. About half of it comes of the cuts and half of there being fewer shops. The steps of 1753:

| | Planet 7 | Planet 5 |
|---|---|---|
| The whole year | 73 → **61** | 103 → **93** |
| · people | 18.0 → 14.9 | 22.5 → 19.1 |
| · trade | 5.0 → 3.3 | 8.6 → 5.8 |
| · water for the fields | 1.9 → 1.1 | 0.2 |
| Markets | 8.4 → 6.2 | 12.4 → 9.5 |
| · who trusts whom | 2.7 → 1.4 | 4.2 → 2.3 |
| What people hear | 5.3 → 3.6 | 6.5 → 5.1 |

Year by year on planet 7, 1750 to 1754: 39, 54, 68, 73, 76 before, and 38, 51, 60, 61, 62 after. From the third year to the fifth that is 4 in 100 more, for 3 in 100 more people. The aim, a fourth year that is a third quicker, is not reached.

**Eleven years, held against each other by a second pair of eyes** the same morning, with what a thing cost a house put right and builders' plans that sleep (`quick_year`) in as well; the computer as full as before:

| | 1750 | 1752 | 1754 | 1756 | 1758 | 1760 |
|---|---|---|---|---|---|---|
| Planet 7, the whole year | 36 | 55 | 54 | 51 | 48 | 57 |
| · trade | 1.2 | 2.8 | 2.9 | 3.0 | 3.2 | 4.5 |
| · who trusts whom | 0.6 | 1.4 | 1.4 | 1.5 | 1.6 | 2.3 |
| Planet 5, the whole year | 52 | 78 | 83 | 98 | 114 | 103 |
| · trade | 2.0 | 4.6 | 6.8 | 9.7 | 11.9 | 11.5 |
| · who trusts whom | 0.7 | 2.0 | 3.0 | 4.7 | 7.1 | 8.2 |

On planet 7 the growth has stopped. **On planet 5 it has not:** from 1752 to 1760 people grow by an eighth, the houses from 259 to some 400, and trade and who trusts whom to two and a half and four times what they were. That is the square of the sellers,
and a cheaper pair does not take it away. What would is that a buyer asks only the few who sell cheapest, or those from whom he has always bought; it changes histories.

**Why it grew.** Three in five of the merchants' houses did not earn half a living and nobody had told them. Once a year each asked whether it fed a family, and answered by what its shelves *meant* to sell; but an
empty shelf goes on meaning to sell what it cannot get. So hardly one ever gave up, and each of them looked at a hundred shelves every week (`iso-run shops`; `OPEN.md`, *Second houses*). They are judged by what the books say they earned now, and
their number settles.

**What was cut,** each a commit that changes no history. The largest first.

| What was done in vain | |
|---|---|
| Of every good, every family asked each of its eight benches what of it is theirs, also where none lay in the house, and where no bench has a use for it | `Group::worked`, `Group::benched_of` |
| Whenever a field changed its market every group of the town was copied whole, before it was known whether anybody goes along | `people/along.rs`, `cut` |
| At every stall for every buyer all his promises were gone through, and for each two a tree of all pairs of the country was searched. Now each seller and each buyer is looked up once for the day, and what a seller knows of his buyers lies side by side | `world/market_day.rs`, `who_trusts_whom`; `cost::seller` |
| Every house asked some thousand times a day what the carriers of two towns want for a tonne, by place on the cart, and got the same few numbers | `trade/legs.rs`, `ask_at_inns` |
| Each day the whole larder was gone through to see whether something of it was grown and met that day | `people/own.rs`, `sell` |
| A purse was found at the desk of its town by halving a list of ten thousand | `books/desk.rs`, `places` |
| The three tanners whom a mill owes for hides were looked for among the wages of its hundred hands | `Books::on_trust` |
| Farmers who wanted a lake for their fields had it reckoned behind walls of up to sixty metres when one of twelve held water enough. In dry country more of them ask every year, and by 1754 it was 4 in 100 of all work | `cost/dams.rs`, `best_dam` |

**Who trusts whom** still goes by pair, but a pair is a few sums now and one look into a short list, and whoever owes more than he has is told no before that. It still grows with sellers times buyers.

**What is left is flat.** After these cuts no single function takes much more than 3 in 100 of a year. The largest parts are builders' plans (16 in 100, before `quick_year` has kept with each what follows from its stages) and what families buy (8). `ask.py` and `prof.py` in
`D:/WS/isostate-work/scratch/quick-shops` say of any function who calls it and where its time goes.

## The small hours of 25 December 2026: people, and the plans of builders

Seconds of work on one thread in 1751 (`--stopwatch --work`): main of half past two that night (558d1209), the same with the first cuts of `quick_shops` (books, trade, markets, benches), and with
those of `quick_year` on top. All programs of a row ran side by side while others were at work, so go by the shares and not by the seconds. The marks are the same: six small countries
(planets 7 and 5 with two kinds of luck, 1900 and 1990), and the whole region of planet 7 for two years. The second pair of eyes held them on planet 3, and on planet 12 with sixteen edits on the way, for two years each, and lived six countries (planets 7 and 5, new land, edits, 1900, 1990) with a program that
takes no short cut and says so where one would have been wrong (every sleeping plan lived on a copy, every kept list made again, every bench asked for everything): the same marks, and not one word.

| 1751 | Planet 7, small region | Planet 5, small region | Planet 7, whole region |
|---|---|---|---|
| All of the year | 55.0 → 50.2 → **44.1** | 72.3 → 68.6 → **61.6** | 293 → **246** |
| · people | 13.5 → 11.6 → **9.2** | 15.4 → 13.8 → **11.2** | 63.9 → **47.5** |
| · building | 8.3 → 8.2 → **5.7** | 10.9 → 11.2 → **8.0** | 39.4 → **29.0** |
| · what everybody hears | 4.5 → 4.0 → **3.4** | 5.3 → 4.9 → **4.3** | 23.1 → **18.2** |
| How often building asks for memory, millions | 29.7 → **7.2** | 41.3 → **10.5** | 134 → **32** |

The first year of a beginning in 1900 (planet 7, small region) comes down from 98 to **82**, and of one in 1990 from 115 to **106**; there `works` weighs more, and so does whatever looks for places to found something.

**Plans.** They were an eighth of the year by then, and no longer three tenths, since `quick`.

| What was done in vain | |
|---|---|
| Lists of goods and hours for a fortnight, half a year and the end, made anew at each look, though the stages had not moved for weeks | `building/src/stages.rs`: kept beside the stages, which can be changed only through two doors that forget them |
| Six thousand plans opened every day, four times over, though more than a quarter of them could do nothing: they wait for a lender, have no coin, or nothing of theirs is sold today | `project::Nap`: what has to be known for that lies side by side for all plans, and `Building::wake` is the door for whoever changes one from outside |
| Whether a good can be had, asked for all 330 goods in each town | asked for those that somebody builds of |

**People.** "What they buy" was the largest step. In a small region families stand before a stall 2.8 million times a year; 2.2 million times it is their week for it, and 1.25 million times they bid. Of these
bids 98 in 100 are for something that is on sale. That does not fill them: with those for the bench there were 1.51 million in 1751, and 1.07 million of them got anything (counted by the second pair of eyes, with bold founders in). But
who will go home with nothing cannot be known beforehand, for sellers name their prices on the same day, and what buyers did not get stands on the board that evening as `unmet` and `short`, by which others act. So there is nothing to be left
out there without another history. What could be left out:

| What was done in vain | |
|---|---|
| Each larder of sixty things searched for every good of the day, by the kitchen, the bench and the field in turn | `people/src/lying.rs`: gone through once in the morning |
| All benches asked for every good, also when somebody hears what was bought | `Bench::goods`: a bit for each good that a bench has to do with |
| One in five worked out four prices with nothing in the purse that was free for it | `buying::goods` looks into the purse first |
| The prices of the far market added up by each family for each day of the week to come | `journeys::stalls`, once a day for the town |
| Two hundred goods gone through seven times to see what a home has used up of forty | `using::week` |
| A town asked for all the houses of each family, three times over, whenever a village changed its market. In 1990 that is every day | `along::cut` |
| Coin and goods rounded by `libm`: one in a hundred of a year for the whole game | `base::maths::nearest`, held against `libm` on 1,800 million numbers |

**Tried and left out.** *Sharing out a town's households* among threads, which this page asked for since 24 December: the towns of a region are nearly alike in size, and the largest keeps one thread for
1.8 seconds of the 22 that acting takes in a small region. On eight threads the least that acting can take is 2.8, so nobody waits for it. In 1990 there are large towns, but there all people together are only a quarter of what acts. *Putting the fields of a plan side by side that are looked at every day*: no difference.

**What would change a history,** and is not done. What each would give is reckoned from the profile and not tried.

* **Homes settle their week in one run.** A run in the books does as much as its scarcest thing allows, so whatever a home uses up is a run of its own, some forty a week for each family. A run that takes of each thing as much as is
  there would be one. About 1 in 100 in `people`, and a good part of the 3 in 100 that the books need for all runs. What is eaten would be the same, but not the order in which the day's runs are drawn.
* **Plans that stand still go to market once a week.** Half of the plans that do anything on a day stand still. Most of them have a little coin, so they bid for their goods on every market day, and have done so in vain for weeks.
  Some 2 in 100, and what their bids cost the markets. (Counted before builders took their coin home while nothing goes forward: since then fewer of them have any.)
* **Whoever has less than a penny for a thing does not go for it.** One bid of families in seven is for less than a penny. Less than 1 in 100, and what those bids cost the markets.

## The evening of 24 December 2026: lanes, the plan of the first day, and builds

Small regions (`--quick --cut 120,160 --before 0`), seconds of work on one thread (`--stopwatch --work`), main of 22:46 that evening
without and with the cuts, both built alike, the mean of three turns one after the other. A single run lies up to a seventh beside its mean:

| | Planet 7 | Planet 5 |
|---|---|---|
| Until the region stands | 26.8 → **21.0** | 42.6 → **33.5** |
| · the plan of the first day | 20.1 → **10.9** | 31.1 → **16.7** |
| · roads and lanes of old | in the first week → 3.0 | in the first week → 5.9 |
| The first year | 35.9 → **23.5** | 53.7 → **34.1** |
| · lanes to the villages | 11.3 → **1.0** | 19.1 → **1.5** |
| Beginning and first year together | 66 → **47** | 99 → **71** |

* **Lanes.** 800 to 1,200 searches of 12 to 18 thousandths of a second each. One takes a third of that: a track is looked for no
  closer than the ground is known, it follows the ground (every hand's breadth between two looks was dug and filled before), and what is still to come is
  reckoned along the old ways that lie there (`ways/src/line/search.rs`, `bare_ways`), which railways gain by as well. And four in five of them are looked for on the evening
  on which the country is laid out, on all threads at once, the lanes of one round beside each other (`building/src/old.rs`).
* **The plan** raised for every good, every month and every household how much of it is left to the same power: once for each town now
  (`people/src/shelf.rs`, `Wanes`). And what everything costs at nine rents is reckoned from one page.
* **Builds** were what the processors did most of. See below.

What was tried and left out: reckoning a cost anew only where something it hangs from has sunk (`matter/src/closing.rs`): in nearly every round
nearly everything sinks, and keeping count cost what it saved. Leaving ways out from the start of which nobody may hear gave a fourteenth of that step and is not worth its lines. And judging a region
only by the belt of the ball in which it lies (`planet/src/region/offer.rs`): on a ball of 350 kilometres the belt is most of it, and it took longer.

Lanes lie otherwise, so marks moved with the commits on lanes; the others changed no history (planets 7 and 5, the first year). Held against main at the
end of 1751 under four kinds of luck, with the lanes as they lie now: people 194,900 and 195,000 (planet 7), 303,400 and 303,500 (planet 5); deaths in 1751 5,025 and 4,979,
7,594 and 7,647; of hunger 223 and 157, 203 and 198; works 260 and 275, 467 and 464; wheat at 1.9 and 2.5 pounds, 2.1 and 1.7, where one kind of luck differs from
another by four times; lanes 3,203 and 3,259 km, 4,912 and 4,852; to market it is 35.3 and 32.8 km, 41.9 and 38.2, because roads are there from the first morning on.
1900 and 1990 (planet 7) are lived through as before.

**The lanes that were missing.** In main 161 of 634 villages of planet 7 had no way to their market once the lanes were laid. In 57 of 69 tries that failed it
was the shore: the course touched a square of the coarse sheet that is called sea, where the land itself is dry or the water a hand deep, and
over water only a bridge might lie. The first cure laid such a lane on the ground as it was, up cliffs and along the bed of the sea. Now the land itself is asked where the water is and how deep (`ways/line/level.rs`),
a cart wades what a ford's depth allows, a boat takes it over the rest, and 631 of 634 have their lane, and 1,023 of 1,033 with a settled start.
And of the lanes to one place one is laid in a round, so that the next turns into it: 102 km of 2,177 have another lane within a hundred metres, where it was 119 of 2,346 (planet 7).

### What a build costs

`cargo build` for `iso-run` with six jobs, seconds of the processors in all of the programs that it starts:

| | As it was | Pieces kept (`incremental`) | and nothing optimised across pieces | and the nine lowest crates in one piece each: **the profile now** |
|---|---|---|---|---|
| All of ours | 1,760 | 1,965 | under 1,770, with other people's libraries | 1,350 |
| A number in `ways` | 1,350 | 45 | | 72 |
| A line in `base` | 1,875 | 61 | | 59 |
| A number in `building` | 635 | 42 | | |
| A sum in a rule of `fields` | | 46 | | 22 |
| A field more in what a farm remembers | | 500 | 271 | 242 |
| A figure more on the board | | | | 476 |
| The beginning and ninety days of planet 7, by that program (the mean of four, taken in turn) | 40.0 | 42.3 | 50.6 | 45.8 |

The mark of the first year is the same under all four, and under `shipped`, which is what the packing builds. Whoever builds and runs as I did this evening
(four merges, ten new fields, fifteen changes inside a function, an hour of runs) comes to about 10,000 seconds with the profile now, 15,000 with pieces kept alone and over 30,000 as it was.

* Other people's libraries take 780 more, once for each copy of the project. Copying the `target` folder of another copy along saves that, and nothing else.
* **All smoke tests** (`iso-run check --all`) took 1,280 seconds of the processors after these cuts and take 1,000 since half of them take up one first morning, thought out by
  whichever comes to it first, and all of them one planet. `--only WORD` thinks out its own.
* **Compiling the screens and `app` with less care (`opt-level = 1`)** gave nothing: 496 against 512 for the field of a farm.
* **What takes longest** (seconds of all of ours from the start): `drawn` 175, `world` 110, `planet` 100, `screens` 91, `building` and `fields` 89, `matter` 85, `scene` 83,
  `facts` and `works` 79, `app` 76, `game` 73. Half of what the compiler has to work through in `world` is writing worlds down and reading them, and
  walking over two of them side by side (`world/src/differ.rs`): the same code for every type in the game, made three times over.
* **Why a new field is dear:** everything that is made for a type that holds a farm is made anew, in `world`, `game`, `screens` and `app`. A box round the parts of the world did not help.
* **Not tried:** building without line tables, and the linker that comes with rustc (`rust-lld`). Linking takes some four seconds of a build.

## In short

- **A year of a whole region takes 14 to 20 seconds** on eight threads that nobody disturbs, and 23 to 37 without the cuts of this night. That is 1.2 million people in 26 towns. What happens in it is the same to the last bit.
- **A small region takes 5 to 7 seconds a year** and not 7 to 9. The aim is three, so it is halfway there; a whole region is far from it. Where others are at work on the computer all of it takes up to twice as long, and the cuts give a quarter to a third and not nearly half.
- **Later years no longer get slower and slower.** The tenth year of a whole region took half as long again as the second. Half of that was one thing: whenever a household died out, every street of the region was asked whose houses stood in it.
- **The wait before a game** is some 18 seconds for a whole region, and was 31. (The making of the planet comes before it, the first time.)
- **More than sixteen threads help nobody.** The game now takes no more than that for the world. With 47 a year took a quarter longer whenever something else ran on the computer.
- **What is left** is spread thin. No single line of the program takes two in a hundred of a year any more. The largest parts are people (a fifth), then building, fields and towns (a tenth each).

## Before and after

Seconds a year on a coarse planet (`--quick --number 7 --before 0`), the same game without and with the cuts of this night. The threads were let go before those of other programs, on a computer on which others were at work: a single year may be off by a fifth.

| Region | Year | Eight threads | One thread |
|---|---|---|---|
| Whole: 26 towns, 1.2 million people | 1750 | 38.5 → **29.2** | 172 → **146** |
| | 1751 | 31.8 → **23.8** | 148 → **109** |
| | 1752 | 54.2 → **23.0** | 170 → **120** |
| | 1759 | 50.2 → **29.5** | |
| Small (`--cut 120,160`): 190,000 people | 1750 | 12.7 → **9.3** | 29.1 → **24.1** |
| | 1752 | 9.0 → **6.7** | 27.6 → **19.8** |
| | 1759 | 10.9 → **8.2** | 28.9 → **22.6** |

All ten years of both regions have the same mark before and after. The program holds 1.7 GB for the whole region after ten years, 2.2 at the most, and 0.5 for the small one.

Three small cuts came after this table (the dead left out of the lists, plans found by their number, the weekday of each good), and `lives`, `harvests` and `households` came in. Main of that hour without and with all the cuts, eight threads let go before those of other programs, one run after the other:

| Region | The beginning | 1750 | 1751 | 1752 |
|---|---|---|---|---|
| Whole | 30.6 → **17.8** | 36.8 → **19.1** | 22.9 → **14.4** | 28.7 → **16.4** |
| Small | 6.4 → **4.2** | 9.4 → **6.8** | 6.6 → **4.6** | 6.8 → **5.1** |

The marks were held against main's on other ground too: planets 3, 12 and 21, a settled start and a start on new land, three to six years each; planet 12 with ten edits on the way (ore laid and taken, a town founded, people sent away, land raised); and `iso-run follow`, which writes the books one by one. All the same.

---

# For builders

## How to measure

```
iso-run run --quick --number 7 --before 0 --to 1752 --marks --stopwatch
```

It prints what the beginning took, and for each year every step of a day: seconds, how often, how often it asked for memory, each part under its whole. At the end it tells the memory held, how many rows each list has and how many of them still stand, and what a kept year weighs.

- **A new step** is one line: `let _step = watch!("act/people/buying");`. It ends where the name goes out of sight. While nobody measures it costs one look at a flag. `world` reads no clock; `app` hands one in (`base::watch`).
- **`--marks`** is the test for a cut. If a mark differs, the cut changed history.
- **On a busy computer the clock lies**, by three times and more on eight threads, because whoever holds a piece of the work is sent to sleep and all others wait for it. Two ways out:
  - `RAYON_NUM_THREADS=1` with `--work`: the stopwatch then goes by what the thread did, and hardly minds the others.
  - Start the program with a high priority for a minute, old and new one after the other. Only that says how well eight threads share the work.
- **`--apart`** lets the nine parts act one after another, each with all threads. What a part then takes by the clock with 8 and with 40 threads says how long its longest chain is: how much of it one thread has to do by itself.
- **`iso-run view --flight`** does the same for the picture: once round a place, down and up again, with what each part of each picture took.

## Where a year goes now

Whole region of planet 7, 1751, one thread, on 25 December 2026 while others were at work (every step took up to twice as long as by itself, so go by the shares): 3,100 groups, 1,200 works, 25,400 plans that are not over.

| Step | Main of that night | Now | In 100 |
|---|---|---|---|
| The parts act | 191 | 157 | 64 |
| · people | 63.9 | 47.5 | 19 |
| · building | 39.4 | 29.0 | 12 |
| · fields | 24.7 | 24.3 | 10 |
| · towns | 23.6 | 23.4 | 10 |
| · trade | 25.8 | 19.8 | 8 |
| · works | 7.4 | 7.2 | 3 |
| · banks, state, knowing | 5.7 | 5.6 | 2 |
| Markets | 37.9 | 30.7 | 13 |
| Everybody hears | 23.1 | 18.2 | 7 |
| Night | 16.3 | 16.0 | 7 |
| Acts carried out | 13.6 | 13.4 | 5 |
| Morning | 5.3 | 5.2 | 2 |
| **All** | **293** | **246** | |

The same a day earlier, undisturbed, with eight threads beside one, before law, coin and trade had grown. About 4,000 groups, 900 works, 29,000 tracts, 190,000 promises, and tens of thousands of plans that are not over.

| Step | One thread | before | Eight | before |
|---|---|---|---|---|
| The parts act | 75.9 | 105.7 | 12.2 | 15.8 |
| · building | 31.9 | 54.5 | | |
| · people | 14.4 | 14.2 | | |
| · towns | 13.2 | 18.8 | | |
| · fields | 8.7 | 8.8 | | |
| · works | 4.5 | 5.3 | | |
| · trade | 2.2 | 2.2 | | |
| Markets | 10.3 | 13.5 | 2.6 | 4.2 |
| Night | 6.9 | 7.8 | 2.5 | 2.5 |
| Acts carried out | 5.4 | 9.9 | 2.2 | 5.1 |
| Everybody hears | 5.0 | 4.7 | 1.9 | 1.7 |
| Morning | 3.4 | 4.1 | 1.7 | 1.7 |
| Copying, recording, checking | 2.6 | 2.6 | 0.9 | 1.0 |
| **All** | **109** | **148** | **23.8** | **31.8** |

**Eight threads are four and a half times as quick as one**, and forty are no quicker than sixteen. Two things hold them up. What only one can do comes to about 9 of the 24 seconds: what everybody hears (building 1.6), the night's pages (1.4), what falls due in the morning (1.1), lining up and sorting for the markets, the ground's own acts. And while the parts act, the longest of them is waited for: building by itself takes 7 seconds on eight threads, towns 4, fields 3.

## What was cut on the way here

One commit for each, with its figures. The largest first.

| What was done in vain | |
|---|---|
| Whenever a household passed on what it had, every site and every street of the region was asked whose it was | `land::cells::Near`: who has what, kept beside the tracts |
| Runs in the books one after another, though a run touches one store | `books::run_together` |
| Every project reckoned every day what it needs of everything, to bid for the seventh that is sold today | `project.rs` (`sold`), `Board::weekdays` |
| All that lie behind a finished project moved up, a thousand bytes each | projects in boxes |
| Fifty sums to close in on a return that could not be the least of three | `cost::Hope::earns_or` |
| A large town let its rooms by one hand while the others waited | `towns/src/rooms.rs` |
| A whole road walked to learn whose fields it takes, before a look into the purse | `building/src/links.rs` |
| A new promise held against all that its owner is owed, to see whether it is a second savings book | `books::index::Of::saves` |
| Every stretch of a new lane looked at from end to end, because there is a ferry somewhere | `ways/src/line/search.rs` |
| For each debtor of a bank every street in the region | `Land::houses_of` |
| Whoever wants the living went through the dead, six for each after ten years | `Board::groups_alive`, `projects_alive` |
| Two outlines held against each other side by side before anybody asked whether one lies in the other | `land::shapes::meet` |
| `iso-run` handed each step of a day to the threads and slept until it was done | `World::day` |

## What to change, in this order

**1. Builders' plans** and **2. a town's households:** done or not worth it, see the head of this page (25 December 2026). Why two plans in three stand still is another question, and a larger one than speed.

**3. Let the land grow a seventh each day,** with a week's weather at once. Growing is more than a quarter of `fields`. *Gives:* 2 to 3 seconds of work. Some hours, after `harvests`. Histories move a little, so do it before tuning.

**4. Let what is over leave the lists.** After ten years 28,800 rows for households stand for 4,600, 72,900 for plans for 20,500, and 115,000 for purses for 47,600. Nobody walks through the dead households and plans any more, but the rows are still copied each month, kept each year and written to the disc: 18 MB of a kept year of 164 are the board. After a century it will be ten times that. Promises give their places back (`books::RESTS`); purses, stores and plans could do the same. *Gives:* nothing in 1751, and memory and hitches in a late year. Marks change, because the kept bytes do.

**5. Hearing, posting and the morning with more than one hand.** `building` hears by itself for 1.6 seconds a year: every answer looks up its plan. The nine parts post one after another because they share one board; those that write different pages need not. *Gives:* 2 of the 9 seconds that no thread can help with.

**6. Share what never changes in a copy of the land.** An `Arc` round `Tract::edge`, `Link::line` and `Street::line` writes the same bytes. *Gives:* 0.4 seconds a year, and no hitch of forty thousandths when the month turns.

**Leave alone:** fewer routes (0.4 seconds), costs by the month (3 seconds of work, but nearly evenly shared).

## The beginning

A whole region on eight threads, some 18 seconds. Nothing of it is unseen years; it is this:

| | Seconds | |
|---|---|---|
| Land cut along its streams | 5.6 | mostly one thread: the outlines of the tracts |
| Water ways | 0.4 | |
| Old country drawn | 1.7 | 7 before |
| First day thought out | 7.2 | some forty rounds; 12 before |
| Laid out | 2.7 | 5 before, nearly all of it to learn which ores the old country knew |

Next to go would be the cutting (`land/src/pieces.rs`, `drain.rs`), and the same bill reckoned in each of the forty rounds for things whose price has not moved. A packed copy could bring its ready planets with the region already begun: then there is no wait at all.

**A beginning in a later year** takes much longer, and most of it for one thing. The small region of planet 7 stands after 4 seconds in 1750, after some 18 in 1850 and after 42 in 1950, and 26 of these 42 go to the ways that were laid since: 167 rounds, one after another, in each of which every two neighbouring towns are asked anew which line would have paid (`building/src/since.rs`, `lay_since`). The first day is thought out twice, 11 seconds. Years from there on take 11 seconds in 1850 and 16 to 19 in 1950, against 13 to 15 and 21 to 23 without the cuts, on a computer on which others were at work. The marks are the same.

### What unseen years would give

Since the first day has a plan, none are lived unless `--before` asks for them. Is the country another one if they are? Small regions (`--cut 120,160`) of three planets at the end of 1750, with no year, one and two lived before it:

| | Planet 7 | Planet 3 | Planet 12 |
|---|---|---|---|
| People, thousands | 192, 195, 198 | 376, 383, 388 | 252, 257, 260 |
| Works | 334, 227, 186 | 411, 302, 260 | 319, 232, 213 |
| Lent by banks, thousand pounds | 38, 53, 72 | 51, 75, 63 | 27, 37, 52 |
| Building in hand, thousand pounds | 480, 990, 1,030 | 610, 950, 720 | 580, 750, 760 |
| Without work, of a hundred people | 14, 15, 16 | 17, 13, 14 | 13, 12, 16 |
| A measure of wheat, pounds | 0.6, 1.1, 0.4 | 3.4, 3.8, 1.2 | 2.2, 2.7, 3.9 |
| Seconds until the region stands | 7, 20, 26 | 11, 24, 41 | 9, 23, 28 |

Nobody has built a made road in any of them. So a year or two do not settle the country. They only let it go further down the way it goes anyhow: small works die out (`ROADMAP.md`, row B2), coin is lent for the first time, and prices jump about as they do later. There is nothing in them that a player should wait for.

## The picture

`iso-run view --flight` over the largest town of June 1750, 1600 by 900, best quality, while others used the same computer. Thousandths of a second for a picture, the same flight before and after the cuts in the shadows:

| | In the middle | One in twenty | Worst |
|---|---|---|---|
| What is to be seen | 0.3 | 0.7 | 2.3 |
| Names on the map | 1.2 | 1.4 | 1.7 |
| New land handed to the card | 1.0 | 4.8 | 12 |
| The card told what to draw | 8.6 → **5.7** | 14 → **11** | 18 → **15** |
| Drawn | 13 → **5.9** | 26 → **13** | 38 → **14** |
| All of it | 25 → **15** | 45 → **27** | → **32** |

A third of the 360 pictures take longer than a sixtieth of a second, and two thirds did. The names took 3.8 before. **Shadows** were out of all proportion: the pieces in view have half a million triangles, and eighteen million were drawn into the four sheets of shadow. Two things were drawn in vain. A thing near the eye was put into every sheet that covers it, though each spot of the land asks only the smallest: now a wider sheet leaves out what a smaller one serves. And whatever stands beyond one side of the view, with its shadow going away from that side, darkens nothing one sees (`View::sees_shadow`).

| Largest town, from | Millions of triangles in the shadows | One picture, thousandths of a second |
|---|---|---|
| 900 m | 3.9 → **2.1** | 4.3 → 3.4 |
| 1,500 m, at dusk | 8.9 → **5.1** | 7.2 → 5.3 |
| 2,500 m | 12.0 → **6.0** | 8.1 → 4.8 |
| 9,000 m | 23.3 → **9.3** | 15.7 → 14.0 |
| 40,000 m | 13.9 → **3.9** | 9.9 → 5.6 |

(Single times are off by a half when others use the card; the triangles are exact.) **A picture taken from a standing start flatters:** the land behind the eye is not there yet. After one turn round the place the view from 9,000 m has 25 million triangles in its shadows and takes 19.5.

Whoever changes what goes into a sheet: hold the pictures against each other with a low sun and a flat view (`--tip 12 --hour 16.5 --season 0.5`), all the way round. A sheet ends along the light as well as across it. The first of the two cuts had forgotten that, and five pictures from above did not show it.

What is left could be halved again by a coarser shape: a tree whose shadow is six dots wide is still the tree that is drawn from afar. **Telling the card** takes too long as well: things are sorted by their shape five times for each picture, once for the eye and once for each of the four sheets of shadow (`draw/src/lists.rs`). The four could be kept while the sun and the land stand still, or be sorted side by side. New land that arrives costs a hitch of a hundredth of a second: it is handed over patch by patch, and a large patch is not cut in two.

**A town of 1950** (small region of planet 7, 700,000 people in 8 towns, `--from 1950`), the same flight: 10 in the middle, 49 for one in twenty, 75 at the worst; a third take longer than a sixtieth of a second. The shadows of its pieces are no trouble (4 million triangles from 900 m). What is out of proportion is the **ground**: 14 million triangles in the 280 patches that are there after one turn round the place, 50,000 each, where a town of 1750 has 28,000 to a patch. The slow pictures are those in which it is handed over (16 for one in twenty, 28 at the worst) and drawn (32 and 48). That comes next in the picture, before the coarser trees.

## Slips seen while measuring

Not mended, because mending them changes history or belongs to somebody else.

- **What a square of ground costs hangs on who asks first** (`ways/src/line/mod.rs`, `Case::price`). Asking at the middle of the square would make it one answer, and the search could then skip all it does in vain.
- **An edit to a recipe, made after another edit of the same morning,** may be reckoned with the old recipe until the evening (`cost/src/page.rs`, `is_for`). Read in the code, not tried.
- Looking for lanes stopped the first January for some seconds. It does so no more: those of an old country are laid before the first day.
