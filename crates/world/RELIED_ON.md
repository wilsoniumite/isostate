# What the other parts count on the world to do

Said by their builders on 22 December 2026. `TREATIES.md` decides where two of them differ.

## ways
- world: acts on ways are carried out in one fixed order and the first act of a day has the right day, because yesterday's traffic is smoothed by the first act of a day.

## books, market and banks
- world: for a loan trade the coin that moves is the amount in pounds, from the bank's purse to the borrower's, not price.of(amount). BookAct::Agree for a loan moves no coin, so world must pay it itself, and then write the deal with lent = owed = amount, rate = price, days and pledge from the bid, from = borrower, to = bank, until = day + days.
- world: TradeDone.seller is Party::Bank(id) and TradeDone.deal is the loan. Banks notice new loans only this way.
- world: lowers each bid's spend to desk.coin(purse) before each meeting, because one purse can bid in several wares on one day.
- world: when it shuffles acts, it keeps the acts of one asker in the order asked. works puts PassOn and Close on the tray of one day; Close first would end the debts instead of passing them on.
- world: acts of a day are carried out before that day's markets, so that coin a bank calls back is not spent first.
- world: calls fall_due every day, and the Look given to hear shows the books as they are after today.
- world or whoever lists givens: market::GIVENS exists and has to be added to the page of rules. Market reads the plain values, so a player's change to them does nothing.

## cost
- world: calls of_town for each town once a week, after the ware lines, known and routes are written, and puts the whole row into board.costs. The row has exactly one line for each good, in the order of the ids.
- world: the board is not rewritten between act and hear, or if it is, the ware lines change with it. look.day and board.day advance as their comments say.
- world: a World read back from bytes gets a fresh Arc for board.reach. The sheets tell worlds apart by it.
- world: an edit changes only how much a recipe takes and whether it is forbidden. If an edit ever changes hours, plants, helpers or builds in place, the packed lists go stale.
- world: WareLine.sold is the last thirty days and slow the mean of three years, both kept when price is None.

## people
- world: a market with asks and no bids must still post the cheapest ask as WareLine.next. People bid only for goods with a price or a next, so without it nobody ever buys the first of anything.
- world: acts on the tray are carried out before that day's markets, and goods spoil in the morning. Services made at home are booked with Run and offered with Ask on the same day.
- world: Done.book answers carry the asker and tag. I use tags from 0x7000_0000 upwards in the name of Party::Group.
- world: a sale from a group to itself (same purse) must work and move nothing wrongly.
- world: a tray filled in open() is carried out, and Call::Opened follows with a purse whose home is the group's town. First coin enters by BookAct::Coin and first food by a Run with nothing taken.
- world: every part's edit() is asked about FoundTown even if one returns true. I remember the people and return false, and put them in when Call::TownFounded names a town within 5 km.
- world and towns: town ids on the first day are the places in Opening.towns.

## works
- world: BookDone answers of one asker come in the order asked, on the same evening; acts put on the tray in act are done before that day's markets; hear sees the books after the day's acts.
- world: TownId(i) is opening.towns[i], and the board keeps its rows from one night to the next, because post writes only changed rows.

## fields
- world/books: BookAct::Open for Party::Farms(town) is answered by Call::Opened with purse and store; Party::Farms keeps one purse and one store, in its own town.
- towns: asks Land::split_wanted and puts GroundAct::Split; world then calls Call::Split with children already in land.tracts.

## trade
- world: `FirstTown` number i in the opening gets `TownId` i, since houses and carriers are opened before towns stand on the board.
- world: posts the board once after all parts have opened, before the first `act`, with a node for every town.
- world: `Call::Opened` comes for every `BookAct::Open`, also for a second desk of the same merchant in another town. I read the town from the purse's home.
- world: `look.books` in `hear` is the books after today's trades. If it is last night's, goods bought today are sent on a week later.
- world: acts put on the tray while hearing are carried out the next day and their answers stand in the next day's `done.book` under the same party and tag.
- world: `wares.made` counts harvests, digging and runs alike. The seasons are learnt from it; if it counts only `Made`, grain has no season after the first guess fades.
- world: `stored`, `used`, `sold` and `unmet` are thirty-day figures as the head of pages.rs says; `stored` is what lies there now.
- world: a trade in hours, rooms or loans carries its `deal`, with the merchant as `from`.
- world: accepts `BookAct::Coin` from merchants at the opening as their first coin (about 0.6 pounds for each person round a town).

## building
- ways: this part sends WayAct::Weather{days: 7} once a week. Nobody else may send it, the world included.
- world: answers to acts asked in `act` are heard the same evening. Call::Opened or BookDone::Opened may come first; both are taken.
- world: offers EditWhat::Way, Public, and Close of a link, project or public site to this part.

## towns
- world: TownId n is opening.towns[n]; Towns::open's tray is carried out and heard before the first post; hear gets a look at the state after the day was carried out; an edit is shown to every part and not stopped at the first true (people reads FoundTown too).
- world: board.wares has a row for a new town the day after it is posted. Until then the town has no market here.
- world: a lease from a room trade carries the traded rooms, not the whole of Ask.what. I offer whole rooms and check the number against the trade.

## state and knowing
- Town ids of the opening are TownId(0), TownId(1) and so on in the order of Opening.towns.
- world runs the opening trays and lets parts hear the answers, or the old churches, market halls, court and university never stand and first purses come a month late.
- world carries out Run and other coin and goods acts before the day's markets, because council services spoil within a day and are made and offered in the same tray.
- Call::Opened reaches state for Party::State and Party::Council with purse and store.
- world (or somebody) carries out LayOre, TakeOre, Given, Forbid, Recipe, OneCoin and GiveCoin to councils and state. I found no part that handles LayOre or TakeOre.
- The world asks one part for a card of a site: both building and state answer Thing::Site.
- post() finds yesterday's board and not an empty one. Knowing copes with an empty one by comparing sizes, at some cost.
