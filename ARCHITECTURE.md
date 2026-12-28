# How Isolated State is built

For Stella first, and for anybody who joins. The design pages say what the game is. This
page says how the program is divided, why, and what would be hard to change later.

The program has compiled and lived its days since 22 December 2026, and the shape told here has held: none of
the nine parts depends on another. What each part has agreed with the others stands in `treaties/`.

## The whole in one paragraph

A planet is worked out once, and so is everything that can be made of it. A region is cut
from the planet and lives day by day. **Nine parts decide** (people, works, fields, trade,
building, towns, banks, state, knowing). None of them ever touches another. Each looks at a
**board** on which everybody posted their figures last night, and puts what it wants done on
a **tray**. The world then carries the trays out through **three ledgers**: one for coin,
goods and promises, one for the ground, one for the ways. A **record** keeps the board, month
by month. Everything on the screen, map or graph or card, reads the board or the record.

```
 matter ─┐                      ┌─ people   works   fields ─┐
 facts ──┼─► land ─► the board ─┼─ trade  building  towns ──┼─► trays ─► ledgers
 planet ─┘      ▲   (last night)└─ banks    state  knowing ─┘      goods and coin,
                │                                                  ground, ways
                └──────────────────── every night ◄───────────────────┘
                                          │
                                       record ─► map views, graphs, cards, news
```

## Eight decisions, and what each one buys

**1. The land is a net, and it can get denser.** The planet is millions of points strewn
without pattern. A region is cut from it into pieces of about a square kilometre, called
tracts, that follow streams, ridges and changes of soil. Fields and woods are shares of a
tract. Whatever has walls, rails or a hole is a *site*, with an exact outline and a gate
that roads and railways can end at. When a town grows over dull ground, a tract splits
along the new street or line. It never moves and never joins again, so two histories can
always be laid side by side.
*Costs:* a square knows its neighbours for free, and a tract has to look them up.

**2. Everybody reads last night's board, and few decide on any day.** The first half means
no part has to wait for another, all can work at once, and any one can be taken out. The
second half is what keeps it calm. About one works in 365 makes its large decisions on any
day, drawn afresh each round. Every good meets its buyers in every town on a weekday of
its own, and most buyers come only in some weeks. Whatever is already rising is on the
board too, so five founders do not answer one shortage.

**3. One market for everything.** Goods, hours of work, rooms, ground and loans all meet
their buyers by one rule, in one small file. Sellers say how little they would take, buyers
how much at which price. The cheapest sources are used first, and everybody pays what the
last one needed asks. When there is not enough, the price climbs until somebody goes
without, and the board says how much was wanted in vain. This is the part we are least sure
of, so it stands alone and can be replaced alone.

**4. Fractions may decide, and only whole numbers may change hands.** A baker may reckon with
fractions. The coin and flour that move are whole numbers, so the books balance to the last
grain. Sums that computers round differently are avoided altogether.

**5. Chance is asked for by name.** There is no running stream of random numbers. Whoever
needs luck says who they are, which day it is, and what for. So adding a good that nobody can
make disturbs nobody's luck, and the same game gives the same history.

**6. A game is a planet, a beginning and a list of edits.** Going back, undoing, comparing
two histories and sharing a game by its number all follow from that. The state is kept once
a year to make it quick.

**7. No game engine.** The drawing is ours, on a library (wgpu) that speaks to the graphics
card on Windows, Mac and Linux. We write our own shadows, letters and panels, and nothing
under us changes every few months.

**8. Few to know, true to look at.** What a person has to keep in mind is few: some ten to
twenty towns, with villages and posts between them. What is looked at is a diorama of true
proportions, things 2.5 times life so that they can be read, and larger only as the eye goes
out. The earlier version drew houses 15 times life, and everything on its map was cramped.

## The parts

| Part | Knows | Does not know |
|---|---|---|
| `base` | whole numbers, days, chance, shapes | anything about the game |
| `facts` | what the files in `facts/` say: goods, recipes, ideas, laws, wants | places, prices, dates of a game |
| `matter` | how elements become goods | who has heard of it |
| `planet` | plates, rivers, ice, sky, ores | people |
| `land` | every tract, site, street and bed of ore, and who holds it | what anything costs |
| `ways` | every path, canal and railway; how to find a line | who wants to travel |
| `books` | every coin, load and promise | whether a payment is wise |
| `market` | who asks and who bids today | what is being sold |
| `judging` | what a person carries, a temper and what he has lost, what came of what he began and what he ran short of, and one sum for each question that many ask alike: how likely a loss is, how far a founder's sum can be believed, how much to keep, what a thing will fetch later and what a kept sack is worth, what those would give who go without | who is asking, places, prices; it holds nothing and looks nothing up, and is handed the temper, the memories and all he knows |
| `cost` | how to add up a cost, a bill, a worth | anything of its own; it has no memory |
| `board` | what all can see | how it came about |
| the nine | their own people, works, tracts, shelves, projects, streets, loans, laws, ideas | each other |
| `first_day` | how a country is thought out and takes its place on the evening before its first day: who is asked what, in which rounds | any rule by which somebody decides: each part is asked for its own; and what an evening is, which `world` lends it |
| `world` | the order of a day | economics |
| `record` | every figure and every happening since the first day | why |
| `game` | histories, going back, undo, saving | what is on the screen |
| `kit` | the list of everything that can be drawn, and a bare block for each | the economy |
| `drawn` | how each piece of `kit` looks: houses, works, trains, plants, animals; and the small picture of every good, trade, law and idea | the economy, places, the graphics card |
| `scene` | what stands where on a given day | why it is there |
| `draw`, `ui` | the graphics card; panels, letters, tooltips | what a town is |
| `views`, `screens` | which figure each map and page shows | how the figure came about |
| `sound` | how each sound is put together by rules, and mixing | why a train passes |
| `app` | the window; everything that can be done by command | |

**`cost` says what a thing costs, and `judging` what somebody of this temper, who has been through this, would do about
it.** Neither remembers anything: a family's memory of its losses is kept by `people`, a firm's by `works`, a banker's by
`banks`, all in the one form that stands in `judging`. It stands under the board and not above `cost`, for two
reasons: the line of a family on the board carries its temper, and `cost` itself asks there how likely a loss
is, when goods are let go on trust. So a judgement cannot look at the board, and nobody can judge by what he has not been
told.

**The nine are parts of the program, and not nine kinds of people.** `knowing` holds a system, what is known where and
who hears whom, and decides one thing only, where to bore. `towns` speaks for landlords, for whoever founds a market
and for those who lay streets, and keeps the register of places; nobody in it decides for a town. `state` holds the
law and speaks for councils and the government. What is built is held by five parts today (`land` the houses, `ways` the
lines, `works` the plants, `building` what is half risen and who mends, `state` its halls), each with a measure of
wear of its own. No fault is known that came of it, so it stays so.

## A bench, a shop and a works

The same pair of shoes can be made at a kitchen table, in a shop with a journeyman, or in a mill, and all three stand in one
market. Two parts of the program hold them, so this says where the line runs.

| | A bench at home | A shop of one's own | A works with ground of its own |
|---|---|---|---|
| Held by | `people` (`making.rs`) | `works` holds the shop (`masters.rs`), `people` the family in it (`shop.rs`) | `works` |
| Whose hours | the family's, in weeks in which nobody hires them | the family's first, then hired hands and a boy | hired hands |
| What an hour costs it | what it is worth to them for anything else | the same for their own, a wage for the others | a wage |
| Coin | the family's purse | the shop has a purse of its own, but what is over goes home every week and what is lacking comes from there | its own and its firm's |
| Stuff that was paid for | none but what stands in every house | benches, an oven, hired rooms: of no use for anything else | a plant |
| A week without yarn | they do something else | the same, and the hands are sent home | hands and overseers are paid all the same, for some weeks |
| Ends | when it has brought nothing for some months; next month it is another bench | when the same hours and the coin in its benches would have brought more elsewhere for a year, or when nobody comes after the master | when runs have not paid for a long time |

**The rule is one**: a family gives its hours to whatever brings most for them, and reckons them at what they would bring elsewhere.
A shop has beside a bench an outfit with which an hour does more, a trade that was learnt, hands who can be hired, a name on
which hides are had on trust, and a door behind which something lies on every market day. What a bench has beside a shop is that nothing was paid for it.
A works begins where so many are at work that whoever owns it cannot sit among them (`works::SEEN_FROM`, twenty hands). Between the two there is no
step: the better a master lives, the more an hour of rest is worth to him beside a journeyman's wage, so he hires one more and
is at the bench an hour less.

No good and no trade is named for any of it. The facts say what can be made at home and what asks for a plant, and `matter` adds one rule: whatever hands
make at home a master can have made by hired hands, with the same stuff and in the same hours (`spine/number.rs`, `with_hired_hands`). So a joiner's
bench stands in a kitchen or in a shop, and who has the work is decided by what an hour costs in each.

## A day

1. **Morning.** Wages, rents and interest that fall due are paid, in a known order when a
   purse cannot pay them all. Milk spoils. The player's edits for today are made.
2. **Everybody acts,** all at once, on last night's board.
3. **It is carried out,** in an order shuffled afresh each day. Then today's markets meet.
4. **Everybody hears** what came of it.
5. **Night.** Each posts its figures. On the last day of a month every purse and every good
   is checked, and the world stops there if anything does not add up.

## What would be hardest to change later

1. **Last night's board.** Every part is written to look, act and hear. If something ever had
   to be settled among several parts within one day, it would not fit.
2. **Whole numbers in the books.** Everything that moves goes through them.
3. **Tracts as the smallest piece of farmland.** Their size can change. That there are pieces
   with shares in them could not, without rewriting `fields` and `land`.

What should be *easy* to change: how prices come about (`market`), any one of the nine parts,
any list in `facts/`, any map view, all of the drawing.

## Where new things go

| What may come | Where |
|---|---|
| A good, material, recipe, machine, idea, law | an entry in `facts/`, a name in `words/` |
| A kind of building and its look | an entry in `facts/builds/`, a piece in `kit`, its drawing in `drawn` |
| The small picture of a good, a trade, a law or an idea | a line in `crates/drawn/pictures.toml` |
| A kind of way | an entry in `facts/ways.toml` |
| Another way of dividing people | `people`, and one field on its page of the board |
| Another way for prices to be found | `market` |
| A question that several kinds of people ask alike | one sum in `judging`; the memory it needs is another row of `judging::Lived` |
| Something else that people tell one another of what they went through | the memory is that row; `knowing::telling` passes it on, and whoever judges by it asks `Board::first_short`, `first_lost` or `hopes` before he weighs his own |
| Another service of banks | one more kind of promise in `books`, one rule in `banks` |
| A map view or graph | one line in `views` |
| Regions of any shape | nothing: a region is an outline |
| Two regions with a sea between | a second `World`, and settlers called from one to the other |
| The family game | a tenth part, whose families hold and owe like anybody else |
| Politics with a seat | `state`: who gains by each law is reckoned already |
| Kinds that descend from one another | `fields`, with the old lands the planet already remembers |
| Other physics | `matter`: nothing above it assumes Earth |
| Years after 2050, other languages | nothing assumes an end; every word is in `words/` |
