# How much do I keep?

28 December 2026. One reader, one question of the five. Read in `D:/WS/isostate-work/merge` at 5981e88ea (branch merge-1). Nothing was built, run or changed; every effect named here is read in the code and measured by nobody, unless a report is named beside it. File names are short: `works/stores.rs` is `crates/works/src/stores.rs`.

## The answer

**For goods the question has one answer and nearly everybody asks it. For coin it has one answer that only families, works, merchants and carriers ask, and nobody can read what the others answered.** Since 24 December `judging::keeps_at` and `judging::divides` say how much of a thing and how much coin somebody keeps: homes, benches, works, merchants, carriers (for coin) and farms (for feed). That works and should stay as it is. Three things are missing.

1. **What somebody keeps is written nowhere that another can see.** The books say what a purse *can pay* (`Books::can_pay`), and that is all of it: the wages of the harvest, the school that a council saves for, a family's bread. So whoever lays out coin from somebody else's purse, or from his own for another matter, takes a share of the whole: 0.4 for a quay, 0.3 for a barn, 0.5 for a market hall, all of it for a borehole. Only two say anything: the government what is free (`TreasuryLine::free`, asked in `building/prices.rs`:53), and families what they would put into one thing (`GroupLine::stakes`). This is the family of faults to which nearly every plain fault below belongs.
2. **Great farms, councils, the government, menders and line companies have weeks and months of their own**, chosen by hand: 14 weeks, 3 months, 4 weeks, half a year.
3. **Smaller second answers stand beside the shared one**: how many weeks of wages lie ready before somebody is hired (six answers), at which part of what he keeps somebody looks for coin (six), how much of his purse goes to a late debt (three), what others suppose that a family keeps (six).

**What I would do:** let each owner write beside his purse what he keeps in it, and let everybody else ask for what is *over*. That is one figure and one function. Then bring farms, councils, menders and companies to the shared sum with one thing more in it: coin that will *surely* go out before any comes in. Leave banks, building sites, seed and old age alone.

I do not agree with last night's `read-same.md` that the number each owner keeps should be left alone. It is right that a farm waits for a harvest and a line for its next piece. But that is a different *input* and no different sum, and leaving it alone is what let six people outside the purse make up their own.

## The places

Verdicts: **shared** (asks the one sum), **same again** (the same answer in other words), **reason** (differs and should), **accident** (differs and nobody says why), **wrong**.

### Goods

| Who | Where | How | Like whom | Verdict |
|---|---|---|---|---|
| A family, for the house | `people/stores.rs`:206, :49 | `keeps_at` by its own memory of shortages. The hurt is dear^(1 + (sates - 1) x part of the purse); it waits at its patience and at what a short purse adds (`tight`) | `judging::keeps_at` | shared |
| A bench, its stuff | `people/making.rs`:458; `people/stores.rs`:215 | the same; the hurt is 1 + what a run loses / what the stuff in it costs. What sours in days: 1.5 weeks (`LAY_IN_FRESH`) | works | shared |
| A works, its stuff | `works/stores.rs`:38, :58 | the same, by all its lines together, and on top a lot and what is laid in for winter | bench | shared |
| A merchant, against surprises | `trade/stores.rs`:196-231 | the same; the hurt is dear x what it fetches / what it cost. On top: until the cart is here, a lot, a season (`trade/sack.rs`:215-245) | works | shared |
| A great farm, corn for beasts and oats for teams | `fields/feed.rs`:48; `fields/week.rs`:627, :650 | 1 week + `keeps_at`, and no more than until the next harvest | works | shared |
| A family with fields, beyond the harvest | `people/stores.rs`:221; `people/own.rs`:184 | bread until new corn, and `keeps_at` weeks more | homes | shared |
| What a kept sack is worth, all who sell | `cost/kept.rs`:64, called from `people/stores.rs`:278, `people/making.rs`:805, `trade/sack.rs`:277, `trade/carrier.rs`:699, `works/sums.rs`:51, `world/leavings.rs`:144; farms by `Ahead::to_keep`, `fields/prices.rs`:136 | what it fetches when its turn comes, less waiting, rot and room | `cost::if_kept` | shared |
| A works, when it sells | `works/sums.rs`:51 | waits at its patience alone, though the same works buys its stuff at patience + `tight` (`works/stores.rs`:63). Families and benches sell at both | families do it right | accident |
| Carriers, hay, oats and fuel | `trade/carrier.rs`:611, :453 | three weeks, always (`FEED_WEEKS`), no memory, no price | the farm next door asks the sum for the same horse and the same oats | accident |
| Councils and the government, fuel, paper, linen | `state/hall.rs`:369, :298 | two weeks, a bare 2.0 | works | accident |
| Farms, salt, nets, timber and what comes in all year | `fields/dairy.rs`:116 (60 days), `fields/yards.rs`:232 (30 days), `fields/gather.rs`:54 and `fields/prices.rs`:252 (`STOCK_DAYS` 35) | three periods for one thing | works | accident |
| A family, cures | `people/cures.rs`:64 | twice what goes until the next errand | homes | accident |
| A works, finished wares | `works/memory.rs`:648 | three weeks of sales x its temper, less for what rots (`COVER`) | bench | same again |
| A bench, finished wares | `people/making.rs`:926, :871, :892 | three weeks of sales (`WEEKS_WANTED`), whatever rots | works | same again |
| How much at a time | `trade/sack.rs`:223; `works/market_day.rs`:298 | weeks = root(2 x errand / (a week's cost x what lying costs)). Merchants count rot, room and thieves in, works only their patience | each other | same again, and the works' costs are short of rot and room |
| Laying in before the ice | `works/market_day.rs`:315; `trade/sack.rs`:153 | one sum, `cost::lays_in`. Works hand it patience and rot, merchants room and thieves too | each other | shared, with different costs by accident |
| Seed | `fields/seed.rs`:118 (great farm), :99 (families) | what the fields take, on their day, before anything is sold or fed | nobody | reason: it is a certain need on a known day |
| Hay | `fields/week.rs`:568-624 | what the beasts eat in the months without grass | nobody | reason: mown once |
| Families, corn for their own beasts | `fields/held.rs`:282-286 | all that the beasts eat until new corn, out of what the house does not need, whatever corn fetches | the great farm keeps by the sum, and sells it for what it is worth in the beast | accident: written today (bcf3dcd46), no word on why the price does not count |
| A building site, bricks and boards | `building/buying.rs`:30, :78 | what the plan takes in 2, 4, 8 and 16 weeks, each at a lower price | nobody | reason: a plan with an end |

### Coin that stays in a purse

| Who | Where | How | Like whom | Verdict |
|---|---|---|---|---|
| A family | `people/stores.rs`:158-203 | `divides`: coin for lean weeks on one list with bread, wood and stuff | `judging::divides` | shared. The week that comes is not in it, as it is for works and merchants (`one_store.md` says so too) |
| A works | `works/stores.rs`:77-95, `works/memory.rs`:661 | (1 + weeks by `divides`) x what it lays out in a week | the same | shared |
| A merchant | `trade/stores.rs`:250, `trade/purses.rs`:28 | the same, but his goods count for nothing (`divides(.., INFINITY, 0.0)`), though they sell more easily than anybody's | works count theirs at six tenths | shared, with a slip |
| A carrier | `trade/carrier.rs`:999-1000 | the same, and coin for the horses that a quarter brings to market | merchants | shared |
| A great farm | `fields/owners.rs`:172, `fields/estates.rs`:79, `fields/sell.rs`:96 and :178, `fields/week.rs`:873 | 14 weeks of outlay on every day of the year (`KEEP_WEEKS`) | nobody | **wrong**, known (`open/money.md`:15) |
| A council, the government | `state/hall.rs`:210-217, `state/council.rs`:257, `state/treasury.rs`:190, :243, :294-308 | three months of what it needs (`IN_HAND`); half of that before others have any; lends from 4 months, pays lenders back from 5, borrows under 1 | nobody | accident, known (`open/state-and-schools.md`:27) |
| A menders' yard | `building/menders.rs`:183, :342 | four weeks of a year's work (`MENDERS_FLOAT`), and what owners paid for slates | a works has the same lean weeks and learns from them | accident |
| A line company | `building/company.rs`:341-351 | half a year of upkeep and debts (`KEEPS_RUNNING`); of the rest half for the next piece | the first is a works' question, the second is saving for a plan | accident and reason |
| A firm | `works/firm.rs`:83-87 | half of a quarter's surplus for plans, half of the rest paid out | a company | reason: saving for a plan |
| A building site | `building/project.rs`:740 | the next 2 to 8 weeks of its own plan at the pace at which it really goes | nobody | reason |
| A bank, its till | `banks/till.rs`:204-207, :392-398, `banks/lend.rs`:227 | what may be asked for in a month, by the unrest it has seen; a pound short costs half a pound a year | nobody | reason |
| A bank, its owners' part | `banks/till.rs`:325 | what they put in, or what its loans could lose, whichever is more | nobody | reason |
| A family, for old age | `people/purse.rs`:226, :467 | up to three years' income by sixty, as far as it can do without | nobody | reason: no insurance but a plan for life |
| All but families and banks, what goes to the bank | `banks/savers.rs`:44 | what no payment has touched for two months | nobody | reason, and it stands there: no kind of purse has to be thought of |
| A family, what goes to the bank | `people/purse.rs`:482-498 | all but one month's spending, over 1.5 months; back again under half a month, once a month | nobody | **wrong**: see fault 2 |
| A family, before it buys what can wait | `people/buying.rs`:132 | two weeks of bread and rent, and the bench's coin (`KEEPS_BACK_WEEKS`) | its own drawer | accident: a second answer (known, `open/people.md`:33) |
| The same, before a journey to another town | `people/journeys.rs`:190 | the same line written again, without the bench's coin | `buying.rs`:132 | **wrong** |
| A family, for its bench | `people/making.rs`:1333-1337 | what the bench turns over, and half of the rest: "the family eats first" | its shop | same again |
| A family, for its shop | `people/shop.rs`:246, :256 | half of what lies there, the bench's coin taken off **twice** | its bench | **wrong** |
| Late debts for goods | `people/trust.rs`:45 half the purse; `fields/sell.rs`:83 half; `works/trust.rs`:68 all but one week's wages; `trade/purses.rs`:45 all of it | four callers, three answers | each other | accident |
| What customers may owe | `cost/trust.rs`:304. Merchants say they keep half of what they like to have (`trade/purses.rs`:93); works, farms and families say nought (`works/trust.rs`:63, `fields/sell.rs`:79, `people/trust.rs`:36) | | each other | accident |

### Weeks of wages before anybody is hired

| Who | Where | Weeks |
|---|---|---|
| Works | `works/market_day.rs`:264, :326, :407 | two for those who are there, and a month for whoever comes |
| Building sites, menders | `building/project.rs`:691; `building/menders.rs`:401 | two, and a week for whoever comes |
| Farms | `fields/hands.rs`:51, `fields/sell.rs`:203; `fields/owners.rs`:175 | 40 working days before one is hired; under two weeks some are let go, though the comment there says next month's |
| Councils | `state/hall.rs`:321 | a month and a half, which is 39 working days: the farms' answer in other words |
| Banks | `banks/till.rs`:601 | a month |
| Carriers | `trade/carrier.rs`:595 | what the sum says (`purse_weeks`) |
| Households, for servants | `people/servants.rs`:65 | 90 days |

Verdict: accident. No comment gives a reason why a smith needs two weeks and a council six.

### When somebody is short and looks for coin

Works borrow under half of what they keep (`works/market_day.rs`:484) and are helped by their firm under a quarter, up to six tenths (`works/month.rs`:232). Farms borrow and sell corn under 0.35 up to 0.6 (`fields/owners.rs`:227, `fields/sell.rs`:96) and sell ground under 0.3 up to 0.6 (`fields/estates.rs`:82). Merchants borrow whatever is lacking (`trade/purses.rs`:81). The government borrows under one month, up to three (`state/treasury.rs`:308). Families borrow when the drawer is thin (`people/mortgages.rs`:39, `people/roofs.rs`:559), sell corn when they have less than a quarter's rent (`people/own.rs`:232), and are helped by kin under five weeks (`people/purse.rs`:559). Verdict: accident. Two steps are worth having, *look for coin* and *up to where*, and once each.

### What others suppose that somebody keeps, and take

| Who asks | Where | What is left untouched | Verdict |
|---|---|---|---|
| A family that takes shares, lends, buys a house; founders and promoters who count on it | `people/stakes.rs`:84, `people/lends.rs`:42, `people/roofs.rs`:356, :482; `works/found.rs`:173, `building/company.rs`:188 | the drawer, by `GroupLine::stakes` | shared |
| A promoter, of landlords along a line | `building/company.rs`:217 | six months of income (`KEEPS_BACK`), in the same file as the right one | accident |
| Whoever puts up houses | `towns/streets.rs`:234 | three months of income | accident, and mended already on the open branch `purse-builds`, by the drawer |
| Whoever has old houses replaced | `towns/streets.rs`:421 | a quarter of the purse | accident |
| Who founds a market | `towns/founders.rs`:154 | half of the purse; the hungry are not left out | **wrong** |
| Who buys a hungry neighbour's field; who sells his own | `fields/held.rs`:840; `fields/estates.rs`:101 | four fifths of the purse; six weeks of income | accident |
| Builders of quays, trams, wells, walls, roads and council homes | `building/parish.rs`:112, :121; `trams.rs`:142; `wells.rs`:67; `walls.rs`:288; `links.rs`:584 by `prices.rs`:53; `towns/streets.rs`:244 | 0.6 to 0.9 of the whole chest, whatever it is for | **wrong** |
| A farm's barns, yards, ditches, banks and dams | `fields/owners.rs`:389, :399; `fields/yards.rs`:289; `fields/choose.rs`:1264; `building/walls.rs`:288; `building/water.rs`:134 | 0.7, 0.9, 0.95, 0.6 of the whole purse | **wrong**: hedges ask first what the harvest will cost (`fields/week.rs`:868-875) |
| Who bores for ore | `knowing/search.rs`:193, :264, :279 | nothing | **wrong** |
| A works that plans, a mine that would go on | `works/year.rs`:267, :397 | what it keeps, but not what it owes for goods this month; `works/market_day.rs`:290 and `works/masters.rs`:157 take that off | **wrong**, small |
| The court, of whoever answers for a bank; the collector of the poor rate | `banks/fail.rs`:122; `state/relief.rs`:142, :152 | three months of income; four weeks of bread | reason: what the law leaves is no answer of his own |

### The first day

Works open with eight weeks of coin where they keep two or three (`works/edit.rs`:160, known: `open/first-day.md`:31). Farms open with half a year of wages and a quarter's rent where they keep 14 weeks (`fields/open.rs`:1363). Merchants, carriers and families open with so much a head (`trade/founding.rs`:53, `people/opening.rs`:178) and not with what they would keep. Halls open with what they keep (`state/hall.rs`:296). Stores in houses, at benches and with merchants follow the sum. Accident, and dangerous to touch: letting the works begin with what they keep cost 2,000 lives by the end of 1751, because nobody else had the coin instead (`one_store.md`).

## What is plainly wrong now

1. **A council's chest is spent on a quay although it is laid by for a school.** A hall knows four kinds of coin in its chest that are not free: for its wish, for a thing of its own, paid by others for a deed not yet done, and the wages of the next weeks (`state/hall.rs`:210). It tells nobody. `building/prices.rs`:53 looks only at the government's free coin; quays and trams take 0.4 of `can_pay` (`parish.rs`:112, `trams.rs`:142), wells and roads 0.33, walls 0.4, homes 0.1, and the coin leaves on the day the site opens (`building/hearing.rs`:72). The school waits longer, the teachers' post cannot be filled next week (`hall.rs`:320-333), and the rate goes up to fill the chest (`council.rs`:257). The council's own `start` makes a smaller slip of the same kind: it leaves out what is held for others (`state/build.rs`:235).
2. **A family's coin at the bank does not count at the stall.** A family takes all but a month's spending to the bank (`people/purse.rs`:485-498), the coin for its yarn among it, for income is counted without stuff. But it bids by `books.coin`, which is only what lies in the purse (`buying.rs`:61, `making.rs`:1309, `journeys.rs`:191 and :228), though the market would let it spend its savings (`books/desk.rs`:141) and the treaty says so (284). Until it sits down over its purse again, up to a month later, a weaver with yarn money at the bank buys no yarn, or buys it with the bread money, and somebody with an empty purse and savings goes without. It can only happen where there is a bank.
3. **A master with a bench at home gives his shop too little.** `last_coin` has the bench's coin off already (`people/purse.rs`:111), and `people/shop.rs`:246 takes it off again. With ten pounds, four of them for yarn, the shop is offered one pound where three were meant, and its hands go home for want of hides.
4. **Whoever travels to another town for a clock takes the yarn money along** (`people/journeys.rs`:190), because the line was copied without its first part.
5. **A farm builds a barn in June out of the wages of August.** The comment at `fields/week.rs`:868 says why hedges wait for that coin. Barns, yards, ditches, river banks and dams do not. The farm stands before ripe corn and hires fewer. How much it costs is not known; of beasts, held back in the same way in one new town, the investigators of today found that it did not help (`root-new-towns.md`, `TRIAL_STOCK=1`).
6. **A borehole may cost all that lies in the purse.** Whoever holds most of a tract pays for it whole if it is worth more than it costs (`knowing/search.rs`:264, :279). For a family that is its bread, for a farm its harvest wages.
7. **A family may pay up to half of all it has for a market hall**, whatever it needs until pay day, and also when it is hungry (`towns/founders.rs`:154). The same family keeps three months back when it builds a house, and its drawer when it buys a share. (On `purse-builds` it still stands so.)
8. **Farms sit on fourteen weeks' outlay also in the week after the harvest is sold.** The number was chosen for the longest gap of the year ("from the last corn sold to the first new corn") and holds on every day of it. It is most of the idle coin where there is no bank (`nothing_stuck.md`).
9. **A works counts coin that it owes for hides this month as its own when it plans another plant** (`works/year.rs`:267, :397).

## The one answer

**For goods nothing new but tidiness.** `Stands` (what he fears, what it hurts, what lying costs) is written three times, in `people/stores.rs`:45, `works/stores.rs`:25 and `trade/stores.rs`:19, and in `fields/feed.rs`:48 without the name. It goes to `judging`, with the hurt of a run that stands still and the lot.

```rust
// judging/src/keeps.rs
pub struct Stands { pub lacks: Lacks, pub hurt: f64, pub costs: Costs, pub by_plan: f64 }
impl Stands {
    pub fn weeks(&self, price: f64) -> f64;                 // keeps_at x by_plan
    pub fn need(&self, a_week: f64) -> Need;                // for `divides`
}
pub fn stops(loses: f64, stuff: f64) -> f64;                // the hurt: 1 + what a run loses / what goes into it
pub fn lot(errand: f64, a_week: f64, costs: Costs) -> f64;  // weeks bought at a time
```

**For coin one function, in `cost`,** because it has to ask the board how others ran short (`Board::reckons_in_trade`), which `judging` cannot.

```rust
// cost/src/purse.rs, new
/// What whoever asks brings along.
pub struct Goes<'a> {
    pub lacks: Lacks,          // how often he runs out of coin: his own weeks, and what he hears
    pub a_week: f64,           // pounds that go out in a usual week
    pub sure: f64,             // pounds that surely go out before any come in: the week that comes; until the corn is sold; until taxes come
    pub brings: f64,           // what a pound laid out in a week brings, for a week without coin loses that
    pub others: &'a [Need],    // what else the same purse has to serve
    pub lies: f64,             // pounds of goods that could be sold in a hurry
    pub patience: f64,
}
/// In the purse, and not his to lay out: owed within the month, laid by for one thing, held for others.
pub struct NotHis { pub bound: f64, pub laid_by: f64, pub held: f64 }
pub struct Purse { pub keeps: f64, pub tight: f64 }
pub fn purse(look: &Look, has: Coin, goes: &Goes, not_his: NotHis) -> Purse;
```

**And one figure beside each purse, in `books`,** written by its owner whenever he reckons, as a bank writes how much paper there may be (`BookAct::Paper`). The books go on knowing nothing about what is wise: they keep what he said.

```rust
// books
BookAct::Keeps { purse: PurseId, keeps: Coin }
pub struct Over(Coin);                               // can be made by the books alone
impl Books { pub fn over(&self, purse: PurseId) -> Over }   // can_pay less what he keeps
// board
pub struct Plan { .., pub own: Over, .. }
```

Then quays, barns, halls, boreholes, houses, fields and roads ask `books.over(purse)`; `may_spend`, `TreasuryLine::free`, `KEEPS_BACK`, `KEEPS_MONTHS` and the shares of a whole purse go. Of the seven shares for public works two are worth keeping, *seldom* and *often*, now as parts of what is over.

A farm brings as `sure` its wages and rents until its corn is sold, less what its barn will fetch by then: much in June, next to nothing in October. A council brings what goes out until the next taxes. A company brings half a year's upkeep only if its tolls really come by the season.

## Who should go on answering for himself

* **A bank.** What it needs is what *others* may ask of it on any day, and it knows how restless they are. That is another sum with another cost, and it stands in one place.
* **A building site.** It has a plan with an end and knows what each week takes.
* **Seed and hay.** Nobody insures himself against a day that is in the calendar.
* **Old age, a firm's next plant, a line's next piece, a council's school.** Saving for one thing is no fear of lean weeks. They share only the word: laid by, and so not over.
* **The law,** when it says what is left to a debtor or a poor family. It is not their own answer. But the two numbers could be one.
* **A maker's finished shelf,** until somebody has tried the sum there. He keeps wares so that his hands are busy evenly, and not only for fear of being sold out. One number would do for benches and works.

## What makes these faults hard to write again

1. **`Plan::own` is of the type `Over`.** Today 14 places in `building`, `fields` and `knowing` fill it from `can_pay`. The compiler would point at each of them once, and at every new one for ever.
2. **`clippy.toml` forbids `Books::coin` and `Books::can_pay` outside `books`, `banks`, `world` and `cost/purse.rs`,** as it forbids `f64::exp` today. There are 140 such calls in the nine parts. Whoever wants to know what a purse has writes the exception and the reason.
3. **`NotHis` has no default.** Whoever reckons his purse has to say what is bound, laid by and held, if only nought. That would have caught `works/year.rs`, `people/journeys.rs` and `state/build.rs`:235.
4. **A smoke test:** a quarter of a year on a small country. After each payment for a share, a site, a field or a loan the purse still holds what its owner keeps; and no council has less in its chest than it says it has laid by.
5. **`iso-run stores` lists farms, menders, councils and companies too,** weeks kept beside weeks that the sum would keep. Today it knows homes, benches, works and merchants.

## Counted

* **Places:** 59 rows in the four tables above, in all nine parts. 13 ask the shared sum, three of them with a slip in what they hand it.
* **Lines, without comments:** 288 shared ones in `judging/keeps.rs`, `cost/kept.rs`, `cost/ahead.rs`, `cost/saving.rs`. Outside them 508 in the four files of stores and feed, and 577 in the 31 functions named here that I counted, though these do other things too. My guess, not tried: some 200 go and 100 come.
* **Numbers, counted by hand:** 75 that answer this question outside the shared sum, 36 of them given numbers with a name and the rest bare in a rule or a constant beside it (0.3, 0.6, 0.7, 2.0, 90.0). Of goods 10, of families 9, farms 15, works 7, trade 4, building 18, towns 3, state 7, banks 2. The shared sum has 12 (seven in `judging`, five of what a family fears). About 15 of the 75 would be left: a maker's shelf, a month of wages for whoever is hired, when to look for coin and up to where, what counts as too little to walk for, *seldom* and *often*, what the law leaves, months between taxes, weeks of a site, what a founder sets aside.

## In which order

1. **Plain faults, each under 50 lines (lane C):** 3 and 4 first, in an hour. Then 2: `can_pay` for `coin` in four places, and the bench's coin counted into what stays at home. Then 9.
2. **`Over`, for councils and farms only (lane B, half a day).** It mends 1, 5 and 6. For families the figure is on its way: the open branch `purse-builds` posts what homes have beyond their drawer (`GroupLine::to_spare`) and builds houses by it. There `towns/founders.rs`:154 and `PUTS_AGAIN` still take a share of the whole purse, so tell whoever has it; that mends 7. `Over` is the same thought for every purse.
3. **Farms' `sure` in place of `KEEP_WEEKS` (lane B).** It lets a good deal of coin go in October. What was merged today lifted the price level by some ten points, and its builder takes that for the merchants' coin going round again (`keeping.md`; not separated). So weigh the price level too and not only the goals.
4. **Menders, companies and halls.** Then wages before hiring, and the two steps of looking for coin.

I expect the first two to help councils and farms before the harvest, and I promise nothing for people in towns or works.

## Last night's plan, as far as it touches this

* None of the twelve steps asks how much is kept. Step 1 is mostly done (`round.rs`, `together.rs`, `unmet.rs`, `table.rs` are gone; `Answered`, `parts_for` stand in `judging`). Of step 12 the tool is there (`app/alone/without.rs`), the sea is still in. By a look for their names, 2 (`lay_a_lane`, `LOOKS_PAST`), 4 (groups of ten years), 5 (`Pairs`) and 6 (`rivals.rs`) are not begun. I did not check 3 and 7 to 11.
* Step 6 (one sign for all dealers) would let a merchant reckon with what he really got; that is the open line on his outlay (`OPEN.md`, `finds`), and it makes his purse too large until then.
* `board-doors` is right and helps: a purse and its `over` belong beside the questions by purpose.
* `read-same`, *public-works-by-one-door* and *what-a-lender-gives*: still right, and easier with `Over`. *dead-houses-pay* is done (`books/over.rs`). *one-temper* is open.
* `one_store.md` named `KEEPS_BACK_WEEKS`, `OWN_PART`, the week missing in a drawer, banks and councils. All five still stand. Its sentence that merchants *and carriers* go by the sum holds for their coin and not for hay.

## What I did not read

`crates/market` but for searches; `world`, `land`, `matter`, `ways`, `record` and the screens; `facts/`. Of the nine parts I read the files named here where they speak of coin and stores, and reached the rest by search only: births, moving and rooms in `people`; choosing crops, breeding, winter in `fields`; founding and mines in `works`; ways and looking in `trade`; nets, promoters and review in `building`; founding and papers in `banks`; laws and visits in `state`; nearly all of `towns` but streets, founders, lofts and cottages. Of the reports: `read-same.md` and `one_store.md` nearly whole, `keeping.md` and `root-pennies.md` and `root-new-towns.md` in part, the others by search. Of the twelve steps I read the plans and not the searchers' proposals under them.
