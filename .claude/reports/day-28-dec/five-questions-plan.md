# One plan out of the five questions

The architect, 28 December 2026, evening. Read in `D:/WS/isostate-work/merge` (merge-1, 5981e88ea) and, for what is under way, in the five open branches `piece/purse-builds`, `farm-door`, `first-corn`, `cloth`, `first-canal`. Nothing was built or run. Paths are below `crates/` and `src/` is left out: `works/month.rs:136` is `crates/works/src/month.rs`, line 136. Lines cited here I have opened myself. What a step does to a country is a guess unless a report is named, and so is every count of lines that go or come.

## Is it right to share the questions and not the structure?

**Right as far as it goes, and it covers a third of what went wrong today.** Take the managing session's own nine faults and ask what would have stopped each:

| Fault of 28 December | What it was | Would one shared answer have stopped it? |
|---|---|---|
| Farms bid against their own bid of last week | `judging::would_pay` WAS the shared answer. The wrong figure went in: an offer, one's own among them, where a price was meant | no |
| Last year's price was that of its last crumb | one figure, made in one place (`world/wares.rs`), and made wrong | no |
| Payday reckoned with coin that was only promised | what a figure means: promised is not had | no |
| Five rules for what to ask for a heap | one question, five answers | **yes** |
| A shop room bid for without end | one question, several answers | **yes** |
| Oxen chosen by one sum and bought by another | the same | **yes** |
| Houses built by street | the thing was asked and not the purse | no |
| Wages talked over every seven years | a round asked within a round | no |
| A farm taken over for nothing | an act without a price | no |

So three of nine. My view is that **four kinds of thing should be shared, and people never**:

1. **Questions**, where the answer is a sum over what the asker brings. This is what stands in `judging` and `cost`, and it works. Keep it as it is and make no base for families, firms and banks. The managing session is right there.
2. **Words.** A figure that others read has to carry its meaning in its type: an offer is no price, a purse is not what is over in it, what a plan brings is not yet less its upkeep. All five readers found, each in his own field, that the shared sum is there and gets the wrong thing handed in (keep: 13 of 59 places ask it, three of them with a slip in what they hand over; worth: three different figures go into `would_pay`). A shared function does not help against that, and three small types do.
3. **What an owner says of himself.** Two of the five questions cannot be answered in one place in this program, whoever writes the function. What a family could do with its next pound is known to `towns` (a house), `works` (a shop), `people` (a share), `fields` (a field, a barn) and `knowing` (a hole), and none of these may know another. One list for a purse would need somebody above them who decides for everybody, which design page 23 forbids. But whoever has something over needs only say two things for all to see: how much of his purse he does not keep for anything, and what he asks for a year of it. Everybody who would draw on it goes by these two, and then what is chosen agrees without anybody comparing. The readers want `tight` (what a pound more would save) in every such sum; it is not needed there, for `judging::divides` gives nought to whoever has more than he keeps (`judging/keeps.rs`, `divides`), so coin that is over has no `tight`.
   The board has this form already: `gone_since(who)`, `goes_on(who)` and `temper(who)` are questions that any owner answers, in one `match` (`board/pages.rs:227`, `:244`, `:261`). `keeps` is the next.
   **That this is the missing piece was shown again this evening.** `farm-door` puts `GroupNow::spare` on the board, `purse-builds` puts `GroupNow::to_spare` there, both "pounds that its homes have beyond what each keeps in the drawer", and `first-canal` goes on guessing the same from six months of income (`building/company.rs`, `to_spare` with `KEEPS_BACK`). Three branches, one evening, one figure. When they are merged only `to_spare` should stay.
4. **Things that are one and the same thing.** Not an agent, but what stands in several agents' books: the list of hands in somebody's pay (`cost::roll::Roll`, shared since this noon by works, builders, menders, carriers, halls, banks and farms, and no fault came of it), what a household remembers (`people/memory.rs`), whoever has ended (`books/over.rs`). The share in something that has several owners is the next and the last I see. Read-same found it last night, and it is still written nine times.

A sixth thing the readers found belongs to none of these and is the easiest to say: **a thing is visited, and somebody with a purse decides.** Streets, roads, rivers, villages, cold mills and single works ask purses that they do not own. `purse-builds` turns that round for houses; step 7 does it for councils and step 15 for firms.

## What I would do if only five steps were done

Steps 5 and 6 (plain faults, no waiting), 8 (what is over), 3 (an offer is no price) and 10 (what a lender gives). For Stella's goals I expect most from 10 and 15, against faults most from 3 and 8, in lines most from 4.

## The steps

Lanes as in `BUILDERS.md`. Every B step is weighed on top of the one before it, by `tools/prove.sh --weigh`, and beside hands in works also by what homes use and what an hour makes (`iso-run worth`), since hands alone misled last night.

| | Step | Lane | Files | Beside which |
|---|---|---|---|---|
| 1 | Touch a figure and see who answers (`iso-run nudge`) | A, tool | app/alone, one door in world | all |
| 2 | The board by who writes it, and its small doors | A | board, one-liners in nine crates | nobody |
| 3 | An offer is no price, and five names for a price | A | the same | nobody, same builder as 2 |
| 4 | What has several owners is one thing | A | cost, works, trade, building/company+menders, banks, fields/owners, people/stakes+shop, state/firms | 1, 7, 9 |
| 5 | Plain faults of works, families and farms | C | works, people, fields | 1, 6; now |
| 6 | Plain faults of the state, builders, news and ore | C | state, building, knowing, world, banks/found | 1, 5; now |
| 7 | What a town builds goes through its council | B | building, state, board, towns (one line) | 4, 9, first half of 10 |
| 8 | What is over says its owner | B | board, building, fields, towns, knowing, state, works, people/telling | 9, 15 |
| 9 | Whoever leaves takes what is his, and what is owed on it | B | people, world/check | 4, 7, 8, 10, 14, 15 |
| 10 | What a lender gives, asked by whoever builds | B | cost, banks, works; then building | 7 or 9 at first, then 9, 14 |
| 11 | What a loan costs, what it is worth, and one temper | B | towns, works/market_day, trade, fields, people, state, building | 9, 15 |
| 12 | The odd prices come over, one by one | B | one-liners in nine crates | 9 |
| 13 | A house and a field have one worth | B | cost, towns, people/roofs, building/ground, banks, fields/estates | 14, 15 |
| 14 | A farm keeps coin for the harvest and not for the year | B | fields | 9, 10, 13, 15 |
| 15 | A firm thinks once a year of all it has, and the owner alone judges a site | B | works, building/review, banks/papers | 8, 9, 11, 13, 14 |
| 16 | Who owns a farm or a carrier goes along with it | B | books, fields, trade/founding, banks/found | 9, 15 |

**In waves.** At once, beside what is running: 1, 5, 6. In the quiet stretch: 2 and 3 by one builder alone, then 4. Then 7, 9 and the first half of 10 side by side. Then 8 with 15. Then the second half of 10, 11, and 14 after 11. Then 12, 13 and 16, of which 12 goes alone or with 9, because it has a line in nearly every crate.

---

### 1. Touch a figure and see who answers

Lane A, a tool. No line of the economy changes.

*Why.* 88 chains of price figures were found by reading, and nobody can say which of them move anything. Types will catch an offer taken for a price. They will not catch a decision for thirty years that goes by the last market. A test can.

*What.* `iso-run nudge`: lives a small country for some months, keeps it (`World::keep`, `World::fetch`, `world/lib.rs:345`), and wakes two copies. In one of them one figure of the board is changed. Both act on the same day without anything being carried out (a small door in `world`, `would_do(&mut self, touch) -> Tray`, beside `World::day`; `Parts::act` takes a look and trays and nothing else), and the trays are laid side by side: whose bids, asks, plans, wages and loans moved, by how much, by kind of owner. Since only few decide on any day, do it for 28 days on end with the same touched board, in both copies alike. **Try first whether that is sound**, for parts remember when they last did a thing; if it is not, touch and act on 28 evenings of one life.

Two nudges to begin with. *Crumb*: at the last market of a good a hundredth of the usual was sold at a hundred times the price; make the line as `world/wares.rs` would make it. Nothing that is decided for longer than a week may move by more than a hundredth. *Echo*: what somebody offered in vain last week for a good, ten times over. No bid for that good may move.

Print the worst twenty. As a smoke test it fails when somebody new appears on the list; the names of those who stand on it today are written beside it, each with its reason or with the number of the step that takes it off.

*Files.* `app/alone/nudge.rs` (new), `app/alone/smoke.rs`, `world/lib.rs`, `world/day.rs`.
*Takes out.* Nothing. Some 200 lines more, all in tools. The very good reason: it turns reading 88 places into measuring them, says which part of step 12 is worth lives, and stays.
*Proof.* It finds, in the program as it stands, wages talked over (`works/month.rs:136`), a step let go cold (`works/year.rs:227`) and the bore for ore (`knowing/search.rs:85`), and no more after steps 5 and 6.

### 2. The board by who writes it, and its small doors

Lane A, alone. `tasks/board-doors.md`, parts 1 and 2; still right, nothing of it is done.

*What.* (a) `board/pages.rs` (1,977 lines, 270 commits since 20 December) is cut into one file for each part that writes there, with the table of who writes what in `mod.rs`, which gives all names on. A move in one commit. (b) `Board::line(town, ware) -> Option<&WareLine>` with the check for a town that was founded today, and the copies go: `works/sums.rs:19`, `trade/common.rs:424`, `banks/worth.rs:32`, `building/prices.rs:9`, `fields/prices.rs:20`, `cost/town.rs:93`, `state/lib.rs:173`, `knowing/lib.rs:100`. The two that hand out a copy of the whole line (works, trade) take the reference. (c) `Board::knows_all(town, &[IdeaId])` for the five helpers (`building/prices.rs:39`, `fields/prices.rs:28`, `works/sums.rs:75`, `state/build.rs:151`, `cost/town.rs:285`) and the 16 places that write it out. (d) The trade of whoever has learnt nothing is looked up by hand in some twelve places of the economy (`usual_for.contains(&Task::Hauling)`): put it into `facts::Find` as `common`. (e) Move `trade/shops.rs` and `people/stands.rs` to the program that asks; it is what is left of step 1 of the old plan.

*Files.* `board/pages/*`, `board/lib.rs`, `facts` (one field), one-liners in cost, works, trade, banks, building, fields, state, knowing, towns, people.
*Takes out.* Some 80 lines and 13 helpers; 170 lines leave the economy for the tools.
*Proof.* `tools/alike.sh`.
*Mends.* Nothing today. Every builder who adds a figure stops clashing with every other.

### 3. An offer is no price, and five names for a price

Lane A, same builder as 2, right after it.

*What.* (a) `pub struct Offered(Price)` in board. `WareLine::turned_away`, `use_offer` and `users_offer` get that type, and `judging::would_pay(most: Option<Offered>, was: Option<f64>)` takes it. There are only 17 readers in the economy and some 25 in board, world, market, record and the tools. `price.or(turned_away)` then does not compile. Where one is read as a price today it says so with a word that is ugly on purpose, `as_if_paid()`: `works/sums.rs:59`, `people/making.rs:815`, `people/working.rs:267`, `works/market_day.rs:216`, `building/traffic.rs:244`, `towns/streets.rs:194`, `banks/found.rs:121`, `knowing/search.rs:85`; and `cost/ahead.rs:85`, which has its reason beside it and keeps the word. Each of the others is a line of step 6 or 12.
(b) Five names on `WareLine`, each with exactly the order that it has today: `today()` price, next (11 places by my search); `went_for()` going, price (is there; 7 more places write it out); `lately()` going, price, slow (what is meant by most who write price, slow); `for_years()` long, slow (7); `seen()` (is there). Replace crate by crate. An order that fits no name stays a chain, and is written into a list at the end of the treaty *Which price to go by* (104) with its place. The commonest odd one is price, else slow, 14 times.
(c) A line in the smoke tests that counts the chains outside `board` and fails when there are more than on the list.

*Do not* close the fields of `WareLine`. The figures are read some 260 times in the economy by a rough search, chains among them, and most of the single ones (`.price.is_some()`: is it sold here?) are right as they are.
*Files.* board (page of wares), judging/lib.rs, one-liners in all parts, world/wares.rs, world/market_day.rs, market.
*Takes out.* Some 30 of the 88 chains have a name; the others stand on one list, and step 12 brings most of them over. Lines about even.
*Proof.* `alike.sh`.
*Mends.* Prevents what four kinds of buyer have done since 24 December: gypsum at 342 pounds, rye at 1,000, reindeer that nobody has, for which farms hoped for 25,777 pounds a hectare and more, ore by the maddest bid.

### 4. What has several owners is one thing

Lane A. The still open half of read-same, *house-with-owners*; winding up is done (`books/over.rs`).

*What is written how often.* A share is written down in nine places: `works/begin.rs:640`, `trade/purses.rs:403`, `building/company.rs:362`, `building/menders.rs:337`, `banks/till.rs:361`, `fields/owners.rs:355` with `:360`, `people/stakes.rs:183`, `people/shop.rs:392`, `state/firms.rs:105`. Owners are paid in seven: `works/firm.rs:88-93`, `trade/purses.rs:301`, `building/company.rs:349`, `building/menders.rs:352`, `banks/till.rs:335`, `fields/owners.rs:214`, `trade/carrier.rs:1002`. A list that did not fill is given back in three: `works/begin.rs:462`, `building/company.rs:565`, `banks/found.rs:183`. All others end and one has all: `works/ending.rs`, `trade/founding.rs:449`, `building/company.rs:761`. And who has what nobody owns: `works/firm.rs:202`, `trade/purses.rs:428`, `building/company.rs:383`, `banks/till.rs:343`, `fields/owners.rs:345`, `banks/fail.rs:380`.

*What.* A file `cost/owners.rs` beside `roll.rs`, which is the example to follow. It holds nothing.
```rust
pub fn share(key: Key, of: Party, purse: PurseId, to: Party, to_purse: PurseId, parts: u32, day: Day) -> Deal;
pub fn pays(look: &Look, of: Party, purse: PurseId, coin: Coin, tray: &mut Tray) -> Coin;      // the merchants' form: it mends a share whose purse is gone
pub fn gives_back(look: &Look, of: Party, purse: PurseId, came: &[(Party, Coin)], parts: u32, why: Why, tray: &mut Tray);
pub fn all_to(look: &Look, of: Party, purse: PurseId, to: Party, key: Key, tray: &mut Tray);
pub fn of_the_place(look: &Look, town: TownId, likes: impl Fn(&GroupLine) -> f64, how: Falls, luck: Chance) -> Vec<(GroupId, u32)>;  // by luck to so many, or to all by weight
```
Move the code there, one crate a commit, with the keys, the order of the acts, the reasons and the parts as they are. `every` is 30, 91 or never in the nine places; by my reading of `books/deal.rs` (`when`) nobody reads it for a share, so it can be one; `alike.sh` will say. Menders pay by `Pay` and not by `Settle`, and that stays.
*Files.* As above; none of them is touched by an open branch but `building/company.rs` (first-canal), `people/stakes.rs` (purse-builds, farm-door).
*Takes out.* Of some 380 lines some 130 stay: 200 to 250 fewer. Three numbers.
*Needs.* 3 (it reads the board), 5 (which has `works/begin.rs` and `fields/owners.rs` open).
*Mends.* Nothing today. Owners paid once in seven months was a fault of two copies out of seven; a failed house given away for nothing is mended in one of three.

### 5. Plain faults of works, families and farms

Lane C, a commit each, weighed once together. None of these files but `roofs.rs` and `making.rs` is open in a branch. Can begin now.

1. `works/month.rs:134-136`: a job is moved half of the way to the LAST MARK and passed over where nobody was hired last week, so an overseer in a small town is not asked to stay and his year runs out. Ask `cost::hiring::comes_for`, which always has an answer.
2. `works/begin.rs:255`: a new partner's parts go by worth before debts. Take `f.owes` off, as `firm.rs:145` does.
3. `works/year.rs:267`, `:397`: coin owed for goods this month counts as one's own. `w.spare(look)` for `w.free(look)`.
4. `works/begin.rs:445`, `works/refit.rs:137`, `works/prospect.rs:825`: whoever buys a closed works takes over its loans, unpaid wages and bills (`passes_to` changes only the firm), and the seller has the full price. The seller gets what is asked less what stands on it, and the buyer's bill has the larger of the two.
5. `works/open.rs:190`: the name of a works of 1750 leaves out the way of making, so two ways of one good in one town are twins, with one temper, one weekday and one day for everything large, and so are their firms. `.and(facts.recipes[recipe].key.0)`.
6. `works/refit.rs:104`: a mill that has become homes stays on its firm's list, so the firm never ends and pays on for the ground. Strike it out and give up the ground.
7. `people/shop.rs:246`: the bench's coin is taken off twice, for `last_coin` is without it already (`people/purse.rs:111`).
8. `people/journeys.rs:190`: whoever goes to another town for a clock takes the yarn money along. `buying::keeps_back`, of which this line is a copy without its first part.
9. `people/buying.rs:61`, `people/making.rs:1309`, `people/journeys.rs:191`, `:228`: bids go by `books.coin`, though savings can be spent at the stall (`books/desk.rs:141`) and treaty 284 says `can_pay`. Look whether the market takes them; a smoke test with a weaver whose yarn money is at the bank.
10. `fields/owners.rs:388`: the upkeep of a barn is ADDED to what it brings. Take it off. The bank reads this figure too.

*Takes out.* Two lines of rule, no number; about even. *Mends.* As said, all ten. *Watch.* 5 changes the luck of every works of 1750, so it goes in last and by itself; 10 means fewer barns.

### 6. Plain faults of the state, builders, news and ore

Lane C, a commit each. Can begin now; items 4 to 6 on top of `piece/first-canal`, which has `links.rs`, `promote.rs` and `traffic.rs` open.

1. `state/relief.rs:60`: the overseers have a weekday of their own by the head of the file, and `look.turn(.., 7, ..)` draws another one every week. They bring bread for a week and may come again after thirteen days. `key % 7`. Weigh hunger by itself.
2. `state/lib.rs:311-312`: whatever a council pays into a building comes off what it has laid by for its school. **Take the two lines out.** By my reading they are never right: when its own house is begun `laid_by` is nought already (`state/build.rs:260`, `:292`, and `:184` for the town's own wish), so the only payments that this line ever finds are those for something else, among them the quay for which the town had saved separately.
3. `state/build.rs:235`: the council begins a house with coin that lawyers' fees are held for (`Hall::held`). Take it off as `at_hand` does.
4. `building/links.rs:417-423`: a bridge is judged without its upkeep, and tells that figure on. Off, as in `better_it` below it.
5. `building/promote.rs:420`: `hope` does not know who pays, so the state's road is judged at a private founder's rate. `PUBLIC_WAITS` where the payer is the state.
6. `building/trams.rs:113`: a tram is known by its place in the list, and gets another yearly day when one before it goes. By its first link, as buses are.
7. `knowing/search.rs:85`: the price of ore is the highest bid of any one town, before any price that was paid. Per town `judging::would_pay`, then the mean by what each lacks.
8. `knowing/seen.rs:56-59`: the price of a good is that of whichever town was counted last, and turnover is a month's amount times the last mark. Keep pounds and amounts added up by town, as `all` beside it does, and read `went_for()`.
9. `world/wares.rs:399`: a month's amount times the last mark. `went_for()`.
10. `banks/found.rs:122`: interest in coin beside savers and partners who reckon in what coin buys. Take `cost::dearer` off.

*Takes out.* Two lines of rule; about even. *Mends.* As said.

### 7. What a town builds goes through its council

Lane B. Replaces read-same's *public-works-by-one-door* and the third paragraph of old step 2. After `first-canal`.

*What is.* A council thinks once a year of all it could have and saves for the best by one measure (`state/build.rs:47`, `think`), and that is the best evening anybody has in this game. Only quay and tram come to it, and these only when the chest is too thin today. Before that quay, tram, wall, well, bridge, better road and lane each take a share of the whole chest on a day of their own: `building/parish.rs:112`, `trams.rs:142`, `walls.rs:288`, `wells.rs:67`, `links.rs:584`; houses in its name `towns/streets.rs:244`. What is laid by for a school lies in that chest, for `prices::may_spend` (`building/prices.rs:53`) knows of such coin only for the government.

*What.* Whoever finds that something would pay for a town with a council writes it on the list and begins nothing. `TownWorkWhat` gets `Road(LinkId)`, `Wall(ReachId, bool, Option<VillageId>)` and `Well(VillageId)`. `would_have` and `go_ahead` (`parish.rs:28`, `:37`) are the two functions that are left; `go_ahead` draws the thing up afresh at today's prices, as it does now. The council keeps its yearly evening for its own services. **But it must not be left with one work a year**, which is what `hall.own` allows today, or a town of ten villages gets its wells in a decade: when a work is begun, and at each monthly meeting without a wish of its own, it takes the best that stands on the list and pays. What it puts up is `PUT_UP` of the bill, the one number that stays, and the rest is lent on its rates.
The parish's yearly search for a lane goes (`parish.rs:57`, some 50 lines): old lanes lie there from the first day, a new town is tied to its neighbour on its first day (`hearing.rs:60`), and a link that is bad is on the list. Look with `iso-run ways` whether two neighbours are without any way after ten years.
Where no council stands the farms go on paying, as today, until step 8.

*Files.* `building/{parish,trams,walls,wells,links,prices,given,hearing}.rs`, `state/{build,council,given}.rs`, the council's page of the board, one line in `towns/streets.rs` or `towns/purses.rs` (a council's houses: the same list, or `Hall::for_others`).
*Takes out.* `QUAY_PUTS`, `QUAY_LEAST`, `PUBLIC_LEAST`, `COUNCIL_PUTS`, and `PARISH_PUTS`, `WALL_PUTS`, `WALL_LEAST` as far as a council is meant; the lane; some 60 to 100 lines net.
*Mends.* A town that saves three years for water no longer loses a third of it to a well in a week; bridges that cannot be kept.
*Weigh.* The usual, and wells, walls, quays, made roads and schools that stand after ten years, floods, the rate.
*Risk.* Fewer works because each has to wait. Then the council should think monthly, and no share should come back.

### 8. What is over says its owner

Lane B. After 7, or councils would build nothing until it is in.

*What is.* Only the books know what a purse can pay, and they know nothing of what it is for. So whoever draws on somebody else's purse takes a share of all of it: `fields/choose.rs:1264` 0.05, `fields/yards.rs:289` 0.1, `fields/owners.rs:389` 0.3, `fields/held.rs:840` 0.2, `building/walls.rs:288` and `water.rs:134` 0.4, `building/nets.rs:339` 0.3, `links.rs:613` 0.6, `lib.rs:317` 0.2, `towns/founders.rs:154` 0.5, `towns/streets.rs:421` 0.75, `building/company.rs:217` six months of income, `knowing/search.rs:193`, `:264` all of it. A farm builds a barn in June out of the wages of August, though its hedges wait for just that coin (`fields/week.rs:868`); a hole may cost a family its bread.

*What.*
```rust
/// Coin that somebody does not keep for anything. Nobody but he can say so.
pub struct Over(Coin);
impl Over { pub fn at_most(self, pounds: f64) -> Over;  pub fn coin(self) -> Coin;  pub fn laid_by_for_it(coin: Coin) -> Over; }
impl Look<'_> { pub fn over(&self, who: Party, purse: PurseId) -> Over; }
```
One `match` on the board, as `gone_since` is: a family by `GroupNow::to_spare`, the government by `TreasuryLine::free`, a council by a figure beside it (`Hall::for_others`, `state/hall.rs:214`), farms by one (purse less what `fields/owners.rs:172` reserves), works and firms by `masters::over` (`works/masters.rs:157`). Never more than `can_pay` of tonight. **Whoever has said nothing has nothing over**, so an owner that somebody adds and forgets builds nothing, and is found, in place of being plundered. `laid_by_for_it` is for what a council has saved for the very thing.
`Plan` (`board/calls.rs:172`) then takes three words that cannot be forgotten, all in this one step since it touches every maker of a plan (some 16): `own: Over`, `brings: Coin`, `keeps: Coin`, with `a_year()` for whoever reads the difference. Barns, yards and halls say what they take to keep.
Then every place above asks `look.over(..)` and drops its share. How much of what is over goes into one thing is asked of families alone (`INTO_ONE`, times how bold they are). The richest are no longer made to buy the fields of the hungry (`fields/held.rs:831`): it goes up as `Call::GroundForSale` like any other field, and who wants it answers (`people/stakes.rs:136`).

*Files.* `board/{lib,calls}.rs` and three pages, `building/{prices,walls,water,wells,links,nets,project,lib,company,given}.rs`, `fields/{owners,choose,yards,held,given}.rs`, `towns/{founders,streets,given}.rs`, `knowing/search.rs`, `state/hall.rs`, `works/hear.rs` or wherever it posts, `people/roofs.rs:376`.
*Takes out.* `may_spend`, `NET_PUTS`, `LINE_PUTS`, `COUNTY_ROAD`, `COUNTY_PUTS`, `PARISH_PUTS`, `WALL_PUTS`, `KEEPS_BACK` (builders'), `PUTS_IN`, `PUTS_AGAIN`, `INTO_GROUND`, and the bare 0.05, 0.1, 0.3, 0.2: some fourteen numbers for none. Lines about even.
*Mends.* Barns out of harvest wages, holes and halls that cost a family its bread, land that people are made to buy.
*Test.* A quarter of a year on a small country: after each payment for a site, a field, a share or a loan the purse still holds what its owner said he keeps.
*Risk.* Ditches and barns may be put off in poor years; land under the plough and harvests have to be watched.

### 9. Whoever leaves takes what is his, and what is owed on it

Lane B. After `farm-door`, which has written the half about beasts and ground (`people/farms.rs`, `leaves`) and is the first caller.

*What is.* Ways to leave a household are ten bundles made by hand, eight of them out of `Pass::from`, which leaves goods, promises, houses and homes empty without a word (`people/passing.rs:95`). So whoever rests stops because rents and shares would keep him (`learning.rs:564`) and leaves them behind (`:590`); whoever moves counts them as income in the new town (`moving.rs:143`, `:187`) and takes coin alone (`:330`); and a house goes to an heir, to who changes his trade or rests and to who goes with his land, while the loan on it stays with those who no longer have it (`passing.rs:528-533`; loans at `roofs.rs:501`, `:577`, `mortgages.rs:53`).

*What.* First, an hour, a check in `world/check.rs`: every loan on houses, a field or a shelf stands on something that the debtor holds. As a count at first, so that somebody says how many there are; nobody knows. Then one function, `fn takes(ctx, g, part, luck) -> Belongings { coin, deals, houses, ground, .. }`, asked by the dead, who changes his trade, rests, moves and goes with his land: his part of the coin, shares and loans each whole by luck as `hand_down` does it today, houses likewise, ground and beasts by `farms::leaves`. `Pass` loses `from`, and nobody writes `..`; the compiler then shows every hole, as `people/memory.rs` did for what is remembered. Last, in `hand_over`, for every house that goes: of the loans on that street so many go along as houses go (`BookAct::TakeOver` is there and is used for leases), and likewise a loan on ground.
Children who leave home take what they take today.

*Files.* `people/{passing,learning,moving,along,life,studies,farms}.rs`, `world/check.rs`.
*Takes out.* Eight half bundles for one; some 40 lines net. No number.
*Mends.* Old people who lose their income on the day on which they retire on it; households that pay for a house in which others live; lenders who can never take what they lent on.
*Watch.* Who rests and who moves (more of both, I expect), savings of the old, the poor rate, land and houses held from another town.

### 10. What a lender gives, asked by whoever builds

Lane B, its first commit A. Replaces read-same's *what-a-lender-gives*, read-parts' *ask-the-lender*, `said_once` part 3.

*What is.* A bank knows by sources what a thing fetches in a hurry (`banks/given.rs`, nine `HASTE_`) and lends by that (`banks/lend.rs:128`). Those who build guess: `LENT` 0.5 for works whatever banks do (`works/prospect.rs:243`), `LENT_AT_MOST`, `OWNERS_PUT` and a second copy of the bank's sum for lines (`building/company.rs:141-169`), `NET_LEAST`, `OWN_LEAST` in towns. How long a building lasts stands twice (`banks/worth.rs:119`, `building/bill.rs:162`). In Stella's last game 62 of 100 plants for more than 10,000 pounds were given up half built.

*What.* A: move `haste`, `broken_up`, `lent_on`, `plan_haste` and one `life` with their numbers from `banks/worth.rs` into `cost/lent.rs`; banks call them there. B: `cost::lends_on(look, town, what, bill, hope) -> f64`, pounds: the least of what the thing would bear (`pledge_worth` less haste, by the court and by how much banks lend on such things today) and what is there to be lent (`lent_to_one`, and what neighbours lent there of late; of 57,666 loans at the end of her game 44,451 were owed to families). `banks/lend.rs` `read` asks the same function. `Prospect::own` becomes the outlay less that. Weigh that alone. Then ways and nets.
*Files.* first `cost/{lent,given,lib}.rs`, `banks/{worth,papers,lend,given}.rs`, `works/{prospect,refit,given}.rs`; then `building/{company,bill,promote,nets,project,given}.rs`, `towns/{purses,given}.rs`.
*Takes out.* `LENT`, `LENT_AT_MOST`, `OWNERS_PUT`, `NET_LEAST`, `OWN_LEAST` and some 60 lines.
*Mends.* Mills begun with coin that nobody will lend. *Prevents.* Two sides of one loan reckoning differently.
*Risk.* Fewer large works begun at first, and more of them finished. Count works finished and hands in them after five years, not works begun. Founders ask it often, so watch thread seconds.
*Needs.* 7 and 8 for its second half (same files in building).

### 11. What a loan costs, what it is worth, and one temper

Lane B.

*What is.* The line for a safe loan is read in ten ways, and half of them set its rate, which is in coin, beside a patience, which is in what coin buys, against treaty 209 (`towns/today.rs:248`, `works/market_day.rs:488`, `:501`, `trade/purses.rs:230`, `fields/sell.rs:259`, `people/roofs.rs:544`, `:569`, `people/mortgages.rs:44`, `state/firms.rs:75`). When all prices rise by two in a hundred landlords think a loan two in a hundred dearer than it is. And who wants coin names multiples of his patience by hand: 1.5 and down for works, 1.3 to 0.5 for farms, 2 to 1 and 2 to 0.7 for the hungry. A works has just worked out what one pound more would save it in a year (`works/stores.rs:94`, `tight`) and does not listen.

*What.* `cost::loan(look, town, kind) -> Option<f64>`: what one costs a year in what coin buys, the rise of prices taken off, by `lends_at` and else by the years; nobody else reads a line of a loan but banks and whoever lends. `cost::bids_for_coin(look, patience, tight, amount) -> [step; 4]`: from the usual up to what a pound is worth to him, patience and `tight` together, given in coin. Works, farms, families and merchants (whose worth is what a pound brings that works in the house, `trade/purses.rs:237`, and stays) hand in their own.
In the same piece, because it changes every history anyway: one temper. `Temper::draw` for whoever draws a bare `Habit` with a spread of his own: `trade/founding.rs:97`, `trade/rivals.rs:50`, `building/begin.rs:330`, `company.rs:487`, `menders.rs:556`, `since.rs:394`, `fields/prices.rs:34-35`; and `Board::temper(who)` answers for farms as well, so that the wall by the river is judged with the patience of the farm that pays for it.
*Files.* `cost/{lib,hiring or loans}.rs`, `towns/{today,purses,streets}.rs`, `works/market_day.rs`, `trade/{purses,founding,rivals,given}.rs`, `fields/{sell,prices,given}.rs`, `people/{mortgages,roofs}.rs`, `state/firms.rs`, `building/{begin,company,menders,since,given}.rs`.
*Takes out.* Nine readings, five lists of multiples (some fifteen bare numbers), `DIFFER`, `PATIENCE_SPREAD` twice, `HABIT_SPREAD`; some 40 lines.
*Mends.* A works that stands still for want of leather beside a bank with coin; fewer houses in years of rising prices than would pay.
*Watch.* The law of 1750 holds interest at five in a hundred, so the first shows only where no law does, and after a crash. Bids of the hungry must not fall.

### 12. The odd prices come over, one by one

Lane B, a commit each, in the order in which step 1 says that they move something. Those that move nothing go in together.

1. **Price, else slow, 14 times**: `works/firm.rs:33`, `works/water.rs:107`, `fields/feed.rs:50`, `fields/week.rs:518`, `fields/open.rs:1010`, `building/ground.rs:505`, `banks/till.rs:569`, `state/{deeds.rs:49, firms.rs:75, sums.rs:276, :279}`, `cost/town.rs:584` and two that step 6 has. All think of a month or a year: `lately()`.
2. **Builders and halls ask `cost`**: `building/prices.rs:21` `good` and `state/hall.rs:182` `price` become `cost::to_have`. They leave out the rule for crumbs and never send to another town as long as anybody ever sold one here, so a house's bill is made by one sum and its purse planned by another.
3. **What those would give who go without**, once in `cost`: `would_pay(turned_away, was)` and no more than somebody who uses it gives, here or further on. That is what merchants do (`trade/common.rs:451` with `as_far_as_used`) and what makes them safe from their own hopes. Founders (`works/demand.rs:264`, `works/found.rs:324`, `:465`), hands at home (`people/making.rs:482`, `:815`) and a works with an empty shelf (`works/market_day.rs:216`, `works/sums.rs:59`) ask it too. That merchants' wants count as custom for a founder stays; it is meant (`board`, `WareLine::lacking`).
4. **What a trade pays**: `people/working.rs:352` asks `cost::wage` like everybody (treaty 29), and `:267` calls a teacher by it. Children choose their trade by the first.
5. **A bid ends at what the thing is worth**: `fields/week.rs:733` and `fields/dairy.rs:116` give a third more than what it costs to have, with no end. For salt the end is what a churning leaves over (`tf.made_worth`), for what a field takes what it saves there.
6. `works/year.rs:227`: a step goes cold for a year because one lot was sold cheaply at the last market. `lately()`.

*Files.* As named. *Takes out.* Six orders, `building::prices::good`, `Hall::price`, 1.35 twice, the bare 1.5 of `traffic.rs:244`; some 60 lines.
*Mends.* Founders and weavers who take a merchant's hope for custom; farms whose coal climbs until the coin is gone; children who learn a trade for one odd hour.
*Needs.* 1 and 3.

### 13. A house and a field have one worth

Lane B. After 10 and 11, whose files it shares.

*What is.* A field let for one pound a year goes for 22 when a neighbour buys it at first, and for about ten after some sales by `open/land.md`; for 12.5 when a railway takes it (`cost/ground.rs:208`, ten years' rent and a quarter); it is worth 26 to a bank, which lends 60 in 100 of that, 15.8. A house at one pound of rent sells for about 7.5 after upkeep (`towns/sale.rs:131`), is taken for a debt at 19 where loans stand at five in a hundred (`people/roofs.rs:600`), and a bank lends 10.9 on it if it has forty years to stand (`banks/worth.rs:371`, by my arithmetic). **So a bank may lend more on a house or a field than it sells for in the same town**, and a neighbour who takes a house for a debt loses half.

*What.* `fields` puts what land sells for on the board, one figure for each town: years of rent (`TownFarm::land_years`). `cost::field_worth(look, tract)` is its rent times that. `cost::house_worth(look, town, street, row, patience)` is rent less upkeep for the years it has left at a patience that is handed in, and never less than its stones; `Hope` does the sum. Who asks brings his own: seller and buyer their own patience, who pulls it down and who builds over it the usual, a quarter on top where somebody did not come to sell (`WANTS_MORE`), a tenth by a court. A lender takes the same worth and takes his haste off it; `GROUND_AT` keeps its source and is used for land only where nobody has sold any.
`building/ground.rs:486-509` (`field_worth`, `house_worth`) goes; it shares out coin by a second set of sums. A family put out for a debt hands over houses at that worth. And a bank that lent on a house gets it, which it cannot today: `people/roofs.rs:593` leaves its loans to banks, and `banks/fail.rs:321` takes only land.
*Files.* `cost/{worth,ground}.rs`, `towns/{sale,streets}.rs`, `people/roofs.rs`, `building/ground.rs`, `banks/{worth,fail}.rs`, `fields/{estates,show}.rs`, one figure on the board.
*Takes out.* Seven sums for a house and five for a field become one each; the 60 years three times, 0.5 and 0.05; some 60 lines.
*Mends.* Farmers and lords who lose by every line and street; lenders who take a house and lose half; a bank's debtor who keeps the house and is let off.
*Watch.* Lines through farmland become dearer: look at `iso-run ways --best` beside `first-canal` before and after.

### 14. A farm keeps coin for the harvest and not for the year

Lane B, `fields` alone. After 11 (`sell.rs`).

*What is.* `KEEP_WEEKS` 14, "about from the last corn sold to the first new corn", is kept on every day of the year (`fields/owners.rs:172`, `estates.rs:79`, `sell.rs:96`, `:178`, `week.rs:873`). In the week after the harvest is sold it is most of the idle coin of a country without banks (`nothing_stuck.md`, `open/money.md:15`). Beside it stand 0.35, 0.3 and twice 0.6 of it for when a farm borrows, sells corn or sells land.

*What.* One function in `fields`: what surely goes out until corn is sold again (wages of the hands it has, those of the harvest by the days that the fields will ask for, rents), less what its barn will bring by then at the pace at which it sells; and beyond that weeks for bad luck by the sum that works and merchants ask (`judging::divides`, `trade/stores.rs:77` is the shortest example). Large in June, next to nothing in October. It is what step 8 posts. It looks for coin when it has less than it keeps, by a loan or by corn, and sells land when no loan comes.
*Takes out.* `KEEP_WEEKS`, `SHORT_OF_COIN`, 0.3, 0.6, 0.6; about even in lines.
*Mends.* Coin that lies a third of the year; barns, ditches and owners who wait for it in October.
*Watch.* The price level by itself, since coin comes round quicker; hands hired in August; hungry in July.
*Not now:* councils' three months, menders' four weeks, companies' half year, carriers' three weeks of hay. Each is small and none has a fault that anybody saw.

### 15. A firm thinks once a year of all it has, and the owner alone judges a site

Lane B. Replaces the first half of old step 11, read-same's *when-to-give-up* for works and sites, `said_once` part 4.

*What is.* Each works of a firm asks once a year, on its own day, for all the coin that the firm has (`works/year.rs:267`), and the firm once more (`works/found.rs:112`). The plan that is worth most in pounds wins; if it needs more than 1.3 times the coin, the works saves and leaves the small good ones alone (`year.rs:335-337`). What is saved shrinks by a quarter at each payment to the owners (`firm.rs:86`), so by the time it is asked again 42 in 100 of it is still held back. A plant that is rising is judged by three people on three days: the works (`works/lib.rs:387`), the builder by what was hoped when it was founded (`building/review.rs:24`), the bank (`banks/papers.rs:287`), whose rule gave up most of the plants of the last game. And nothing ends a large works because nobody buys from it (`open/FIRST.md`, 6).

*What.* The firm has one evening a year. Its works look at themselves as today and hand in what they would do; what the firm sees elsewhere stands on the same list. First whatever pays for each pound best and can be paid for, until the coin that is over ends; then the best of the rest is what it saves for, and that stands until the next year. A works that in a whole year left less than what taking it apart would bring is taken apart (`Step::Fold` is there), whatever month it is.
Of a site its owner alone says whether it goes on, by what is still to come against what is still to be paid. `review.rs` keeps that for whoever has no eye of his own on it (houses, public works, farms) and leaves plants to `works/lib.rs`. A bank may stop its own coin and call its loan, and says nothing about the work; `first-canal` has begun with that for lines (f2ee91840). A site without coin runs dry by itself (`RUN_DRY`).
*Files.* `works/{year,firm,found,lib,ending,given}.rs`, `building/{review,hearing}.rs`, `banks/papers.rs`.
*Takes out.* Two judges of three, `saving *= 0.75`, the 1.3; some 70 lines.
*Mends.* Firms that save for a mill and find the coin with their owners; mills stopped by one judge while the owner still wants them; walls in which nobody has worked for ten years.
*Watch.* Hands in works, works finished, goods of one season (sugar). It is the step with the largest hope for Stella's goals and the least known one. `true_sums` (founders who ask how much they will really sell) should come before it, or what is taken apart is founded again.

### 16. Who owns a farm or a carrier goes along with it

Lane B, small. After 4, 8 and `lives-there`, which has the founding of towns open.

*What is.* When a town ends, the owners of its farms and of its carrier lose their part: `PassOn` ends every share in who is passed on (`books/act.rs:232`), and a carrier's coin is paid to the next one (`trade/founding.rs:432`). When a field changes its market the coin, corn and landlords go and neither the owners nor the farm's loans do (`fields/ground.rs:510`), and the new farm gives parts to others by heads, for nothing (`fields/owners.rs:200-204`). Banks do it right (`banks/found.rs:347-366`).

*What.* `cost::owners::go_along(look, from, to, worth: [f64; 2], tray)`: each owner of the one gets parts in the other by what each house brings, which is what banks do by hand. Banks, farms and carriers call it before `PassOn`. For a field that changes its market the part that goes has an owner's part and its share of the loans with it.
*Files.* `cost/owners.rs`, `banks/found.rs`, `fields/{lib,ground,owners}.rs`, `trade/founding.rs`.
*Takes out.* About even, one hand-made copy for three. *Mends.* Landlords and brewers who lose a sound farm because a market was moved.

---

## What of the older plans this replaces

| Older item | |
|---|---|
| Old step 1 | done but for `people/stands.rs` and `trade/shops.rs`, which go with step 2 here |
| Old step 2 | its lane goes with step 7. One order for each owner of houses, and a line surveyed once, stand and are still right; `first-canal` has touched the second |
| Old steps 3, 12 (the tool) | done. The sea of step 12 is still in |
| Old step 11 | its first half is in step 15. The row of small works is still to be done, after it |
| Old steps 4, 5, 6, 7, 8, 9, 10 | not touched by this and not begun (`BORN_WITHIN` is 10, `Pairs` stands, no `signs.rs`; 8 and 10 I did not look up). Step 6 takes daughter houses and second shops away, so nobody should mend those now |
| `board-doors` | steps 2 and 3 |
| read-same | *house-with-owners* step 4; *what-a-lender-gives* 10; *public-works-by-one-door* 7; *one-temper* 11; *when-to-give-up* 15; *dead-houses-pay* done; *one-rule-for-bidding-up* done for hours, the two without an end in 12 |
| read-parts | *price-by-purpose* 3 and 12; *ask-the-lender* 10; *one-employer*, *group-shares* done; *market-of-a-tract* open and not here |
| read-design | *pages-by-writer* 2; *one-end*, *first-day-crate*, *gone-off-the-board* done or under way; *whose-field* open and not here |

## What is not worth doing

* **A common base for families, firms and banks.** They differ in what they want, in who may take what from them and in how they end. What is alike is in the books already.
* **One calendar.** The reader's `Evening` and `Often` are well thought out and would touch 95 places in ten crates. The drawing is sound; both rounds within rounds were found and mended today; the count of this afternoon (some 65 questions, two countries, three years) found no third. Keep that count as a smoke test, which is a tenth of the work, and let who is asked be put right where it does harm (7, 15, houses).
* **One walk through a purse for everybody.** Houses, the council's list, a merchant's day and a family's wants are four walks over things that have nothing in common but being sorted. The one in `towns/purses.rs` is 480 lines, of which the loop is thirty. Nobody else would use it when `over` and a patience are on the board.
* **`Outlay` in place of 47 annuities.** The sum is the same to the letter. Three of the 47 were wrong, for want of an upkeep, and they are mended by steps 6 and 8.
* **Closing the price fields, and types for rates.** Most single reads are right. For rates one function that gives them in what coin buys does the same as two types (step 11).
* **Keeping goods by one frame.** `Stands` is written three times in some 40 lines, over one shared sum. It has not gone wrong. Whoever is in those files anyway may do it.
* **Finished shelves, lots, cures, hay for three weeks, two weeks of paper for a hall.** Guesses that stand beside a shared sum and move nothing that anybody has seen.
* **The first day's purses.** Letting works begin with what they keep cost 2,000 lives (`one_store.md`), since nobody else had the coin instead.
* **Merchants taking over from merchants.** The richest shop is made to buy the stock of one that gives up (`trade/founding.rs:329`, `:383`). Wrong, and gone with old step 6.
* **The founder's thirty years.** He goes by these weeks and three years where farmers ask `Ahead`. It is the largest single slip in the page on worth, and it belongs to `true_sums`: both halves of his sum have to move, and `cost` would need a second page of prices for later years.
* **Families who pay off a debt before its day; a firm's three halves (keep, lenders, owners).** Both would be new behaviour and not one answer for two.

## Counted

Of the places I counted some by a search and took the rest from the readers' pages, whose lists overlap. What would be left is reckoned from the briefs and not tried.

| | today | after |
|---|---|---|
| Chains over the price figures of one line in the economy | 88 in 28 orders (reader; my search over single lines finds 78 in 27) | 5 names and one or two that are odd for a reason |
| Offers read as prices | 9 of 17 readers | 0, and it does not compile |
| Draws on a purse by a share of all that is in it | some 20 places with 16 numbers | 2 (what a settler puts into heifers, what an owner adds to a work that runs dry) |
| Shares written down / owners paid / lists given back / who has what nobody owns | 9 / 7 / 3 / 6 | 1 / 1 / 1 / 1 |
| What a safe loan costs | 10 readings, 5 lists of multiples | 1 and 1 |
| What a house, a hectare is worth | 7, 5 | 1, 1, and a lender's haste |
| Who judges a plant that is rising | 3 | 1 |
| Bundles of what somebody takes along | 10 by hand | 1 |
| Given numbers in the nine parts, cost, judging and market | 1,278 | some 1,253: about 27 named ones go and two come |
| Bare numbers in these rules | | some 30 fewer |
| Lines of the economy | some 100,000 | 600 to 800 fewer, a third of them by step 4. Some 280 more in tools and tests, 170 moved there |

That is not many lines. What the plan buys is that nine things that went wrong several times can go wrong in one place, and three of them do not compile.

## What I did not read, and where I am least sure

* I read the five pages whole, opened some hundred of the places they cite, more than three of each page, and found none misquoted. One thing I add: `state/lib.rs:311` is not half right but never right (step 6, 2).
* I did not read `matter`, `planet`, `land`, `ways`, `record`, the screens, `first_day`, nor in the parts what the readers say that they did not read. The entries for saltpetre and explosives I left alone.
* Least sure: whether step 1 can act 28 days without hearing; whether step 7 lets towns have as many wells and roads as today; what step 14 does to prices; and whether step 15 is worth anything before founders' sums are mended.
* That a bank may lend more on a house than it sells for is arithmetic with the numbers as given, at a quarter of the rent for upkeep and forty years to stand. I did not look for one in a kept world.
