# Treaties: What everybody keeps to

Whoever writes any part reads this first: the order of a day, ids, of which day a figure is, how the facts are read, where matter goes, and what a save is (`world`, `books`, `board`, `facts`, `matter`).

## The day, ids and orders

| Matter | Settled |
|---|---|
| **Who paid me, and why** (5) | `Done::received`: coin by purse, payer and reason. `people` tells dividends, relief, pensions and gifts apart by it, and guesses nothing. Whoever pays hears of a promise by `Done::kept` when it fell due and by `Done::ended` when somebody ended it: the last wages of whoever has left stand only there |
| **Edits that belong to no part** (8) | `world` carries out `Shape`, `LayOre`, `TakeOre`, `Forbid`, `Recipe`, `Given`, `OneCoin` and `GiveCoin` itself: they change a ledger, the facts or the givens. Every other edit is shown to all parts, and nobody stops at the first who says yes. An edit nobody could make is told as such |
| **The order of acts** (11) | Shuffled by asker each day. What one asker puts on the tray is carried out in the order it was put there. All acts come before that day's markets |
| **A week of hired work** (18) | Six days |
| **Ids that lead nowhere** (28) | A ledger answers `Refused`. No id from a part may stop the program |
| **Closed by the player** (43) | Stays closed until the player opens it. Nobody buys or reopens it |
| **What the dead leave** (81) | Each part hands on what its own people leave on the day it happens. Whatever is left, and whatever comes to them later, goes the way of *What is over* (`TREATIES.md`): coin, goods and promises once a week, ground, houses and ways on the day on which his books are closed, and what comes to him later once a month (`world/over.rs`) |

## Figures

| Matter | Settled |
|---|---|
| **Figures on the board** (19) | In what time a figure is so much says its type (`ByDay`, `ByWeek`, `ByMonth`, `ByYear`, "So much in so long a time" in `TREATIES.md`). What is by the month is what passed in the last month, gliding. `GroupLine::rooms` counts all rooms of the group. `TownLine::people` are those in the town itself. `CouncilLine` shares run from 0 to 1. `LivingLine::schooled` is the share of grown people who can read |
| **Of which day a figure is** (133) | A figure on a day is that of the month the day lies in, on card, tooltip, line, map and page alike (`Record::value`, `told_on`). Of years whose months are gone it is that of the year, until the month has been lived again. `game::Earlier` says what the day on show is told from, and `past` sees to it: at once the kept state after the day, with what the record has put back into its board and its ways (`Record::sight_of`), and when somebody rests there the month itself, lived again out of the kept year before it. Whoever adds a figure to the board that a screen shows, and to the record, puts it back in `record/src/then.rs`, or writes it into `NOT_PUT_BACK` there with the reason: the smoke test on earlier days holds every other figure of the record against the region on show |

## Facts, matter and saves

| Matter | Settled |
|---|---|
| **A fact that is missing** (22) | The loader stops only for what cannot be read. Where an entry names something nobody has written, the smallest piece that needs it goes: a kind of way loses that crossing and keeps the rest, a part of a build loses that way of making it, a want loses that good. An entry goes whole only when nothing is left that can do its work: a recipe without one of the things it takes, a part with no way left. All of it is listed in the report with what it lacks |
| **The page of rules** (24) | `world::all_givens` gathers the lists of every crate that has one: `planet`, `matter`, `land`, `ways`, `market`, `cost`, the nine, `world`, and `scene` |
| **What wears out** (51) | Whoever uses something up books it with `Why::UsedUp`, and the world adds what it leaves: scrap, old cloth, waste paper, by `left_of` in the facts and by how such things are made at the time (`Board::leaves`). Houses pulled down and ways taken up leave theirs to whoever did it. No part has to know. What lies in houses, barns and halls is offered by the world on the market day of such stuff; works and firms sell their own |
| **Whose recipe** (54) | `works`, `people`, `fields` and `state` each have a `could_run`, which is the rule they go by. A recipe for which all of them say no is a fault in the facts: `iso-run matter --who` |
| **A save of another form** (77) | Whoever changes what `World::keep_year` writes raises `world::FORM`. `Shelf::games` then says of older games that their years cannot be read (`Fits::Again`), and `Shelf::again` begins a new game with the same edits. Whether the facts of a game can still be read is tried and needs no number: where they cannot, the same region can be begun again without the edits (`Fits::Anew`). Nothing of an older save is ever deleted: years that cannot be read are put aside in the game's folder |
| **Where a number comes from** (164) | Recipes and builds carry the mark and the note of whoever wrote them (`Catalogue::told`), for the pages alone. No rule reads them |
| **Matter stays** (281) | Whoever books a run (`BookAct::Run`) says in `rest` where that goes which does not come out again (`books::Rest`): *as its reason says* (eaten: to the fields and the air; burnt: smoke and ash; worn out or broken: onto the rubbish; left over: beside the bench), in hand until something is ready, out of what was in hand, into walls, in the place of something worn, taken out whole, or struck into coin. `world/weighed.rs` weighs all of it and nobody else writes a heap (`Land::heaps`). Whoever takes something down, or gives it up, puts `GroundAct::Pile` on the tray with everything it was built of and how sound each part was; houses, public buildings and ways the world piles up by itself. A heap is laid out as beds (`Lode::heap`), one for each ore that lies only in heaps (`Ore::old`, written by `matter/makeup.rs`), and `works`, `people` and `cost` treat them like any bed: for each good a town has one place at a bed and one at a heap (`commons`). What there is little of makes nothing cheap: `cost` counts a heap only where it would last a year. What everything is made of by those who know what is known today stands at `Board::stuffs`, where the matter is at `Board::matter` |

## Binding here, and written elsewhere

* *What owners get* (3), `money-and-banks.md`: whoever pays owners does it in one way.
* *What an hour of a trade costs* (29), `prices-and-trust.md`: one answer for everybody who asks for a wage.
* *Knowing, taking up, using* (100), `state-and-schools.md`: whoever uses anything new takes it up by one rule.
* *Which price to go by* (104), `prices-and-trust.md`: whoever reads a price on the board.
* *The first evening* (115), `first-day.md`: whoever adds somebody who keeps hands gives him an `engage`.
* *The year of work* (125), `people-and-homes.md`: one answer for the hours of a year.
* *How large a piece of news is* (134), `screens-and-picture.md`: whoever tells of something says how many it touches.
* *One person, one temper* (179), `people-and-homes.md`: nobody draws a temper a second time.
* *What is told from town to town* (184), `state-and-schools.md`: nobody reads the lines of another town on the board.
* *What one believes before one has lived through it* (219), `state-and-schools.md`: how often a thing runs short and how much is lost.
* *Coin that is over goes to a bank* (284), `money-and-banks.md`: whoever asks what somebody has asks `Books::can_pay`.

For the reasons behind the oldest of these, those numbered up to 44: `comparison/economy.md`, `people-and-towns.md`, `ground-and-ways.md`, `archive/comparison/matter.md` and `archive/walks/*.md`, all of 22 December 2026. What they say of files and lines is of that day.
