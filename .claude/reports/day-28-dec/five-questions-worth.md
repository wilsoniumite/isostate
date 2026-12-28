# What is it worth to me?

Read on 28 December 2026 in D:/WS/isostate-work/merge, branch merge-1 at 5981e88ea. Nothing was built and nothing was run: every effect named here is read from the code or worked out on paper, and none is measured. All paths are under `crates/` there. Lines were opened by me.

## The answer in short

1. **The shared sums exist and are good.** What it costs me to have a thing (`cost::to_have`, 53 calls outside `cost`), what an hour costs (`cost::wage`, 66 calls, and `cost::hiring::names` for whoever bids), what a heap is worth (`cost::if_kept`), what it will fetch later (`judging::Ahead`), what those would give who go without (`judging::would_pay`), and present value (`cost::Hope`). The faults sit where somebody reads the figures of the board himself, or hands the right sum the wrong figure.
2. **One line of the board is combined by hand 88 times in 28 orders in 13 crates of the economy** (66 times in 24 orders in the nine parts and the first day alone; 115 in 29 orders with the tools of `app` and `record`). Last night it was 75 in 24 orders. Those 28 orders ask only five questions. Some 15 further places mix two figures with a match, a mean or a maximum.
3. **The commonest order is still the worst one: `price`, else `slow`** (14 places in the economy), which is the last mark of the last market. Treaty 104 says it is for seeing that a thing is sold, or for what is decided for one day.
4. **Nearly all the harm comes from four confusions**, and each of them could be made impossible to write:
   * an *offer* taken for a *price* (what somebody would give, for what was paid), and that offer may be a merchant's or one's own;
   * *one market* taken for *a month or thirty years*;
   * a rate *in coin* set beside a patience *in what coin buys*;
   * *what it costs* multiplied by a number and called *what it is worth to me*.
5. **Hours, rooms and goods have been mended in part; houses, ground and loans hardly at all.** A house has seven values, a hectare five, a loan ten readings.

## The orders, by what somebody wants the price for

Words in the column "is it meant": *shared* calls a common function; *same again* gives the same answer in other words; *reason* differs for a reason; *accident* differs without one; *wrong* is plainly wrong today.

### A. What would I have to give for one today?

| Who | Where | Order | Is it meant? |
|---|---|---|---|
| Families at every stall | people/shelf.rs:441, :973 `price_of` | price, else next | same again: people/journeys.rs:85, people/studies.rs:116, state/relief.rs:195, building/traffic.rs:263 (pipes and wires), trade/gaps.rs:317. This is the right order for the question |
| Families, where nobody has any | people/shelf.rs:978 `costs_here` | price, next, slow | same again: people/near.rs:31 (rooms), building/company.rs:263 (loans), trade/purses.rs:217 (services) |
| Farms: how much feed to keep | fields/feed.rs:50 | price, slow | accident: with nobody selling today and one standing there unsold it goes by three years |
| Carriers' feed | trade/carrier.rs:625-654 | price, next, slow, `to_have`; then up to half as much again when the manger is empty (:654) | accident. Hay and oats have the price of the day, so the price is mostly the last bid of whoever lacked them, himself among them. The end is `saves`, so it does not run for ever |
| Works, what a run brings this week | works/sums.rs:57 `fetched` | price, else `turned_away` | accident. The highest offers stand in for a price. Treaty 142 says the middle between those and what it costs |
| Merchants, on what they send | trade/sack.rs:398 | price, going, slow | same again as A, only for counting |

### B. What does it cost, for a bill, a plan, a year?

| Who | Where | Order | Is it meant? |
|---|---|---|---|
| Everybody who asks `cost` | cost/town.rs:100, :303, :589 `had`; cost/lib.rs:238 | the month's price if any was sold last week; a crumb gives way to sending for it; else made, fetched, dug next door, or lately | shared |
| Builders and menders | building/prices.rs:21 `good`, 12 calls | going, slow, price, `to_have` | accident. It leaves out the rule for crumbs (treaty 286, 1) and never sends to another town as long as anybody ever sold one here. The bill of a house is drawn up by `cost` and its purse is planned by this |
| Halls | state/hall.rs:182 | going, price, slow, own cost; never another town | accident, the same two |
| Whoever puts up a cabin | people/roofs.rs:221 | going, price, else nothing | reason: what no shop has he does without |
| Founders, the parts of a whole | works/demand.rs:331 | going if sold last week, price, next, `to_have` | same again: cost/page.rs:133 |
| Founders at first sight, gaps, follies | works/found.rs:323, :464; works/folly.rs:34 | going if sold last week | same again: `cost`'s own `price` (cost/town.rs:98) |
| Farmland along a new way | cost/along.rs:58 | going, slow, price | same again as builders' first three |
| An owner who could buy what he makes for himself | works/year.rs:227 `bought_cheaper` | the last mark | **wrong**: a yearly decision by one market |
| Everything sold in a town, for the news | world/wares.rs:399 | a month's amount times price, else slow | **wrong**: see fault 9 |

`going` is empty only where nothing was sold for a month, and then `price` is empty too. So going-price, going-slow, going-price-slow and going-slow-price are 14 places (22 with the tools) with one answer and its fallback, written in four ways.

### C. What does it usually cost, so that I can say whether today is dear?

`long`, else `slow`: people/stores.rs:114 and :143, works/stores.rs:103, fields/feed.rs:40 and :51, trade/stores.rs:71, building/prices.rs:28, knowing/telling.rs:81. Eight places in six crates, all *same again*. `slow`, else the last: towns/homes.rs:286, towns/ground.rs:238, people/own.rs:216 (what a family eats of its own), *same again* for "over some years". One odd one: people/sickness.rs:238 tells people that bread is dear by `told` beside `slow`, while families judge it by `long` (*accident*, words only).

### D. What will it go for at the next market?

`market::Habit::expects` over `WareLine::seen()`: people/making.rs:799, people/working.rs:216, works/sums.rs:36, works/market_day.rs:192, trade/sack.rs:205, building/buying.rs:74, building/project.rs:551, towns/rooms.rs:247, fields/prices.rs:113. *Shared*. fields/prices.rs:43 takes the root of that and of the last market for what is felled or driven this week, with the reason beside it (*reason*).

### E. What would those give who go without?

`judging::would_pay` is asked by all makers, but three different figures go in as "the most that was offered":

| Who | Where | The offers | Is it meant? |
|---|---|---|---|
| Farmers | fields/prices.rs:123 | `users_offer`: users alone | shared, and the mended one |
| Merchants, what a load is worth | trade/mouths.rs:84, :88 | `use_offer`: users and whoever sows | shared |
| Merchants, what it goes for | trade/common.rs:453 | `turned_away`, everybody; capped by `fetches` | shared, safe by the cap |
| Founders | works/demand.rs:264; works/found.rs:324, :465 | `turned_away`, everybody | **accident**: merchants' hopes and farmers' own bids for beasts and seed count as buyers' wishes, with no cap |
| Hands at home | people/making.rs:482 | the same | accident, the same |
| A works with an empty shelf | works/market_day.rs:216 | up to `turned_away` | accident, the same |
| A bench, up to where it goes | people/making.rs:815 | `turned_away`, else next | accident, the same |
| Who is called to be a teacher | people/working.rs:267 | `turned_away`, else price | accident: he comes for what the keenest tenth offered |
| Whoever looks for ore | knowing/search.rs:85, :90 | the highest `turned_away` of any town, before any price that was paid | **wrong**, known (open/land.md) |
| Promoters of pipes and wires | building/traffic.rs:244 | the higher of `turned_away` and one and a half times the price elsewhere, for all who lack it | **wrong**, half known (open/prices.md) |
| Landlords in a new town | towns/streets.rs:194 | `turned_away` as the rent of every room | accident |
| Attorneys who would be bankers | banks/found.rs:121 | going, price, slow, `turned_away` | accident |

### F. What will it fetch in a year, or for thirty?

| Who | Where | How | Is it meant? |
|---|---|---|---|
| Farmers: a crop in a year, a wood or orchard from then on | fields/choose.rs:425-430 | `Ahead::in_years`, `from_then_on` | shared |
| Stores of families, works, merchants | people/stores.rs:271, works/sums.rs:43, trade/stores.rs:49, trade/sack.rs:272 | `Ahead::in_years` | shared |
| **Founders of a works, for thirty years** | works/demand.rs:259 | `expects` over going, slow and last year; `long` is not asked | **accident**, and I think the dearest one. See below |
| An owner at his yearly look | works/sums.rs:360 `brings` against `sum.gross` at `to_have` | what comes in by a mixture with three years, what goes out by this month | **wrong**: two eyes in one sum. The weekly look was mended for just this (comment at sums.rs:362) |
| Seed | fields/seed.rs:184 | slow, capped by `as_used` | accident: `Ahead::in_years(1)` with the same cap would say it |
| Beasts to breed from | fields/breed.rs:63-74 | own sum: how far the price falls when all breed | reason |
| Valleys for a dam | works/water.rs:107 | price, else slow | accident, only the first guess |

*What the founder's reading does.* For made goods his weights are 0.58 for these weeks and 0.42 for three years (`BY_LAST`, `BY_SLOW`, market/lib.rs). If a price stands at four times what it always was and three years have moved to 1.6 times, he reckons with 2.7 times for thirty years. By the sum that farmers use for a wood, the same eyes at a patience of 0.10 come to 1.2 times. The other half of the sum has to change with it: what goes into the mill is taken at this month's price as well (`cost::run`), so whoever mends only the price of the product stops every founding in a time in which all prices have risen. The question "for when" belongs into both.

### G. What is what I have worth?

A heap that keeps: `cost::if_kept`, asked by families (people/stores.rs:275), benches (people/making.rs:805), works (works/sums.rs:49), firms that sell out (works/ending.rs:107), merchants (trade/sack.rs:277), carriers (trade/carrier.rs:699), worn things (world/leavings.rs:137), and `Ahead::to_keep` by farms with a count of their own (fields/prices.rs:134). *Shared, done today.*

Goods as something to hold on to or to borrow on has six answers:

| Who | Where | How | Is it meant? |
|---|---|---|---|
| Works, before those who sell to it | works/trust.rs:52 | least of own cost, own ask, `cost::fetches`; no more than a year's sales | reason |
| The same works, before a bank | works/market_day.rs:494 | everything at `usual`, times 0.6 | accident: another worth for the same shelf |
| The bank | banks/worth.rs:38, :67 | the lower of last mark and three years, by kind of good 0.47 to 0.73 of it, no more than the town takes | reason for the caution, accident for the last mark: one crumb for a penny makes a full barn worth pennies |
| Farms | fields/owners.rs:225 | own expected price times a bare 0.6 | same again as `judging::IN_A_HURRY`, by hand |
| Families | people/stores.rs:191 | today's price, 0.6 in `judging` | shared in the end |
| Merchants | trade/house.rs:304 | what he paid, or what it fetches if less, not under a tenth | reason: his books |

### H. What would a thing fetch that nobody has sold yet?

works/demand.rs (`wholes`, `goes_into`, `fire_curve`, `power_wholes`) asks each user what the best other way costs him. That is the true answer. Beside it stand knowing/search.rs:121 (the cheapest heat of each town), knowing/search.rs:152 (0.15 of what is made of it), fields/prices.rs:55 (the mean paid for the same want), building/traffic.rs:244 (one and a half times elsewhere), trade/looking.rs:272 (cost and two margins), towns/streets.rs:195 (cost and a tenth). *Accident*, but each is small, and they ask from different places: `knowing` and `fields` cannot call `works`.

### I. Hours

| Who | Where | How | Is it meant? |
|---|---|---|---|
| Everybody who adds up a cost | `cost::wage` | treaty 29 | shared |
| Works, builders, menders, carriers, banks, halls, houses | `cost::hiring::comes_for`, `names` | begins with what hands come for, ends at what an hour is worth | shared |
| **Works, when wages are talked over** | works/month.rs:136 | half of the way to the last mark, for a year | **wrong** |
| What people think a trade pays | people/working.rs:352 | mean of last mark and three years | accident, against treaty 29. Children choose a trade by it (`pay`, :393) |
| Farms | fields/week.rs:837-895 | what each field, herd and rick brings for an hour | reason, and a model of an own worth |
| Yards of farms | fields/yards.rs:213 | wage times what the catch leaves, no more than twice the main trade's | reason |
| Lawyers, counting houses, shop service | works/firm.rs:33, banks/till.rs:569, state/deeds.rs:49, trade/purses.rs:217, trade/sack.rs:78 | price-slow-manager; price-slow-clerk; price-slow-manager; price-next-slow-labourer; price-labourer | accident: five orders for one hour behind a desk |

### J. Rooms and houses

A month's rent of the usual room, by eight readings: near.rs:31 price-next-slow; `cost::room_comes_for` slow-price; `cost::a_room` going, else that; towns/today.rs:262 half month and half three years; banks/worth.rs:159 slow-price; state/sums.rs:276, :279 price-slow; cost/ground.rs:235 going-price-slow; building/ground.rs:505 price-slow. Two have their reason written beside them: the landlord who builds (half and half, so that one dear month starts no building) and whoever hires a room for a shop.

**The bid of a family for a room** (people/rooms.rs:101, :134-150) is up to twice what the last one was let for, as far as half its income goes. It never asks what a room of its own would cost it, though people/roofs.rs:206 `a_room` says so. *Wrong*, found by root-new-towns.md, still so here.

A house:

| Who | Where | What one is worth |
|---|---|---|
| A landlord who sells | towns/sale.rs:126-131 | rent less upkeep, chance of its being let, 60 years at his patience (ten years' rent at 0.10) |
| A family that buys | people/roofs.rs:479 | the same turned round, at his patience and the loan's rate |
| A family put out for debt | people/roofs.rs:600 | whole rent, no upkeep, 60 years at what a safe loan costs (nineteen years' rent where a bank lends at 0.05) |
| Whoever lays a way through it | cost/ground.rs:225-257 | walls as worn, or rent less upkeep for the years left, whichever is more; its ground; a quarter on top |
| How that coin is shared out | building/ground.rs:502 | rent over 0.10, new and old alike |
| A bank | banks/worth.rs:371-388 | three quarters of the rent, years left, at 0.037 |
| A landlord who thinks of pulling it down | towns/streets.rs:419 | rent, warmth, shops and ground, years left, at the usual rate |

The first two and the last are one sum with each one's own patience. The third is *wrong*, the fifth *accident*, the bank has a source for its rate (*reason*), and none of the seven agrees on the rent.

### K. Ground

| Who | Where | A hectare let for 1 pound is worth |
|---|---|---|
| Farmers and lords who sell to one another | fields/estates.rs:238 | 22 pounds at first, then what the last sales say; the rent is that of three years |
| Whoever buys it | people/stakes.rs:136 | what he asks for waiting times 0.45: 22 at 0.10 |
| A bank | banks/worth.rs:301, :323 | 26, times the part that is in use and for which there are hands |
| **Whoever builds a way, a works or a house over it** | cost/ground.rs:208 `field` | 10, and a quarter on top (a tenth if a court makes him) |
| Whoever lays a street | towns/streets.rs:137, :579 | 1 over the mean of patience and the loan |

*Wrong*: the same field in the same month is worth 12.5 to a railway and 22 to a neighbour. And two readings of the rent itself stand 380 lines apart in one file: cost/town.rs:199 going-price-slow, and cost/town.rs:584 price-slow for another town (*accident*).

### L. Loans

Treaty 209: only a loan is written in coin, and whoever sets it beside a patience takes the rise of all prices off (`cost::in_coin`, `cost::dearer`).

| Who | Where | Reads | Takes it off? |
|---|---|---|---|
| Banks | banks/lend.rs:234, :297 | own sum | yes, shared |
| Neighbours who lend | people/lends.rs:50 | own patience | yes |
| Lines, building sites | building/company.rs:263, promote.rs:424, project.rs:341-347, :553 | last agreed, or banks' asks, or `lends_at` | yes |
| The government's own debt | state/treasury.rs:250, :314 | 0.05 | yes |
| **Landlords who build, and all ground** | towns/today.rs:248-258, streets.rs:264-272 | three years' price of a safe loan | **no** |
| **Attorneys who would be bankers** | banks/found.rs:119-134 | going-price-slow-`turned_away` | **no** |
| Works on their stock | works/market_day.rs:488, :501 | last mark, else half its patience | no |
| Merchants, farms, hungry families | trade/purses.rs:230, :242; fields/sell.rs:259; people/roofs.rs:569 | own patience times a number | no |
| House buyers | people/roofs.rs:544, :477 | `lends_at`, mixed with own patience | no |
| A state that buys a firm | state/firms.rs:75 | last mark, else 0.05 without the rise | no, though the treasury of the same crate does |

### M. What it is worth in my own use

These differ because they are different people, and most say so: what a run leaves over (works/market_day.rs:344, :353), what a machine saves (works/machine.rs:297), what a cart or a horse saves (trade/carrier.rs, `saves`), what a team saves beside the next best way (fields/tools.rs:299), what a ewe leaves (fields/breed.rs), what a clerk brings a bank (banks/till.rs:547), what lies in the chest of a hall, what a want is worth to a family. *Reason.*

Two do not ask at all: fields/week.rs:733 `asks_for` and fields/dairy.rs:116 give a third more than what a thing costs to have. *Wrong*, known since the night and still so.

## Plainly wrong today, and what comes of it

1. **One dear hour raises the wages of a whole works** (works/month.rs:136-143). Once a quarter each job goes half of the way to what the last market paid. `cost::a_whole_hand` was written because a fitter's odd hour had gone for 91 pounds. A works that talks over wages in such a week writes some 45 pounds an hour into the contracts of its fitters, and that stands until the next talk, a quarter later, or for as long as nobody else is hired in that trade. And where nobody was hired in that trade last week there is no price, the job is passed over, and an overseer in a small town is not asked to stay: his year runs out. It should ask `cost::hiring::comes_for`.
2. **A family's bid for a room has no end but its income** (people/rooms.rs:134). In Swallowheath a lane room went to 329 pounds a month and people starved (root-new-towns.md, measured there).
3. **A lender who takes houses for a debt loses about half of it** (people/roofs.rs:600), where a bank lends at five in a hundred. They are handed over at nineteen years' whole rent, sold at ten years' rent less upkeep, and the rest of the debt is struck out. A neighbour or a seller who lent on a row of houses is the loser.
4. **A field under a railway is paid at a little over half of what a neighbour would give** (cost/ground.rs:208 beside fields/estates.rs:238). Farmers and lords lose by every line, works and street; and lines look cheaper through farmland than they are.
5. **An attorney opens a bank because prices rise** (banks/found.rs:124-134). He counts interest in coin and what savers ask in what coin buys. Of safe loans a bank owns a tenth, so each one in a hundred by which prices rise in a year adds ten in a hundred to what his partners seem to earn. In years of rising prices he founds a house that does not pay.
6. **A works lets its own spinning go cold because one bale was cheap last week** (works/year.rs:227), once a year and for good, by the last mark.
7. **In a year of rising prices works look poorer than they are, and in a falling one richer** (works/sums.rs:360 with year.rs:87, :141, :466 and stores.rs:35). They are not lit again, not mended, and keep less.
8. **Whoever looks for ore goes by the maddest bid of any town**, and where there is none by what `knowing` saw last (knowing/seen.rs:58): that is not a mean but the price of whichever town had its turn last this month, or its reckoned cost if nobody sells any there. So the whole country bores for a crumb, or gives up because the last town on the round has the ore at its door.
9. **A crumb silences the news.** All that was sold in a month is multiplied by the last mark (world/wares.rs:399), and a price that runs away is told only if the good is large enough beside that sum (:494). One good at a hundred times its price, and dear bread in the same town is no news. The turnover by which towns hear of one another has the same slip (knowing/seen.rs:59).
10. **Farms raise their own bid by a third over the last price, week after week, for what they do not grow** (fields/week.rs:733, dairy.rs:116). Coal and peat have the price of the day, so where little is offered it climbs until the coin is gone.

I am sure of what the code does in all ten. How often it happens I do not know but for the second.

## One answer

Five questions on the line of the board, with no town and no mind in them, in `board`; the figures themselves become private.

```rust
// board: what the line itself can say. Each kind of answer is a type of its own.
pub struct Paid(Price);      // somebody paid it
pub struct Asked(Price);     // it stands there for that
pub struct Offered(Price);   // somebody would have given it
pub enum Of { Users, All }   // without, or with, those who would sell it again or sow it
pub enum Today { Paid(Paid), Asked(Asked) }

impl WareLine {
    pub fn today(&self) -> Option<Today>;            // price, else next
    pub fn goes_for(&self) -> Option<Paid>;          // the month, by what was sold
    pub fn for_years(&self) -> Option<Paid>;         // long, else slow
    pub fn seen(&self) -> Seen;                      // for Habit and Ahead alone
    pub fn in_vain(&self, of: Of) -> Option<Offered>;
    pub fn brought_in(&self) -> f64;                 // pounds of the month, never amount times price
    pub fn figures(&self) -> Figures;                // for tools and pages: all of them, to be shown
}

// judging: as today, but it takes an offer and a price and nothing else
pub fn would_pay(most: Option<Offered>, was: Option<Paid>) -> Option<Would>;   // pounds, and the part who buy

// cost: the same with a town, a mind and a time. The first and the two for hours are there already.
pub fn to_have(look: &Look, town: TownId, good: GoodId) -> Option<f64>;
pub enum When { Now, InYears(f64), FromThenOn }
pub fn brings(look: &Look, eyes: &Eyes, good: GoodId, own_cost: Option<f64>, when: When) -> Option<Would>;
pub struct Eyes<'a> { pub from: TownId, pub town: TownId, pub lives: LivesOn, pub mind: &'a Habit }
pub fn wage(look: &Look, town: TownId, trade: TradeId) -> f64;
pub fn comes_for(look: &Look, town: TownId, trade: TradeId) -> f64;
pub fn room(look: &Look, town: TownId, kind: RoomKind) -> Option<f64>;          // pounds a month
pub fn loan(look: &Look, town: TownId, kind: LoanKind) -> InCoin;
pub fn rents_worth(look: &Look, a_year: f64, years: f64, wait: f64, asks: Real) -> f64;  // a house, a field, a works
```

`Eyes` says from where he looks, so what he hears of another town comes in by itself (`ware_heard`). A house and a field differ only in what comes in a year and for how long, and each brings his own patience; so `rents_worth` is `Hope` with a name, and what has to be made one is the rent, the upkeep and the years, not the patience.

Step one changes no history: each of the 88 places gets the name that has its order, and the odd ones a name that says so. Step two brings the odd ones over one at a time, each with lives, faults 1, 5, 6, 9 and 10 first since they are small. The founder's thirty years (F) come last and by themselves: both halves of the sum have to move.

## Who should go on answering for himself

* **A family**: what a thing is worth beside all else it lives on. That is its purse and its wants, and one set of wants for all was tried once and starved people.
* **A works, a carrier, a farm, a bank, a hall**: what one more is worth in their use (M). They hand that in as a worth. They do not hand in how it is bid for.
* **A bank**: how much less than its worth it lends on. It has sources, and a lender ought to be warier than an owner. It should take the worth from the same sum.
* **Beasts to breed from**: the price falls because the herds grow, and only the farm knows how fast.
* **`trade::mouths`**: what a load can bring at the end of the road. It is a sum over all towns, and it writes `worth` and `fetches`; others may read it.
* **Merchants' goods in their books** at what they gave.
* **A cabin** counts what no shop has at nothing, since it does without.

## How to shut these faults out

* **Types.** `Offered` cannot be added into a bill and `Paid` cannot be handed to `would_pay` as an offer: faults 8 and most of E do not compile. `Real` and `InCoin` for rates: `Hope::patience` is `Real`, a line of loans gives `InCoin`, and only `look` turns one into the other: fault 5 and all of L. A bid takes `Usual` and `Worth`, and there is no way to make a `Worth` out of a `Paid`: fault 10 and the room.
* **Private figures.** With the fields of `WareLine` closed, nobody outside `board` can write a chain. No test has to look for one.
* **Four tests on a made-up board, without living a day.** (a) *Echo*: raise my own bid of last week tenfold and ask again; no answer may move. (b) *Crumb*: sell a hundredth of one at a hundred times the price at the last market; nothing that is decided for longer than a week may move by more than a hundredth. (c) *Scale*: double all prices, wages and coin; every worth doubles, every rate stays. (d) *Two sides of a bargain*: what a house or a field is worth to who sells, buys, lends on it, takes it for a debt and lays a road over it, at one patience, lies within a tenth but for what is written beside it.

## Last night's findings and the twelve steps

* read-parts, *price-by-purpose*, and board-doors, part 3: **not done**, still right, and the matter has grown from 75 to 88. The types above go a step further than its handful of names: names alone would not have stopped an offer from being read as a price.
* read-same, *small-doors-on-the-board*, and board-doors, part 2: not done. The lookup of a line stands in eight places (works/sums.rs:19, trade/common.rs:424, banks/worth.rs:32, building/prices.rs:9, fields/prices.rs:20, cost/town.rs:90, state/lib.rs:173, knowing/lib.rs:100).
* same_decision, family 3 (what a missing thing is worth): done for founders, farmers and merchants as to *how many* would buy; open as to *whose* offers.
* read-same, *one-rule-for-bidding-up*, and read-parts, *one-employer*: done for hours (`cost::hiring`, `cost::roll`), but for works/month.rs:136 and people/working.rs:352. Not done for goods, rooms and loans.
* *what-a-lender-gives*, *ask-the-lender*, *one-temper*: not done (works/given.rs:172, building/given.rs:32-34; trade/rivals.rs:50, fields/prices.rs:34, building/begin.rs:330).
* read-same's faults on knowing/search.rs and building/traffic.rs, and the two unlike numbers for haggling (works/given.rs:63 and building/given.rs:78): still so.
* The heap that is worth keeping, last year's price by its crumb, breeding beasts: done today, and I found no place that goes round them.
* piece/reckoning (branch, not in this copy) gives made goods one memory in place of four figures. It is a change *behind* these questions, and would be one place instead of 88.
* The twelve steps: none asks this question. Of step 1 the ring roads are gone and the two small tools stand in `judging` (`Answered`, `parts_for`, `how_many_fail`); people/stands.rs and trade/shops.rs are still in the economy. Of step 2 the second survey (building/promote.rs:197) and the parish's lane (building/parish.rs:57) still stand. Sellers still go by what they know of each buyer (cost/trust.rs:112), so step 5 is open. No crates/trade/src/signs.rs, so step 6 is open. I did not check the others.

## Counts

* Today: 88 chains in 28 orders in 13 crates; some 15 places that mix figures by hand; some 70 small helper functions outside `cost` that only pick or mix a price (12 in people, 12 in works, 10 in trade, 8 in building, 7 each in fields and towns, 6 in banks, 5 in state, 3 in knowing, 1 in world). I counted the chains with a script and the helpers by eye.
* What could be left, by my reckoning and not tried: no chain outside `board`; five questions there and nine functions in `cost`, of which four exist; some 25 helpers, those that say an own worth. About 150 to 250 lines fewer, and some 120 new ones for the types and the four tests.
* Numbers: about 25 have to do with worth and stand several times over. Years that somebody reckons with: 20, 30, 40 (four times), 60 (four times), 100 (twice). Ground: 0.037, 22 years, 0.45, 0.05. In a hurry: 0.6 as a given and twice bare. More than it costs: 1.6, 1.35 twice, 1.5, 1.1, 0.5, 0.2, 0.05, 0.1, 0.05. Some eight would do.

## What I did not read

`matter`, `planet`, `land`, `ways`, `drawn`, `scene`, `ui`, `sound`, and how pages show a price (`views`, `screens`: only the search). `first_day` only where it reads the board. Of `people` not `couples`, `moving`, `frontier`, `dying`; of `building` not the takings of trams, buses, walls and wells beyond their lines with annuities; of `state` not what laws would bring (`would.rs`) beyond the search. How a new works is weighed at each size (works/prospect.rs) I read in part. The entries for saltpetre and explosives I left alone. I did not check whether another piece that is under way has changed any of these lines since.
