# Where does my next pound or my next hour do most?

Read on 28 December 2026 in `D:/WS/isostate-work/merge` (branch merge-1, 5981e88ea). Nothing was built, run or changed. Paths are under `crates/`; `people/stakes.rs:147` means `crates/people/src/stakes.rs`, line 147. Everything said of code I read myself. What it does to a country I did not measure, unless a report is named.

## The answer in short

1. **There is one sum for one outlay, and most use it.** It is `cost::Hope` (cost/lib.rs, "worth"; cost/worth.rs): what it brings in a year, for how long, after what wait, at what patience. `worth()` gives pounds today, `earns_on()` a yearly return. Founders, works, promoters, building sites, bankers, landlords and two of the farm's rules use it. Beside it the same thing is written out by hand with `maths::annuity` 47 times in seven crates, because `Hope` does not ask for the upkeep, the rate or what is one's own.
2. **There is no sum for a purse.** Nobody but three asks "which of all the things that I could do with this pound does most?": a family among the things it buys (`people/purse.rs:309`), a merchant among the wares of one day (`trade/sack.rs:373`), and a council on its yearly list (`state/build.rs:47`). Everybody else is asked by the thing: by the street, the tract, the river, the village, the empty mill, the list that is cried out, or by a weekday. In place of a comparison each of them takes a fixed share of the purse. I count 19 such shares among the givens (0.004 to 0.75, every one of them marked as chosen) and 4 more as bare numbers.
3. **The missing figure exists already and is thrown away.** `judging::divides` tells a family and a works what one more pound would save it in a year, beside its patience (`tight`; people/stores.rs:201, works/stores.rs:94). It is used for how much thread and leather to keep, and for nothing else. The same works then bids for a loom, and for a loan, as if a pound were worth only its patience.
4. **How they rank differs, and it matters as soon as coin is short.** Works, founders, farms with ditches and whoever bores for ore take what is worth most in pounds. Houses, lines by the pencil and councils take what is worth most for each pound. Shares, loans, ground, second dealers and new banks go by a yearly return. Barns and new machines go by a payback. With a full purse all four agree. With a thin one the first way picks the large plan and leaves two good small ones.

My proposal: no system that decides for everybody, which design page 23 rightly forbids, but two small tools in `judging`: an **outlay** that cannot be written without its upkeep, and **one walk through a purse** that takes offers in any form and lays out the next pound where it brings most. Purse-builds has just written that walk for houses (`towns/purses.rs`, `lays_out`, on branch piece/purse-builds), councils have it, and `fields/choose.rs` has it for ground (`fill`). It should be one.

## The table

Verdicts: **S** shared already; **A** the same said again in other words; **R** differs for a reason; **X** differs by accident; **W** wrong.

### Families

| What for | Where | How it is weighed | Against what | |
|---|---|---|---|---|
| This year's living | people/purse.rs:309 `set_worth` | one number, the worth of a coin; each want is bought until the next unit is worth less | all other wants | R, the model |
| Saving | people/purse.rs:226, 467 `put_by` | three years' income, by age and by what can be spared; a saved pound is worth the rest that it buys in 20 years, at the usual 0.10 and not at this family's patience | nothing: neither the bank's rate nor a house nor a share has a say in how much is saved | X |
| Drawer and larder | people/stores.rs:201 | `judging::divides` | all that keeps, and "elsewhere" | S; its answer `tight` goes no further than the larder |
| Shares in works, lines, banks, dealers | people/stakes.rs:116-147 | spare x 0.3 x boldness x (1 - asks / earns) x luck; asks = patience + fear | the other lists, in the order in which they were cried | A: works/found.rs:182 `joins` and building/company.rs:188 `savings` do it again |
| Farmland that is offered | people/stakes.rs:136 | the same, but he asks only 0.45 of his patience | as above | R: a field does not fail |
| Farmland of the hungry | fields/held.rs:831 `sales` | the richest are made to buy, up to a fifth of their purse | nothing; nobody asks them | W |
| Coin lent to neighbours | people/lends.rs:30-51 | some six times a year 0.3 of what is spare, at a rate between what savers ask and his patience, by how much is out already, and fear | the bank's rate | R |
| The bank | people/purse.rs:482, cost/saving.rs | what is over goes there if it is worth the errand | the drawer | S |
| A house in the street | people/roofs.rs:442-490 | price over 60 years at a rate mixed of patience and loan, with upkeep, against the rent and 15 in 100 more; once a year on a day of its own; all that is spare | renting | X: never against a share, a field or a debt |
| A cabin, a mason's house | people/roofs.rs:206, 346-355, 415 | the same sum written a second time, by hours and coin | renting | A |
| A shop of one's own | works/found.rs:147 `own_coin`, people/stakes.rs:147 | the founder's sum; the best-off home puts in all it has | other foundings | R |
| Going on with the shop | people/shop.rs:259-271 | what it brought in a year against the same hours elsewhere **and what the coin in its benches would earn** | everything else | R; the only place that says it in full |
| Lasting things for the home | people/shelf.rs:534, cures.rs:146 | price x (1 / years + 0.10) | other wants | X: the usual patience, not his own |
| Paying off what is owed | nowhere: the one `Settle` in people (purse.rs:493) is the savings book | | | X |

### Hours

| What for | Where | How | |
|---|---|---|---|
| Field, bench, shop, roof, hire this week | people/own.rs:98, making.rs:837 and 1000, shop.rs:220 | one figure, `own.hour`, what one hour more would bring; rest is its floor | S within people. This is what a purse should have |
| The trade of a child, and school | people/learning.rs:160, 216, 392 | pay over a working life, less the years of learning, at his own patience | S within people |
| Another trade | people/learning.rs:441 | the same sum, against his own trade, less a quarter | S |
| Onto the land | people/learning.rs:516 | what farmers have this year against what he has this year, less a quarter; no years, no patience, no price of coming in | W; piece/farm-door is at it |
| Another town | people/moving.rs:111-154 | this year's income there, less the journey spread over 8 years | X: a third answer to the question of the two above |

### Works, founders and firms

| What for | Where | How | |
|---|---|---|---|
| What to found, and where | works/found.rs:186-278, prospect.rs:258 | `Hope` over 30 years at patience **plus fear**, times hopes, less all it costs; the largest worth in pounds wins | S for the sum, X for the ranking |
| The next plan of a works | works/year.rs:262-337 | the founder's sum; the largest worth wins, and if it wants more than 1.3 times his coin he saves and does nothing else | X |
| A machine | works/machine.rs:297 | what it saves x annuity at patience **without fear** | X |
| Coin among leather, looms and bricks | works/market_day.rs:264-268 | by the weight of each in the bill | X: not by what each does |
| Stuff and coin to keep | works/stores.rs:94 | `judging::divides`, gives `tight` | S |
| A loan for the purse | works/market_day.rs:479-503 | up to 1.5 times his patience, whatever `tight` says | W |
| Worn parts | works/year.rs:450-468 | annuity by hand | A |
| Half-built plant: go on? | works/lib.rs:425, building/review.rs:20, and the bank | three owners of one question | A |
| A new way or machine at all | works/taking.rs:249-270, fields/tools.rs:497, knowing/gain.rs:31 | `cost::Gain`: how many times over it pays | S |
| An engineer | works/study.rs:37 | the last one just pays for himself | R |
| Keep, pay lenders, or share out | works/firm.rs:83, masters.rs:170 | half, half and half | X |

### Farms

| What for | Where | How | |
|---|---|---|---|
| Ground among its uses | fields/choose.rs:951 and `fill` | what the last hectare of each leaves is alike; breaking it at own patience | R: the scarce thing is ground |
| Drains, ditches, terraces | fields/choose.rs:1200-1264 | `Hope`, 40 years, largest worth of this **tract**; puts up 5 in 100 of the purse and borrows the rest | X |
| Fishery, pond and other yards | fields/yards.rs:265-289 | `Hope`, 20 years, no upkeep taken off; 10 in 100 of the purse | X |
| Barns | fields/owners.rs:380-399 | (half the rent of its land **plus** upkeep) against half of the farm's own patience; 30 in 100 of the purse | W |
| Beasts to breed | fields/breed.rs:44, week.rs:675 | value kept against value sold, one sum for both sides since 6f060c09f | R |
| Teams | tools.rs:239 `choose`, tools.rs:299 `helper_saves` with week.rs:692 | chosen by the cost of an hour, bought by what one beast saves beside the next best | X: two walks through the same list |
| Lime and dung | fields/choose.rs:1136 | annuity x 0.7 | A |
| Coin among what is wanted | fields/sell.rs:172-189 | 12 in 100 of the purse for each ware | X |
| Woods | fields/forest.rs:82 | the best age to fell, at the owner's rate | R |
| Ditches of the old country | fields/digs.rs:173 | 40 years at 0.05, where a farmer of the game asks 0.10 | X |

### Merchants and banks

| What for | Where | How | |
|---|---|---|---|
| Today's wares | trade/sack.rs:365-373 | gain for each pound, the best first | R, right |
| A new ware or town | trade/looking.rs:60-128 | gain in pounds a week, the largest first, each a third of the purse | X: not for each pound |
| A second dealer | trade/rivals.rs:46-67 | a year's gain less a living, over the coin, against patience and what partners ask | A |
| Shares in a road for its own sake | trade/purses.rs:372, people/stakes.rs, building/company.rs:226 | `cost::would_put_in` | S |
| Which loan | banks/lend.rs:208, 300 | what the pound costs the bank, with risk and fear; the market gives it to whoever bids most | R, right |
| A new bank | banks/found.rs:107-154 | a year's return on its own coin against patience | A |

### Those who build for everybody

| What for | Where | How | |
|---|---|---|---|
| What the town needs first | state/build.rs:47-139 | worth in a year / cost in a year at 0.05 over 30 years; one list, one purse, one thing at a time | R, the pattern to copy |
| Quay, tram | building/parish.rs:109-133, trams.rs:139-164 | worth over 40 years at 0.05 against the bill; begun at once for 40 in 100 of the chest, or else put on the council's list | A |
| Well, river wall, dam, net | building/wells.rs:45-68, walls.rs:282-292, water.rs:112-134, nets.rs:339 | the same, each with a share of the chest of its own (0.33, 0.4, 0.4, 0.3) and never on the list | A |
| Bridge, lane to a neighbour | building/links.rs:410-423, parish.rs:57 | the same **without upkeep** | W |
| A better road, another lane | building/links.rs:453-531 | the same, with upkeep | A |
| A road or airfield of the state | building/promote.rs:206-435 | `Hope` at the rate of a **private** founder | W |
| A railway or canal | building/promote.rs:206-435, company.rs:152-269 | `Hope` at a rate mixed of own and lent; ranked by worth for each pound of cost | R in the rate |
| What the chest may spend | building/prices.rs:53 | for a council: all that lies in it | W |
| The treasury's coin | state/treasury.rs:240, firms.rs:34, building/lib.rs:317 | loans to towns in an order drawn by luck; firms bought by law; a fifth of the chest into one road | X |
| Houses to let | towns/streets.rs:98, 227-341 | `Hope` at a mixed rate, best worth for each pound **in this street** | W; done on piece/purse-builds |
| Flats in old walls | towns/lofts.rs:33-72 | the same, asked by the walls | A; merged into the walk on that branch |
| A new row for an old | towns/streets.rs:401-436 | the new row at the builder's rate, the old at the town's | X |
| A market hall | towns/founders.rs:148-173 | a landlord pays all of it out of half his purse; it brings nothing (`a_year: NONE`) | W |
| A bore hole | knowing/search.rs:178-264 | odds x royalty at the owner's patience, less the hole; up to **all** his coin | W |

## Who looks at one thing only

* **The farm of a town has one purse and ten who draw on it**, each on a day of its own and none knowing of another: a tract for its ditch (5 in 100), a yard (10), barns (30), the river for a wall (40), the thirsty stretch for a dam (40), where there is no council also the village for its well (33) and the neighbour town for a lane (33), a tract for a bore hole (all), each ware on its weekday (12), and whoever hires the hands. The reserve for the wages of the harvest (`KEEP_WEEKS`, owners.rs:145) is held back only from the owners. That this is no small matter the code says itself: with a bank on the first day of new land "the farms borrowed fifteen thousand pounds in a year to dig canals among four thousand people" (banks/found.rs, comment in `open_all`), and the mend was to have no bank.
* **A council** has the right list and is walked past: wells, walls, dams, nets, bridges and lanes are begun out of its chest by the builders' own rounds.
* **A landlord** is drawn by the street, by the empty mill, by the village that wants a hall, and by the hungry who sell a field.
* **A family** meets a house on one day of the year, shares when a list is cried, the attorney six times a year, the bank each month. Whichever comes first gets the coin.
* **A firm** with four works lets the first whose day comes have it.

## What is plainly wrong, and what it does

1. **A barn's upkeep is added to what it brings** (fields/owners.rs:388). Everybody else takes it off. The dearer a barn is to keep, the sooner it is built, and the lender reads the wrong figure in the plan.
2. **What a council has laid by for its waterworks is spent on whatever the builders think of.** `may_spend` holds back the government's reserves and not a council's (building/prices.rs:53), quay, tram, well and wall do not even ask it, and when the coin goes the hall takes it off what it had laid by (state/lib.rs:312, "What it puts into its own building"). A town that saves three years for water can lose a third of it to a well in a week, and its people go on drinking from the river.
3. **A bridge and a lane are judged without upkeep** (building/links.rs:423, parish.rs:57), and the plan tells that figure on. The parish gets bridges that it cannot keep. Known since 27 December (read-same), still so.
4. **The state's own road is judged at a private founder's rate**, 0.07 to 0.10 by what banks ask, where its schools are judged at 0.05 (building/promote.rs:420 has no word for who pays; state/build.rs:32). Fewer roads are laid by the county than its people would gain by.
5. **A bore hole may take all the coin its owner has** (knowing/search.rs:264: `cost <= has`), without fear of loss, and at the keenest bid that anybody made in vain anywhere, before any price that was paid (search.rs:85-90). Of farmed land the owner in the land's book is the farm of the town (people/roofs.rs, head), so this is the coin for the hands. 18,090 dry holes in Stella's last game (read-same).
6. **Landlords are made to buy the fields of the hungry** (fields/held.rs:831), a fifth of the purse at the notary's price, while the same people, asked properly, look at what a field brings (people/stakes.rs:136). They may hold land at a return they would have refused.
7. **A works that knows that one pound more would save it, say, two in a year bids 0.15 for a loan all the same** (works/market_day.rs:503 beside stores.rs:94). It matters where no law caps interest and after a crash, when partners and so banks ask more than that: then it stands still for want of leather beside a bank with coin.
8. **A landlord pays for a whole market hall and nothing says what he has of it** (towns/founders.rs:148-173).
9. **Whoever goes onto the land compares one year with one year** and pays nothing to come in (people/learning.rs:516). Found by the investigators of land-hour; farm-door mends it.
10. **Houses by street** (towns/streets.rs:98, 227). Still so here, mended on piece/purse-builds.

Likely, but read only: a works whose largest plan wants between 1.3 and 2 times its coin saves for it and drops the smaller plans that it could pay for today (works/year.rs:334-337). And those who are asked for coin are told unlike figures: a mill tells what the whole earns (works/begin.rs:234), a canal what is left for its owners after the lender has had his (building/company.rs:269). The same project would look better as a canal.

## The one answer

Two tools in `judging`, since they hold nothing, look nothing up and never ask who is asking. `cost::Hope` moves there and becomes the first of them (59 lines; `cost` gives the name on, as today).

```rust
/// Something that takes coin now and brings some later. There is no way to write one without saying what it takes to keep up.
pub struct Outlay { coin: f64, brings: f64, keeps: f64, wait: f64, years: f64, scrap: f64 }
impl Outlay {
    pub fn new(coin: f64, brings: Brings) -> Outlay;           // Brings { gross, keeps, wait, years, scrap }, every field named
    pub fn worth(&self, asks: f64) -> f64;                     // pounds today, less what it costs
    pub fn each_pound(&self, asks: f64) -> f64;                // 1 just pays
    pub fn a_year(&self) -> f64;                               // the return, for lists and lenders
}

/// What a pound of his has to bring in a year before he parts with it.
pub struct Asks { pub patience: f64, pub fear: f64, pub tight: f64, pub owes_at: f64 }
impl Asks {
    pub fn own(&self) -> f64;                                  // (patience + tight).max(owes_at) + fear
    pub fn with_a_lender(&self, part: f64, at: f64) -> f64;    // the mixed rate of houses and lines, once
}

/// The next pound where it brings most: takes the best offer, asks its maker what one more would bring, and goes on until none pays
/// or `free` is laid out. `most` is the largest part of it that goes into one thing.
pub fn lays_out(free: f64, most: f64, asks: &Asks, first: &[Outlay], next: impl FnMut(usize, f64) -> Option<Outlay>) -> Vec<(usize, f64)>;
```

`tight` is what `divides` gives already. `free` is what is left when the drawer, the wages of the coming weeks and what was laid by are taken off: `GroupLine::to_spare` on piece/purse-builds for families, `Works::free - keeps` for firms, coin less `KEEP_WEEKS` for farms, coin less `laid_by` for councils. A question of years for hours (another trade, the land, another town) needs a third, and it is `people/learning.rs:160` `ways` with a price of coming in and a journey: `better_life(now, then, coming_in, wait, years, patience)`. That stays in `people`, for nobody else asks it.

### How the faults become hard to write again

* **Upkeep.** `Plan` (board/calls.rs:172) takes an `Outlay` in place of two bare coins, `cost` and `a_year`. Its only maker wants `keeps`. Barns, bridges, lanes and yards would not compile until somebody had written the figure in the right place.
* **Coin that is spoken for.** A plan's own part is a `Free`, a figure that only the owner's part can make (`people`, `works`, `fields`, `state`), posted on the board beside his purse. `can_pay(purse) * 0.4` then has the wrong type. This ends 2 and 5 and the day-by-day draws on the farm.
* **A test**, in the smoke tests: for every plan of a year, was there on the same evening another offer of the same owner that would have brought more for each pound? It prints the worst ten. It would have shown the lanes and the streets in the first year. And a cheap one: `maths::annuity` is called in none of the nine parts.

### In which order

1. The plain faults 1 to 5, some 30 lines, lane C each. They do not wait for anything.
2. `Outlay` and `Asks`, and the 47 annuities one crate at a time with today's numbers. Same history but for the faults.
3. `tight` into what works bid for looms and for loans. A few lines; weigh it alone, since it is the one step here that may bring more machines and more hands in works.
4. **The farm's purse**: ditches, yards, barns, walls, dams, wells, lanes and holes become offers on one list, and the farm walks through it once a month. This is where most coin is drawn by things today, and where 4 bare numbers and 6 shares go.
5. The council's list takes in walls, dams, wells, nets, bridges and lanes (read-same, public-works-by-one-door, still open: the list holds quay and tram).
6. The family's walk: house, share, field, loan and its own debts on one day, after purse-builds and farm-door are merged. Houses to let use the same walk, so `towns/purses.rs` gets shorter by its loop.

## Who should go on answering for himself

* **What a family wants, and hunger before all.** One set of wants for everybody was tried and more people went hungry (design page 23). Whoever has no roof or no bread does not compare.
* **Ground among crops** and **woods**. The scarce thing there is the hectare, and `fill` and `woodman` are the right sums for it.
* **A merchant's day.** He turns his pound over in weeks, and gain for each pound today is the same answer without years.
* **Banks.** What a pound costs them is made of savers, owners and fear, and the market finds who gives most for it. That is the one place where all borrowers really stand in one row.
* **What a law orders.** It is built whether it pays or not.
* **Beasts to breed.** The young, and what the neighbours' young will do to the price, fit into no outlay.
* **How far away an end is** may stay with the thing: a ditch lasts 15 years and a house 80. What should go are guesses about the owner in its place (30, 40, 30, 60, 60, 40, 20 years).

## Counts

| | Today | Left |
|---|---|---|
| Places that weigh an outlay or a change of life | some 60, in ten crates | the same who ask, but two sums and one walk |
| Functions in which it happens | 145, with 4,640 lines (counted by a script over the functions named here). Most of these lines say what the thing is and stay | I guess 300 to 400 lines fewer, after some 120 new ones. Not tried |
| `annuity` by hand in the parts that decide | 47 lines, beside 31 lines with `worth`, `earns_on` and the like | 0 |
| Numbers | 56 givens and some 14 bare ones: shares of a purse, least own parts, years, patience and its spread | some 30: about 30 go with steps 2 to 6, another ten with what-a-lender-gives |

## What of the lists of last night is done

* **Done:** step 1 (b00ee7611, with `judging::Answered`, `parts_for`, `how_many_fail`), step 3 (usual region), the tool of step 12 (`iso-run without`), group-shares, the first day's own crate, and one-employer (cost/hiring.rs and cost/roll.rs: what an hour is worth stays with each, as I propose for a pound).
* **Still right and still open:** what-a-lender-gives (works/prospect.rs:243 counts on half; building/given.rs:32-70), public-works-by-one-door, one-temper (`Habit::draw` in building begin.rs:330, company.rs:487, menders.rs:556, since.rs:394; trade founding.rs:97, rivals.rs:50; and fields/prices.rs:34, so the farm of a town has one patience for its ditches and another, the usual, when the builders ask for its wall), when-to-give-up, and step 11's first half, which is the same question asked at the end: an idle works against what its scrap would bring.
* **Not begun in this copy:** steps 2, 4, 5, 7, 9 and 11 (`lay_a_lane`, `BORN_WITHIN` 10, `Pairs`, the hall's founder, `Step::Fold` without scrap all stand). I did not check 6, 8 and 10 in the code.
* **I differ from read-same in one point.** It would leave the number of years alone because it changes little at ten in a hundred. That holds at 0.10. At the 0.05 of councils and the 0.04 of estates 30 years and 60 differ by a quarter to a third (15.4 and 18.9 years' income; 17.3 and 22.6).

## Not read

`fields/open.rs`, `lay.rs`, `held.rs` but for rents, sales and `would_hold`; `trade/carrier.rs` but for what a beast saves and what it pays out; `people/couples.rs`, `servants.rs`, `patrons.rs`, `studies.rs`; `building/company.rs` from line 470 and `promote.rs` from 600; `banks/papers.rs`, `worth.rs`, `fail.rs` but for heads; `state/relief.rs`, `would.rs`, `laws.rs`; `works/demand.rs`, `begin.rs`, `week.rs` but for what is cited; `first_day` only by search: it takes the usual patience and decides nothing about outlays that I found. Of purse-builds I read the door and the walk of `towns/purses.rs`. I did not read the other four questions' pages, if there are any.
