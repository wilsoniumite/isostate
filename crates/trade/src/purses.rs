//! A merchant's coin: between a house's own purses, to and from a bank, and to the owners
//! (design page 11, "Purses" and "What a bank does").
//!
//! Coin does not gather in trade. What a house does not need for its stock and for some
//! weeks of outlay goes to whoever owns it, a part each month. A house that would hold more
//! than it can pay for borrows against the goods it holds and pays back as they sell.
//!
//! Every house and every carrier belongs to somebody. In the first weeks of a region somebody
//! of the town is given it. A house that comes out of another belongs to the owners of that
//! one. One that has lost its owners later asks for partners, who pay for their shares
//! ([`board::Call::Stake`]), and trades on with what it has until they come.

use crate::common::{Common, line, wage};
use crate::given::*;
use crate::house::{Event, House, LOANS, Out, ROOMS, days};
use crate::seasons::lasting;
use base::*;
use board::{Call, Look, Tray};
use books::{BookAct, Deal, Pledge, Terms, Why};
use market::Bid;

impl House {
    /// Once a week: how much coin is where, how much is needed where.
    pub fn reckon(&mut self, look: &Look, common: &Common, out: &mut Out) {
        self.come_back(look, out);
        self.check_desks(look, common, out);
        crate::thieves::week(self, look, common, out);
        // What a pound laid out in a week brings him: what he adds to the price.
        self.purse_weeks = crate::stores::coin(look, self.home(), &self.broke, self.habit.patience, self.habit.margin) as f32;
        let weeks = self.purse_weeks as f64;
        let party = self.party();
        let [mut owes_for_goods, mut owed, mut bound] = [0.0; 3];
        for d in &mut self.desks {
            let [owes, comes_in, soon, comes] = d.purse.map_or([0.0; 4], |p| cost::both_ways(look, party, Some(p)));
            d.bound = (soon - comes).max(0.0) as f32;
            owes_for_goods += owes;
            owed += comes_in;
            bound += d.bound as f64;
            d.outlay += (d.meant - d.outlay) * look.given(&FOLLOWS) as f32;
            d.meant = 0.0;
        }
        let Some(home) = self.desks[0].purse else { return };
        let me = self.party();
        let mut left = look.books.can_pay(home).to_f64();
        let mut whole = left;
        for act in cost::pays_late(look, me, left) { out.tray.book(me, 0, act); }
        // From the desks home first, then from home to the desks that run short.
        let mut short: Vec<(PurseId, f64)> = Vec::new();
        for d in &self.desks[1..] {
            let Some(purse) = d.purse else { continue };
            let coin = look.books.can_pay(purse).to_f64();
            let needs = d.outlay as f64 * weeks + d.bound as f64;
            whole += coin;
            if coin > needs * 1.25 + 1.0 {
                out.tray.book(me, 0, BookAct::Pay { from: purse, to: home, most: Coin::from_f64(coin - needs), why: Why::Moved });
            } else if coin < needs * 0.75 {
                short.push((purse, needs - coin));
            }
        }
        let keeps = self.desks[0].outlay as f64 * weeks + self.desks[0].bound as f64;
        let asked: f64 = short.iter().map(|s| s.1).sum();
        if asked > 0.0 {
            // Home is served as badly as the others when there is too little.
            let part = (left / (asked + keeps)).min(1.0);
            for (purse, needs) in short {
                out.tray.book(me, 0, BookAct::Pay { from: home, to: purse, most: Coin::from_f64(needs * part), why: Why::Moved });
                left -= needs * part;
            }
        }

        let a_week = self.desks.iter().map(|d| d.outlay as f64).sum::<f64>();
        crate::stores::paid_for(look, &mut self.broke, (whole - bound).max(0.0), a_week);
        let needs: f64 = a_week * weeks + bound;
        let stock = self.stock(look);
        // He pays back what the whole house can spare. By what was over at home alone he asked the bank in the same week for the coin that a desk was short of.
        let (owes, paid_back) = self.debts(look, (left - keeps).min(whole - needs), out);
        // What goes to the lender is no longer his, and no owner gets it a second time.
        left -= paid_back;
        whole -= paid_back;
        // With less coin than he has use for, he looks at what each thing would bring him, and leaves alone what brings
        // least; and comes back to it when coin lies idle. Without that whatever meets on a Monday would have his coin, and
        // the cattle on Friday that sell for ten times as much in the next town would find an empty purse.
        let pressed = maths::ln(needs.max(1.0) / whole.max(1.0)).clamp(-1.0, 1.0);
        self.pinch = if pressed > 0.0 { self.pinch + (self.habit.step.max(0.0) * pressed) as f32 } else { self.pinch * (1.0 - look.given(&FOLLOWS) as f32) };
        // Borrow what is short, on goods that are there; never in place of the owners' part.
        self.borrows = ((needs - whole).min(look.given(&judging::IN_A_HURRY) * stock - owes)).max(0.0) as f32;
        let worth = whole + stock + owed - owes - owes_for_goods;
        // What everybody can see of the house, and how much more it lets stand out with its customers this week. Half of what it
        // likes to keep in the purse is enough to live on.
        (self.trust, _) = cost::stand(look, me, cost::InHand {
            key: self.key,
            since: self.trust.since,
            town: self.home(),
            coin: whole,
            stock,
            plant: 0.0,
            a_month: ByWeek::of(self.desks.iter().map(|d| d.outlay as f64).sum::<f64>()).a_year().a_month(),
            keeps: (needs - bound) / 2.0,
            patience: self.habit.patience,
            slate: 0,
        });
        (self.owes, self.owed) = (owes_for_goods as f32, owed as f32);
        let gained = worth - self.worth as f64 + self.paid_out as f64;
        if self.worth != 0.0 {
            self.gains += ((gained * rate::WEEKS_IN_YEAR - self.gains as f64) / rate::WEEKS_IN_YEAR) as f32;
        }
        self.worth = worth as f32;
        self.paid_out = 0.0;

        let shares = look.turn_among(self.key, 7, 4, "shares") && owes <= 0.0;
        let own = if shares || look.books.owners(me).is_empty() { self.most_stock(look, common) * look.given(&OWN_PART) } else { 0.0 };
        if shares {
            // What stands out with others is his, but it is no coin that he could give anybody.
            let over = ((worth - own.max(stock) - needs) * look.given(&PAYS_OUT)).min(left - keeps - (owes_for_goods - owed).max(0.0));
            if over > 0.0 {
                let paid = pay_owners(look, me, home, Coin::from_f64(over), &mut out.tray);
                self.paid_out += paid.to_f64() as f32;
            }
        }
        // A new house has nothing to show but what its founder thinks.
        if self.venture.is_some() && !look.books.owners(me).is_empty() { self.venture = None; }
        if let Some(v) = self.venture {
            // The town is asked once. Whoever signed a second list, in the last days before he gives up, would have paid into a shop that was gone.
            if self.asked.is_some_and(|until| look.day > until) { return; }
            let asks = Partners { me, key: self.key, town: self.home(), purse: home, since: self.since, wants: v.coin as f64, gains: (v.coin * v.earns) as f64 };
            return seek_owners(look, common, &asks, &mut self.asked, out);
        }
        let asks = Partners { me, key: self.key, town: self.home(), purse: home, since: self.since, wants: own, gains: self.gains as f64 };
        seek_owners(look, common, &asks, &mut self.asked, out);
        self.rooms(look);
    }

    /// The value of all it would hold on the day of the year on which it holds most, for as much custom as it has had in the year. What it would like to hold is some nine times what it has, for a man with an
    /// empty shelf believes in all who went home without, and in eleven times what he sells. While a house kept coin for that, the merchants of a young country held a third more of it, and in one of 1854 up to 2.1 of their 7.2 million pounds lay for stock that nobody ever had.
    pub(crate) fn most_stock(&self, look: &Look, common: &Common) -> f64 {
        self.shelves
            .iter()
            .map(|s| {
                let each = if s.paid > 0.0 { s.paid } else { s.worth };
                let flows: f64 = if s.buys && s.desk == 0 { self.of(s.good).map(|i| self.shelves[i].sells as f64).sum() } else { s.sells as f64 };
                let season = if s.buys { lasting(look, common.seasons.peak(s.good), self.habit.patience.max(0.0) / rate::WEEKS_IN_YEAR + 7.0 * look.facts.goods[s.good].spoils_a_day) } else { 0.0 };
                // What is laid in for a winter comes in autumn, and the coin for it has to be there by then.
                let held = (s.want as f64).max(flows * season).max(s.sells as f64 * s.comes.map_or(0.0, |from| crate::ice::shut_weeks(common, from, self.desks[s.desk as usize].town)));
                // For a cargo that nobody can bring to where he buys it no coin has to lie ready, only what he has of it counts.
                let desk = &self.desks[s.desk as usize];
                let held = if s.buys && held > 0.0 && !cost::is_to_be_had(look, desk.town, s.good) { held.min(desk.store.map_or(0.0, |x| look.books.has(x, s.good).to_f64())) } else { held };
                let sold: f64 = if s.buys && s.desk == 0 { self.of(s.good).map(|i| self.shelves[i].goes as f64).sum() } else { s.goes as f64 };
                held * (sold / flows.max(1e-9)).min(1.0) * each as f64
            })
            .sum()
    }

    /// Pays back what it can spare: what it owes after that, all together, and what it has paid.
    fn debts(&mut self, look: &Look, spare: f64, out: &mut Out) -> (f64, f64) {
        // The place of a promise that has ended is given to another after a while.
        let me = self.party();
        self.loans.retain(|d| {
            let deal = look.books.deal(*d);
            deal.ended.is_none() && deal.from == me && matches!(deal.terms, Terms::Loan { .. })
        });
        let (mut spare, mut owes, mut paid) = (spare, 0.0, 0.0);
        for d in &self.loans {
            let Terms::Loan { owed, .. } = look.books.deal(*d).terms else { continue };
            let owed = owed.to_f64();
            let back = spare.min(owed).max(0.0);
            if back > 0.0 {
                out.tray.book(me, 0, BookAct::Settle { deal: *d, coin: Coin::from_f64(back) });
            }
            spare -= back;
            paid += back;
            owes += owed - back;
        }
        (owes, paid)
    }

    /// In a town that is no more nobody comes to the counter. The man whom the house had there goes on to its desk in the town to which people go now, or home if it has none there, and takes
    /// along what lies in the store and all the coin. What is still on the road to him he waits for. When a market that had stood for a hundred days ended the merchants of other towns
    /// left their stores and purses there for good, one of them 217 pounds.
    fn come_back(&mut self, look: &Look, out: &mut Out) {
        let me = self.party();
        for n in 1..self.desks.len() {
            let town = self.desks[n].town;
            if look.gone_since(Name::Town(town)).is_none() { continue; }
            let to = look.town_now(town).and_then(|t| self.desk_in(t)).filter(|d| self.desks[*d].open().is_some()).unwrap_or(0);
            let (Some((purse, store)), Some((home, _)), Some((_, there))) = (self.desks[n].open(), self.desks[0].open(), self.desks[to].open()) else { continue };
            let all = look.books.can_pay(purse);
            if all.is_some() { out.tray.book(me, 0, BookAct::Pay { from: purse, to: home, most: all, why: Why::Moved }); }
            (self.desks[n].outlay, self.desks[n].meant) = (0.0, 0.0);
            let goods: Vec<GoodId> = look.books.store(store).goods.iter().map(|g| g.0).chain(self.shelves.iter().filter(|s| s.desk as usize == n).map(|s| s.good)).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            for good in goods {
                let old = self.find(good, n as u8).ok();
                let much = old.map_or(look.books.has(store, good), |at| Amount::from_f64(self.lies(look, at)));
                if much.is_some() {
                    out.tray.book(me, 0, BookAct::Move { from: store, to: there, good, most: much, why: Why::Moved });
                    if let Some(old) = old {
                        let paid = self.shelves[old].paid;
                        let new = self.shelf_for(look, good, to as u8, &mut out.events);
                        if self.shelves[new].paid <= 0.0 { self.shelves[new].paid = paid; }
                        self.shelves[new].stirred = look.day;
                    }
                }
                if !self.trips.iter().any(|t| t.good == good && t.to as usize == n) && let Ok(old) = self.find(good, n as u8) {
                    out.events.push(Event::Shelf { town, good, by: -1 });
                    self.shelves.remove(old);
                }
            }
        }
    }

    /// A desk whose purse has come into other hands, or was closed because nothing had gone over it for a year, is asked for anew when there is something to do there. And it is looked up
    /// again on which days things meet there: when the first desks were opened no town stood
    /// on the board yet.
    fn check_desks(&mut self, look: &Look, common: &Common, out: &mut Out) {
        let me = self.party();
        for (n, d) in self.desks.iter_mut().enumerate() {
            d.days = days(look, common, d.town);
            if let Some((purse, store)) = d.open() {
                let (p, s) = (look.books.purse(purse), look.books.store(store));
                if p.owner == me && !p.closed && s.owner == me && !s.closed { continue; }
                (d.purse, d.store) = (None, None);
            }
            let busy = n == 0 || self.shelves.iter().any(|s| s.desk as usize == n) || self.trips.iter().any(|t| t.to as usize == n || t.from as usize == n);
            if busy { out.tray.book(me, 0, BookAct::Open { owner: me, town: d.town }); }
        }
    }

    fn rooms(&mut self, look: &Look) {
        let me = self.party();
        for d in &mut self.desks {
            d.rooms.retain(|r| {
                let deal = look.books.deal(*r);
                // One that runs out within the month has to be found again.
                deal.ended.is_none() && deal.from == me && matches!(deal.terms, Terms::Lease { .. }) && deal.until.is_none_or(|u| u > look.day + 30)
            });
        }
    }

    /// Services, rooms and loans, each on the day on which it meets in the town.
    pub fn errands(&mut self, look: &Look, common: &Common, out: &mut Out) {
        let today = look.day.of_week() as u8;
        let me = self.party();
        for d in 0..self.desks.len() {
            let days = self.desks[d].days;
            if !days.contains(&today) {
                continue;
            }
            let Some((purse, store)) = self.desks[d].open() else { continue };
            let town = self.desks[d].town;
            let coin = look.books.can_pay(purse);
            for (i, good) in common.services.iter().enumerate() {
                let due = self.desks[d].due[i] as f64;
                let Some(good) = good.filter(|_| days[i] == today && due > 0.0) else { continue };
                let ware = look.facts.ware(facts::Ware::Good(good));
                let l = line(look, town, ware);
                // Where nobody offers it yet, an hour is worth what common work costs. The
                // merchant does by himself what he cannot get, and the wish is on the board.
                // His own offer of last week, made in vain, is no price; what somebody asks is.
                let each = l.price.or(l.next).or(l.slow).unwrap_or_else(|| Price::from_f64(wage(look, common, town, common.labourer)));
                let steps = market::steps(each, Amount::from_f64(due), look.given(&PUTS_OFF));
                out.tray.bid(town, ware, Bid { who: me, purse, store: Some(store), steps, spend: coin.share(look.given(&FOR_SERVICES)), days: 0, pledge: None });
                // Work not done this week is not put off for ever: half of it lapses.
                self.desks[d].due[i] *= 0.5;
            }
            if days[ROOMS] == today {
                self.rent_rooms(d, look, common, out);
            }
            if d == 0 && days[LOANS] == today && self.borrows >= 1.0 {
                if let Some(ware) = common.safe_loan {
                    // First with what others have promised him: a bank gives coin for the word of a known house, and he owes nobody for it.
                    if let Some((deal, amount)) = cost::turns_to_coin(look, me, town, purse, self.borrows as f64) {
                        let rate = Price::from_f64(self.habit.patience.max(0.0) * 1.5);
                        let none = (Price(0), Amount::NONE);
                        out.tray.bid(town, ware, Bid { who: me, purse, store: Some(store), steps: [(rate, Amount::from_f64(amount)), none, none, none], spend: Coin::from_f64(amount), days: 90, pledge: Some(Pledge::Promise(deal)) });
                        self.borrows = 0.0;
                        continue;
                    }
                    // It would pay as much as the goods bring in while the loan runs: what a pound
                    // brings that works in the house, whoever it belongs to. By what is its own
                    // alone a house that trades with other people's coin would seem to double it
                    // every week, and offer interest that nobody could ever pay.
                    let owes: f64 = self.loans.iter().map(|d| if let Terms::Loan { owed, .. } = look.books.deal(*d).terms { owed.to_f64() } else { 0.0 }).sum();
                    let turns = self.gains.max(0.0) as f64 / (self.worth as f64 + owes).max(self.borrows as f64).max(1.0);
                    let rate = Price::from_f64(turns.max(self.habit.patience.max(0.0)));
                    let half = Amount::from_f64(self.borrows as f64 / 2.0);
                    let none = (Price(0), Amount::NONE);
                    out.tray.bid(town, ware, Bid {
                        who: me,
                        purse,
                        store: Some(store),
                        // Never dearer than what it brings in, and more of it when it is cheap.
                        steps: [(rate, half), (rate.times(0.5), half), none, none],
                        spend: Coin::from_f64(self.borrows as f64),
                        days: (look.given(&LOAN_DAYS) * look.luck(self.key, "borrowed for").between(0.7, 1.3)) as i32,
                        pledge: Some(Pledge::Goods(store)),
                    });
                    self.borrows = 0.0;
                }
            }
        }
    }

    /// What goes in sacks, boxes and barrels wants a roof. Rents what is missing for what lies here and is on its way, and not for what he would like to have: a house
    /// means to have ten times what it has, and while each asked for a roof over that some hundred rooms were wanted in every town for each that stood empty.
    fn rent_rooms(&mut self, d: usize, look: &Look, common: &Common, out: &mut Out) {
        let Some(ware) = common.shop_room else { return };
        let desk = &self.desks[d];
        let Some((purse, store)) = desk.open() else { return };
        let Some(rent) = cost::room_comes_for(look, desk.town) else { return };
        let m3: f64 = self
            .shelves
            .iter()
            .enumerate()
            .filter(|(_, s)| s.desk as usize == d)
            .map(|(at, s)| self.at_hand(look, at) * look.facts.goods[s.good].under_a_roof_m3())
            .sum();
        let has: f64 = desk
            .rooms
            .iter()
            .map(|r| match look.books.deal(*r).terms {
                Terms::Lease { what: books::Leased::Rooms { rooms, .. }, .. } => rooms as f64,
                _ => 0.0,
            })
            .sum();
        // Whole rooms, and none for a handful of goods.
        let lacks = (m3 / look.given(&ROOM_M3) - has).floor();
        if lacks < 1.0 {
            return;
        }
        let steps = market::steps(Price::from_f64(rent.0), Amount::from_f64(lacks), look.given(&PUTS_OFF));
        let spend = look.books.can_pay(purse).share(look.given(&FOR_SERVICES));
        // For about a year, and for each room a time of its own.
        let long = rate::YEAR * look.luck(self.key, "rented for").nth(d as i64).between(0.7, 1.3);
        out.tray.bid(desk.town, ware, Bid { who: self.party(), purse, store: Some(store), steps, spend, days: long as i32, pledge: None });
    }
}

/// Shares out coin among the owners, by their parts, each on the promise by which he owns his.
/// Returns what was paid.
///
/// The books bring it into the purse that is named in the share from wherever the house has it; and if the house no longer
/// has that purse, the share is written down anew.
pub(crate) fn pay_owners(look: &Look, me: Party, from: PurseId, coin: Coin, tray: &mut Tray) -> Coin {
    let owners = look.books.owners(me);
    let shares = share_out(coin.0, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
    let mut paid = Coin::NONE;
    for ((id, ..), share) in owners.into_iter().zip(shares) {
        let deal = look.books.deal(id);
        let named = look.books.purse(deal.from_purse);
        if named.owner != me || named.closed {
            tray.book(me, 0, BookAct::End { deal: id });
            tray.book(me, 0, BookAct::Agree(Deal { key: deal.key.and(look.day.0 as i64 as u64), from_purse: from, since: look.day, ..deal.clone() }));
        } else if share > 0 {
            tray.book(me, 0, BookAct::Settle { deal: id, coin: Coin(share) });
            paid += Coin(share);
        }
    }
    paid
}

/// A house or a carrier as somebody sees it who might own a part of it.
pub(crate) struct Partners {
    pub me: Party,
    pub key: Key,
    pub town: TownId,
    pub purse: PurseId,
    pub since: Day,
    /// Pounds of its own that it would hold, and pounds that it gains in a year.
    pub wants: f64,
    pub gains: f64,
}

/// Sees to it that somebody owns it.
pub(crate) fn seek_owners(look: &Look, common: &Common, it: &Partners, asked: &mut Option<Day>, out: &mut Out) {
    if asked.is_some_and(|until| look.day > until) {
        *asked = None;
    }
    // What was agreed in its first days is not in the books before some days have gone by.
    if asked.is_some() || look.day - it.since < 7 || !look.books.owners(it.me).is_empty() {
        return;
    }
    if look.day - common.begun < look.given(&GIVEN_DAYS) as i32 {
        match find_owner(look, common, it.me, it.key, it.town, it.purse) {
            Some(deal) => out.tray.book(it.me, 0, BookAct::Agree(deal)),
            None => out.events.push(Event::SeeksOwner),
        }
        return;
    }
    if it.wants < 1.0 {
        return;
    }
    // Whoever pays that much in has all of it, with what is there already.
    let until = look.day + look.given(&STAKE_DAYS) as i32;
    *asked = Some(until);
    out.tray.call(Call::Stake {
        by: it.me,
        purse: it.purse,
        town: it.town,
        coin: Coin::from_f64(it.wants),
        earns: it.gains.max(0.0) / it.wants,
        parts: 1000,
        until,
        why: Said::new(if look.day - it.since < 2 * look.given(&STAKE_DAYS) as i32 { "merchant.why.second" } else { "merchant.why.partners" }).with(Arg::Town(it.town)),
        gains: None,
        whose: None,
    });
}

/// A list that lies open for a line in one town.
pub(crate) struct List { pub by: Party, pub purse: PurseId, pub town: TownId, pub coin: f64, pub earns: f64, pub parts: u32 }

/// Merchants put coin into a road or a canal for the freight it saves them, each for his part of the
/// trade of his town, though its tolls may never pay him anything.
pub(crate) fn for_a_road(houses: &mut [House], look: &Look, list: &List, gains: &board::Gains, tray: &mut Tray) {
    let along = cost::along(look, gains, list.town);
    if !along.trade.is_some() { return; }
    let at_home = |h: &&House| h.gone.is_none() && h.desks.first().is_some_and(|d| d.town == list.town && d.purse.is_some());
    let all: f64 = houses.iter().filter(at_home).map(|h| h.worth.max(0.0) as f64).sum();
    if all <= 0.0 { return; }
    let owners = look.books.owners(list.by);
    let a_part = list.coin / list.parts as f64;
    for h in houses.iter_mut().filter(|h| at_home(&&**h)) {
        let Some(purse) = h.desks[0].purse else { continue };
        let me = Party::Merchant(h.id);
        let part = h.worth.max(0.0) as f64 / all;
        let gave = owners.iter().filter(|o| o.1 == me).map(|o| o.3).sum::<u32>() as f64 * a_part;
        // Those who hold the ground are asked for the rest.
        let his = list.coin * part * along.trade / (along.trade + along.land);
        let wants = cost::would_put_in(along.trade * part, list.earns, h.habit.patience.max(0.01)).min(his + gave) - gave;
        let has = look.books.can_pay(purse).to_f64();
        // Whole shares, the odd one by luck. A share is a thousandth of the whole line and more than most
        // merchants would give, and so none of them ever gave anything.
        let shares = (wants.min(has * look.given(&FOR_ONE_ROAD)) / a_part.max(1e-9)).max(0.0);
        let odd = look.luck(h.key.and(books::key_of_party(list.by).0), "the odd share in a road").happens(shares - shares.floor()) as u32;
        let parts = shares as u32 + odd;
        if parts == 0 || parts as f64 * a_part > has { continue; }
        tray.book(me, 0, BookAct::Pay { from: purse, to: list.purse, most: Coin::from_f64(parts as f64 * a_part), why: Why::Founded });
        // A share in a road is his, and pays him or not. Trade has not lost it.
        h.paid_out += (parts as f64 * a_part) as f32;
        tray.book(me, 0, BookAct::Agree(own_deal(h.key.and(books::key_of_party(list.by).0).and(look.day.0 as i64 as u64), list.by, list.purse, me, purse, parts, look.day)));
    }
}

/// So many parts of a house, written down for somebody.
pub(crate) fn own_deal(key: Key, me: Party, purse: PurseId, owner: Party, to_purse: PurseId, parts: u32, day: Day) -> Deal {
    Deal {
        key,
        from: me,
        from_purse: purse,
        to: owner,
        to_purse,
        terms: Terms::Owned { of: me, parts },
        since: day,
        until: None,
        every: 30,
        behind: Coin::NONE,
        missed: 0,
        ended: None,
    }
}

/// Something new belongs to whoever owned what it came out of, by the same parts.
pub(crate) fn same_owners(look: &Look, old: Party, me: Party, key: Key, purse: PurseId, tray: &mut Tray) {
    for (n, (_, owner, theirs, parts)) in look.books.owners(old).into_iter().enumerate() {
        tray.book(me, 0, BookAct::Agree(own_deal(key.and(n as u64), me, purse, owner, theirs, parts, look.day)));
    }
}

/// Somebody of the town who takes the house on: whoever lives by business there, by chance.
pub(crate) fn find_owner(look: &Look, common: &Common, me: Party, key: Key, town: TownId, purse: PurseId) -> Option<Deal> {
    let who: Vec<(GroupId, f64)> = common.owners.get(town)?.iter().copied().filter(|w| look.board.groups.get(w.0).is_some_and(|g| g.gone.is_none())).collect();
    let at = look.luck(key, "owner").pick(&who.iter().map(|w| w.1).collect::<Vec<_>>())?;
    let owner = Party::Group(who[at].0);
    let to_purse = *look.books.purses_of(owner).first()?;
    Some(own_deal(key.and(look.day.0 as i64 as u64), me, purse, owner, to_purse, 1000, look.day))
}
