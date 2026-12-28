# What does it cost to take a thing over, and what do I leave behind?

One of five questions, 28 December 2026, evening. Read only, in D:/WS/isostate-work/merge (branch merge-1, 5981e88ea). Nothing was built or lived. Paths are below `crates/`, and `src/` is left out: `people/passing.rs` is `crates/people/src/passing.rs`. Every line cited I have looked at. Where I conclude something from the code and did not see it happen, I say so.

## The answer in short

**One rule does for nearly all of it, and half of it stands already.** Whoever has ENDED is seen off by one rule today (`books/over.rs`, `world/over.rs`), and what a household REMEMBERS goes along by one rule (`people/memory.rs`). What has no rule is everything between the two: a thing, or a part of somebody, that goes to another while both live on. There are some 60 places for it. In them a house is valued by five sums, a hectare by four and a works by six. The same act is right in one crate and wrong in the next.

The rule in five sentences:

1. **A thing goes to whoever it is worth more to than it goes for.** Children pay nobody.
2. **What is owed on it goes along with it,** and comes off the price.
3. **What is left of the price goes to whoever leaves.** Where he has ended, it goes to his lenders and then to his owners (`Books::winds_up`, unchanged).
4. **Whoever cannot pay does not get it.** It waits for another, or goes in pieces for what pieces fetch.
5. **The same people under another name or another market are no sale.** An equal part of everything goes along: coin, goods, claims, debts, owners' parts and memory.

Sentence 2 is kept by `BookAct::PassOn`, by an owner who wants out of his shop and by the state when it buys a firm, and broken nearly everywhere else. Sentence 5 is broken for farms and carriers. Sentences 3 and 4 are broken for merchants, for lines and, until piece/farm-door is in, for farms.

**What I would do, in this order.** First an hour's work: a monthly check that whoever owes on a pledge also holds it (below). It finds the first fault below by itself and says how many there are, which nobody knows. Then single mends for the faults. Only then the common sum and the common act, and after piece/farm-door, which writes a sum of its own (`fields/takes.rs` on that branch) that should become the first caller.

## What of the plan is done, still right or overtaken

| Item | State | What it means here |
|---|---|---|
| read-same, dead-houses-pay; read-design, one-end | **done** (`books/over.rs`; treaty *What is over*) | keep it. It is the pattern |
| read-parts, group-shares | **done** (`people/memory.rs`, `fields/town.rs`:366) | the pattern for what is remembered |
| step 1c, parts of a row and how many fail | **done** (`judging::parts_for`, `how_many_fail`) | but `works/begin.rs`:255 beside it still reckons gross of debts |
| read-same, house-with-owners | **half overtaken, half right** | winding up is one. Writing down a share still stands five times over, giving a list back three, a new owner after a failure three, and who has what nobody owns six |
| what-a-lender-gives, ask-the-lender | **still right, not done** | what a thing fetches in a hurry stands in `banks/worth.rs` and nobody else can ask it. Moving it to `cost` is the first half of what I propose |
| step 4, generations of twenty years and newcomers who join | **not done**, but its mend of the merger is | `people/passing.rs`:288 still opens a household for each newcomer of a new kind |
| step 6, one sign for merchants | **not done, still right** | it takes away daughter houses (`hand_down`, `part`, `same_owners`), so do not generalise those |
| step 7, a market where people live | **not done, still right** | it lets fewer towns begin and end, and so fewer farms and carriers lose their owners |
| step 11, a works that earns less than its scrap ends | **not done, still right** | it is sentence 4 for a works. Today it stands for years (`works/year.rs`:72, `CLEARED_YEARS` 25) |
| step 12, the country over the sea goes | **not done** | settlers still bring coin that nobody had (`people/passing.rs`:761) |
| market-of-a-tract, whose-field | **not done** | `fields` and `towns` still keep it twice. Whose a field is has no list yet |
| piece/farm-door | **being built** (7 commits) | households pay for beasts, corn and seed, and leavers are paid. It mends the largest fault of this page |
| steps 2, 3, 5, 8, 9, 10, board-doors | not my question | I did not look how far they are, beyond seeing that `board/pages.rs` is one file and `books/trust.rs` keeps `Known` |

## The places

*Verdicts: **shared** already; **said again**: the same sum in other words; **reason**: differs for a reason; **accident**: differs by accident; **wrong**: somebody loses by it.*

### Households

| Who | Where | What passes, and who pays | Verdict |
|---|---|---|---|
| The dead, to the next generation | `people/passing.rs`:148 `hand_down`, :510 `hand_over` | coin, ground, houses and let fields by the part who died; a share or a loan whole, by luck. Nobody pays. **What they owed stays with the living of the old group**, also what stands on the houses that go | wrong |
| A child who leaves home, to marry or to work | `people/life.rs`:127 | half of its part of the coin (`DOWRY`), bread if it goes farming. Nothing else | reason |
| Those who marry | `people/couples.rs`:107 | nothing: only counts change, and man and wife are of one group | reason |
| Whoever changes his trade | `people/learning.rs`:488 `goes_to` | his part of the coin, and the house he lives in without the loan on it. He leaves ground, beasts, shares, loans and debts, and has nothing for them | wrong |
| Whoever goes onto the land | `people/learning.rs`:516; `fields/held.rs`:682 | an equal part of ground, beasts, ricks and standing corn, for nothing | wrong, being mended |
| Whoever rests | `people/learning.rs`:557 | coin and house. **He stops because rents and shares would keep him (:564), and leaves them behind (:590)** | wrong |
| Whoever lives on what he owns | `people/learning.rs`:595 | all shares, loans and let houses go with so many homes as they keep; the others have none | reason |
| Whoever moves away, goes home or takes to the road | `people/moving.rs`:318 `go_as` | coin only. **He weighs the move with his rents and shares (:147, :187) and leaves them, and his house too** | wrong |
| Students | `people/studies.rs`:176, :279 | a quarter's keep on the way there, their part of the purse on the way back | reason |
| Whoever goes along with his land | `people/along.rs`:108; `people/memory.rs` | an equal part of everything, said field by field; but debts, shares and loans stay | shared, but for debts |
| A small group that moves in with another | `people/passing.rs`:602 `merge` | everything, by `BookAct::PassOn`, debts and all | shared |
| Newcomers from over the sea | `people/passing.rs`:696 | coin that nobody had | accident (step 12) |
| A shop of one's own | `people/shop.rs`:333 `hands_on` | a child pays nothing, a journeyman what the benches fetch (half of what stands), and only if he has it; else it is shut. The best of all these rules | reason |
| A house bought to live in | `towns/sale.rs`:99; `people/roofs.rs`:485 | the seller asks what it brings him, the buyer pays a third or all and owes the rest on the house | reason |
| A house lost to whoever sold it on credit | `people/roofs.rs`:587 `is_put_out` | so many houses as the debt comes to, by a sum of its own (:600); the debt is gone | said again |
| A farmhouse that stands empty | `people/roofs.rs`:226 | free to whoever farms and lacks a room, though a cabin takes weeks to raise | accident |

### Farms

| Who | Where | What passes, and who pays | Verdict |
|---|---|---|---|
| Land that changes its market | `fields/ground.rs`:438 `district`, :484, :510; `fields/lib.rs`:252 | by hectares: coin, barn, ricks, landlords. **Neither the farm's loans nor its owners' parts** | wrong |
| The farms of a town that ends | `fields/lib.rs`:294 | coin and corn go to the towns that get the land, all debts to one of them, and **the owners' parts end** (`books/act.rs`:233) | wrong |
| What a new town's farms know | `fields/town.rs`:366 | said field by field. Three are named as forgotten | shared |
| The parts in a great farm | `fields/owners.rs`:198, :345 `share_farms` | given by heads to whoever lives from business or rents there, for nothing, and again with every field won, which waters the old parts | accident |
| Landlords, when their land changes its market | `fields/owners.rs`:105 `along` | each keeps his part and his rent. The comment tells the fault that the owners above still have | reason |
| Whoever sells land in need | `fields/estates.rs`:73, :138 | price of the place, paid to the seller | reason |
| A hungry family | `fields/held.rs`:831 `sales` | the same price, by a second procedure with its own list of the rich | said again |
| A lender on land | `fields/estates.rs`:209 `taken` | as much land as the debt comes to at that same price; what it does not cover he loses | reason |
| A family that keeps its own ground badly | `fields/held.rs`:651 | gives a part of it away each week, also what it OWNS, and neighbours have that as their own for nothing (:708) | wrong, being mended |
| A tenant who is behind | `fields/held.rs`:820 | a quarter goes back in a month | reason |

### Works

| Who | Where | What passes, and who pays | Verdict |
|---|---|---|---|
| A works that is torn down | `works/ending.rs`:30; `works/mend.rs`:142 | running machines sold as machines, the rest a heap; coin and debts to its firm by `world/over` | shared |
| A shop that shuts | `works/year.rs`:620, :650 | **only scrap** (:645, :656), though its master weighed half of what stands there (`works/masters.rs`:304, `people/shop.rs`:262) | accident |
| An old works bought to run | `works/prospect.rs`:774; `works/begin.rs`:431 | asked: what stands, falling by 0.6 a year (`works/year.rs`:169, :724). **Its loans, unpaid wages, stores and coin go along (`works/refit.rs`:156 changes only the firm) and are in no sum** | wrong |
| Old walls for another trade | `works/refit.rs`:60, :125 | the same, with clearing out | said again |
| Old walls for homes | `towns/lofts.rs`:46; `works/refit.rs`:104 | paid to the firm, which **keeps the works on its list** and can never end | wrong |
| A works that has failed | `works/ending.rs`:120, :183 | whoever takes it brings the coin of its first weeks. Else the fires go out | reason, the right one |
| Some of a row of shops fail | `works/ending.rs`:164 | `judging::how_many_fail` | shared |
| An owner who wants out | `works/firm.rs`:131 | his part of worth LESS debts, paid by whoever buys | reason, the right sum |
| A new partner | `works/begin.rs`:246 `parts_for` | parts by coin over worth, **gross of debts** | wrong |
| A firm that nobody owns | `works/firm.rs`:202 | three families by luck have it, for nothing | said again |
| A firm with nothing left to run | `works/ending.rs`:91 | sells its shelves, then `world/over` | shared |
| A list that did not fill | `works/begin.rs`:462; `building/company.rs`:565; `banks/found.rs`:183 | each has back what he put in, three times over | said again |

### Trade

| Who | Where | What passes, and who pays | Verdict |
|---|---|---|---|
| A house that gives up | `trade/founding.rs`:283 `wind_up` | the richest neighbour is GIVEN all goods (:329) and then pays six tenths of what they cost as far as his purse goes (:383). Nobody asks him. What comes later is free (:494) | wrong |
| A daughter house | `trade/founding.rs`:188 | goods and a part of the coin, to the same owners; what was borrowed on those goods stays with the mother | accident (step 6 ends it) |
| A house that has failed | `trade/founding.rs`:449 | whoever the banker names has all of it, for nothing and with no coin for the first week | wrong |
| The carrier of a town that ends | `trade/founding.rs`:426 | all coin, carts and horses to the next town's carrier. **His owners get nothing** | wrong |
| The first carter of a new town | `trade/founding.rs`:397 | a quarter of the old yard's coin, same owners | reason |

### Banks

| Who | Where | What passes, and who pays | Verdict |
|---|---|---|---|
| A bank whose town ends | `banks/found.rs`:312 `merge` | everything, and **its owners have parts in the other by what each house brings**. The model for farms and carriers | reason |
| A bank that is wound up | `banks/fail.rs`:577, :665 | slowly, savers by one share; the ledger is sold for seven tenths of what is good in it | reason |
| Whoever takes over what failed | `banks/fail.rs`:380 `new_owner` | somebody of the town by luck, the rich more often. "They pay nothing" (:12) | wrong beside treaty 248 |
| A family that cannot pay a bank | `banks/fail.rs`:321 | land is taken. **A house is not**: the debt is written down and the house stays | wrong |

### Building, towns, state, knowing

| Who | Where | What passes, and who pays | Verdict |
|---|---|---|---|
| A site that is finished | `building/ending.rs`:245 | everything, debts too, by `PassOn` | shared |
| A site that is given up | `building/ruins.rs`:122 | the same, and what was laid is a heap | shared |
| Whoever goes on with a ruin | `building/ruins.rs`:76 | three tenths of what was spent and still stands (:113), whatever it is worth to him, and the walls are his before he has paid | accident |
| A line that has failed | `building/company.rs`:761 | as with merchants: all of it for nothing | wrong |
| A plan whose owner is gone | `building/hearing.rs`:197 | asks `Board::goes_on` | shared |
| A menders' yard | `building/menders.rs`:309, :363 | a master who leaves the trade is paid his part of what is in hand | reason |
| Whoever stands where a line goes | `cost/ground.rs`:175; `building/ground.rs`:172 | what it is worth to him and a quarter, or a tenth by a court. `building/ground.rs`:486 to :509 says it a second time | reason, and said again |
| Ground for a street | `towns/ground.rs`:38; `towns/streets.rs`:379 | what a house would pay for it there, to whoever holds it | reason |
| Ground under a works when its years are over | `towns/ground.rs`:123 | to a landlord of the town by luck, and not to who had it | reason (leasehold) |
| A town that ends | `towns/life.rs`:257 | each part of the program for itself, by `Call::TownGone`: people, works, farms, trade, banks, building, council and knowing have eight answers | reason, but see farms and carriers |
| A firm that the state buys | `state/firms.rs`:67 | worth LESS debts, in stock | reason, the right sum |
| A council that ends | `state/lib.rs`:388 | everything, to the next council or the government | shared |
| The deed | `state/deeds.rs`:21 | buyers of land and houses pay for it, nobody else | reason |
| What a town knew | `knowing/lib.rs`:201 | to the town that takes it in, if it is new there; else forgotten | reason |
| Whoever is no more | `world/over.rs`:43; `books/over.rs`:43 | one rule for all | shared |

`first_day` passes nothing on. It gives out once: masters, owners, houses, old debts.

**How far the sums lie apart.** A field that lets for one pound a year goes for 22 pounds at first when it is sold (`LAND_YEARS`; by `open/land.md` about ten after some sales), 26 in the eyes of a bank (`GROUND_AT`, 100 years), and 12.5 when a railway takes it (ten in the hundred for 100 years, and a quarter). A room that lets for one pound a year is worth about 10 to the landlord who sells it after its upkeep, 10 before upkeep to a builder who pulls it down, 19 to whoever takes it for a debt at five in a hundred, and up to 18 to a bank.

## The one answer

Three pieces, since the question has three halves. None is a common base: whoever asks brings his own hope, his own coin and his own patience.

**What it goes for** (`cost`, a new `over.rs`, taking in what is in `banks/worth.rs`, lines 48 to 105 and the `HASTE_` numbers):

```rust
/// A thing as it stands, by whoever knows it. What it brings is his own hope at his own patience.
pub struct Taken { pub town: TownId, pub sort: Sort, pub brings: Hope, pub again: f64, pub worn: f64, pub paid: Option<f64>, pub owes: f64 }
pub enum Sort { Goods(StoreId), Works { build: BuildId, runs: bool }, House, Ground, Way, Half, Beasts(GoodId) }
/// Pounds: gone on with, sold in a hurry, taken to pieces; and what is owed on it.
pub struct Goes { pub going: f64, pub hurried: f64, pub pieces: f64, pub owes: f64 }
pub fn goes_for(look: &Look, t: &Taken) -> Goes;

pub enum How { AtLeisure, InAHurry, ToHisChild }
/// What he pays in coin and what debts he takes along. None if it is worth less to him, or he has not got it.
pub fn takes_over(goes: &Goes, how: How, worth_to_him: f64, has: f64) -> Option<[Coin; 2]>;
/// Parts for a new partner: by his coin over what is there when its debts are paid.
pub fn parts_for(there: u32, goes: &Goes, coin: f64) -> u32;
```

**What goes along** (`books`). The first act makes sentences 2 and 4 one stroke, the second makes sentence 5 true for a part as well as for all:

```rust
/// What somebody owes that stands on this thing of his.
pub fn stands_on(&self, owner: Party, what: Pledge) -> Vec<(DealId, Coin)>;
BookAct::TakesOver { what: Pledge, part: Price, from: Party, to: Party, price: Coin, why: Why }  // refused if the purse has not the price
BookAct::PassOn { from: Party, to: Party, home: TownId, part: Price }  // part 1 is today's; owners of `from` get parts in `to` by what each brings
```

A promise can already be parted (`books/over.rs`:188 to :220), and a loan on a shelf already follows the goods (`books/act.rs`:217 and :242), so little of it is new.

**What a household leaves** (`people`): one function in place of ten hand-made bundles. `Bundle` has no `Default` and nobody writes `..`.

```rust
fn leaves(ctx: &Ctx, g: &mut Group, part: f64, how: PassWhy) -> Bundle;
```

What each way of leaving takes along today, and the holes in it:

| | coin | larder | shares, loans out | home | let houses | ground | debts |
|---|---|---|---|---|---|---|---|
| dies | part | stays | whole, by luck | part | part | part | **stay** |
| leaves home | half a part | bread, if farming | stay | stays | stay | stays | stay |
| changes trade | part | stays | stay | part | stay | stays | **stay** |
| rests | part | stays | **stay** | part | **stay** | **stays** | **stay** |
| lives on his own | part | stays | all | part | all | stays | **stay** |
| moves away | part | stays | **stay** | **stays** | **stay** | stays | stay |
| goes with his land | part | part | stay | what lies there | stay | by hectares | **stay** |

## Who should go on answering for himself

* **Whoever has ended**: `Books::winds_up` pays by rank and never by price. It is right as it is.
* **Banks**: savers come before owners, notes become claims, and it takes years.
* **Children**: they pay nobody. Only what stands on the thing goes along, and where there are several they pay one another (farm-door has it).
* **Whoever is made to sell by a court**: he asks more than the market gives, since he did not come to sell.
* **What is remembered**: what one shop knows of its customers, one field of its soil and one family of its hunger blends by other rules. Share the discipline (name every field) and not a type.
* **What a thing brings**: a farmer, a founder and a family hope for different things. They hand in a `Hope`.
* **Public purses**: a council passes to a council with its debts, but takes over no dead man's.
* **Matter**: whatever is torn down stays a heap, whoever pays for what.

## What is plainly wrong now

1. **Houses and fields go to heirs without the loan on them.** Loans on a home (`people/roofs.rs`:501, :577) and on a field (`people/mortgages.rs`:53) are owed by a group. When a part of it dies, changes its trade, rests or goes with its land, the house goes (`passing.rs`:172, `learning.rs`:494 and :589, `along.rs`:120) and the loan stays. Those who stay pay for a house that others live in, and reckon with less to live on for it (`people/purse.rs`:142). The lender can never take it, for he looks for houses of the debtor (`roofs.rs`:589, :597). When a group is cut in two its memory even says that the payments are parted (`roofs.rs`:82), and the books say that they are not. Treaty 177 says that the house goes to the heirs and is silent on the loan. How many there are I did not count.
2. **The old and the movers count on what they then leave.** Whoever rests counts his rents and shares as his keep (`learning.rs`:564) and takes only coin and a home (:590). Whoever moves counts them as income in the new town (`moving.rs`:147) and leaves them to his neighbours (:330). So people retire on an income that they lose that day, and it falls to those who still work.
3. **The owners of a great farm lose it when its land changes its market or its town ends.** Coin, barn and landlords follow the land, the owners do not. The new farm's parts are given to others by heads (`fields/owners.rs`:199), and a dead one's end (`books/act.rs`:233). Its loans stay with the mother town, which has less land to pay them. The same fault was mended for landlords (`owners.rs`:105) and not for them.
4. **The same for carriers:** the yard's coin goes to the next carrier (`trade/founding.rs`:432) and its owners have nothing left to be paid from four days later.
5. **A merchant is made to buy.** When a house gives up, the richest shop in town gets its whole stock and is charged six tenths of its cost, whatever his own purse is needed for (`founding.rs`:383). If he has not the coin he has the goods all the same, and the dead man's lenders go short.
6. **Whoever buys a closed works buys its debts and is not told.** The price is what stands there (`works/year.rs`:724). The building loan, unpaid wages and bills stay with the works, which goes over (`refit.rs`:156), and no sum of the buyer has them (`prospect.rs`:825). The seller is free of them and has the full price. 72,172 works were sold in Stella's game and half of them closed again within 2.8 years (step 11). This may be one reason; it is not measured.
7. **A new partner in a firm with debts gets too few parts.** 100 pounds into a firm worth 200 that owes 150 get a third of the parts and should get two thirds (`works/begin.rs`:255, with `firm.rs`:248 and :249). Lines and banks take the debts off (`building/company.rs`:409, `banks/found.rs`:241). Works are short of partners.
8. **What has failed is given away in two trades of three.** A works asks for somebody with coin, because one that was taken over without a penny failed fourteen times in five years (`works/ending.rs`:179). Merchants and lines are still handed over so (`trade/founding.rs`:449, `building/company.rs`:761). `OPEN.md` has the solvent half of it.
9. **A bank cannot take a house.** `people` leaves its loans to `banks` (`roofs.rs`:586, :593), and `banks` takes only land (`fail.rs`:321). A family that borrowed from its landlord is put out; one that borrowed from a bank keeps the house and is let off the debt. The bank's owners lose it, and banks lend less.
10. **The walls of a mill that became homes stay on its firm's list** (`works/refit.rs`:104 never calls `passes_to` or `has_back`). Such a works is skipped each year (`works/year.rs`:65), so the firm has one for ever, never ends (`ending.rs`:77) and goes on paying for the ground.
11. **A shop that shuts brings scrap, and its master was told half its worth.** Fold and refit sell a loom as a loom (`works/mend.rs`:142), the row sells what can be melted (`year.rs`:645).
12. **A farm is taken over for nothing, and owned ground is given away.** Known; piece/farm-door has it.

## How to make them hard to write again

* **A check, an hour, before anything else** (`world/check.rs`): every loan on houses, a field or a shelf stands on something that the debtor holds, and the shelf is not empty. It would name fault 1, daughter houses, and the lenders of a shop that gave up (5), with a count. Faults 6 and 9 it would not see. As a count in `iso-run run --books` first, and as a stop when it is nought.
* **`Pass` without `..`**: a new kind of possession, or a new way of leaving, then does not compile until somebody has said what becomes of it. Eight of ten callers begin with `Pass::from` (`people/passing.rs`:95) today, which leaves goods, deals, houses, homes and ground empty without a word.
* **No bare payment between strangers.** `Why::Moved` means one's own coin from drawer to drawer. The world already looks up both owners of each payment (`world/acts.rs`:334), so a smoke test can count those between two owners who are not firm and works. Every price of taking over then has to come through `TakesOver`.
* **`HandHouses`, `HomesPass` and `Hand` (of sites and of ways) asked for by nobody but the clerk of `TakesOver` and `PassOn`**, as nobody but the books moves coin.
* **A test like *cut in two*** for everybody who has owners: part him, join him again, let his town end; then coin, goods, claims less debts, and what each owner's part is worth, are what they were. It fails today for farms and carriers.

## Counts

By a script over the functions named here: **177 functions with 4,480 lines in twelve crates** (people 1,080, fields 878, works 639, trade 360, building 338, banks 298, books 289, towns 273, cost 126, state 109, world 75, knowing 17), some of it documentation. **62 given numbers** say who goes, when, or for how much. **16 of them say what part of its worth a thing goes for** (nine `HASTE_`, `SCRAP`, `IN_A_HURRY`, `PLANT_SEEN`, `RUIN_PRICE`, `LENT`, `OWN_PART`, `ASKED_FALLS`), and two more stand bare in the code (0.05 in `towns/sale.rs`, 0.5 in `building/ground.rs`).

What would be left, as a guess: the nine numbers that have sources and one for scrap, and some 4,100 to 4,200 lines, with 200 new ones among them. **The lines are not the gain.** Five sums for a house become one, and faults 1 and 3 to 7 can no longer be written by accident. Fault 2 needs the bundle, and fault 9 has to be built.

## What I did not read

`first_day` and `knowing` beyond a search for endings and what it found; `people/making.rs` (what becomes of a bench that is given up), `placed.rs` after its first 264 lines; `works/taking.rs`, `open.rs`, `demand.rs`; `building/promote.rs`, `project.rs`, `nets.rs`, `trams.rs`; `towns/villages.rs`, `founders.rs`, `rooms.rs`; `state/hall.rs`, `relief.rs`, `council.rs`; `land/act.rs` beyond its list of acts; `world/weighed.rs` (what lies in a ruin). Of the day's reports only parts of what_is_over and group_shares and one page of land-hour. piece/farm-door only as a difference to merge-1, not its `takes.rs`. I counted nothing in a kept world, so I cannot say how often any of these faults happens.
