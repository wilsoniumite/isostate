//! How trade begins in a region, how houses come out of one another, and how they end.
//!
//! No merchant comes from nowhere. After the first day every new house is set up by an old
//! one: a desk in another town that feeds a family of its own stands alone, and so does a
//! family of goods that has grown under a roof with others. Its first coin and goods are
//! what the old house had there, and it belongs to the same people.
//!
//! When a house ends its lenders come first and its owners last. When it cannot pay, the bank
//! names somebody who takes it over with the debt it can bear, and the old owners have
//! nothing left.

use crate::Trade;
use crate::carrier::Carrier;
use crate::common::{Common, alive, wage};
use crate::fares::{self, first_rounds};
use crate::given::*;
use crate::house::{Desk, Event, House, Out, Seat, Shelf, days, told};
use crate::purses::{own_deal, same_owners};
use base::*;
use board::{Look, Opening, Tray, What};
use books::{BookAct, Why};
use market::Habit;

impl Trade {
    /// The first day. Towns have no line on the board yet; they are numbered in the order of
    /// the plan.
    pub(crate) fn begin(look: &Look, opening: &Opening, tray: &mut Tray) -> Trade {
        let mut trade = Trade { common: Common::new(look), ..Trade::default() };
        trade.common.rates = fares::first(look);
        trade.common.costs = trade.common.rates.clone();
        trade.common.seeks_owners = true;
        for (at, plan) in opening.towns.iter().enumerate() {
            let town = TownId::new(at);
            let people = (plan.people + plan.country_people) as f64;
            let key = key_of(&plan.name).and(at as u64);
            let carrier = trade.new_carrier(look, town, key, Coin::from_f64(people * look.given(&FIRST_CARRIER_COIN)), None, tray);
            // What goes from here to other towns in a usual year, and what goes out to the villages.
            let between = opening.year.get(at).map_or(0.0, |y| y.hauls.0);
            trade.carriers[carrier].always = [between, first_rounds(look, plan.country_people as f64)];
            // A small town has a few merchants who deal in everything between them, a large
            // one has somebody for each family of goods.
            let mut families: Vec<(u8, f64)> = trade.common.families.iter().enumerate().map(|(i, f)| (i as u8, f.weight)).collect();
            families.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            let early = families.iter().filter(|f| trade.common.families[f.0 as usize].early).count().max(1);
            let houses = ((people / look.given(&HEADS_A_HOUSE)).floor() as usize).clamp(1, early);
            let whole: f64 = families.iter().map(|f| f.1).sum::<f64>().max(1e-9);
            for h in 0..houses {
                // What nobody can make yet falls to one or other of them, for when it comes.
                let (late, now): (Vec<_>, Vec<_>) = families.iter().copied().partition(|f| !trade.common.families[f.0 as usize].early);
                let mine: Vec<(u8, f64)> = now.iter().chain(&late).enumerate().filter(|(i, _)| i % houses == h).map(|(_, f)| *f).collect();
                let share = mine.iter().map(|f| f.1).sum::<f64>() / whole;
                let id = trade.new_house(look, town, key.and(h as u64 + 1), mine.iter().map(|f| f.0).collect(), None, tray);
                trade.houses[id].first_coin = Coin::from_f64(people * look.given(&FIRST_COIN) * share);
            }
        }
        for at in 0..opening.year.len() { trade.old_custom(look, opening, at, tray); }
        trade
    }

    /// What comes to a town in a usual year from others is brought by a merchant of the town who deals in
    /// such things. He has a desk where he buys it, some weeks of it on the shelf at home, and what he
    /// bought last week at the other end.
    fn old_custom(&mut self, look: &Look, opening: &Opening, at: usize, tray: &mut Tray) {
        let to = TownId::new(at);
        self.common.crowd.grow_to(opening.towns.len());
        for (good, from, a_year) in &opening.year[at].comes {
            let (good, from, a_week) = (*good, *from, a_year.a_week().0);
            let price = |t: TownId| look.board.wares.row(t)[look.facts.ware(facts::Ware::Good(good)).index()].price.map_or(0.0, Price::to_f64);
            let (fetches, costs) = (price(to), price(from));
            let Some(family) = self.common.families.iter().position(|f| f.goods.contains(&good)) else { continue };
            let Some(h) = self.houses.iter_mut().find(|h| h.home() == to && h.families.contains(&(family as u8))) else { continue };
            let weeks = 2.0 + h.safe_new(look, &self.common, to, good, fetches, fetches.min(costs.max(fetches * 0.5)));
            // What would not pay for the waybill goes with somebody's cousin.
            if fetches <= 0.0 || a_week * fetches * weeks < look.given(&LOT_HOURS) * cost::wage(look, to, self.common.labourer.unwrap_or(TradeId(0))) || !self.common.stirs[good] { continue; }
            let far = opening.towns[at].at.far(opening.towns[from.index()].at) / 1000.0;
            let mut events = Vec::new();
            let there = h.desk_for(look, &self.common, from, tray);
            let buys = h.shelf_for(look, good, there as u8, &mut events);
            h.shelves[buys].buys = true;
            let sells = h.shelf_for(look, good, 0, &mut events);
            let s = &mut h.shelves[sells];
            s.sells += a_week as f32;
            s.goes = s.sells;
            s.worth = fetches as f32;
            s.want = s.sells * weeks as f32;
            s.lead = (far / look.given(&A_DAY_KM) + 1.0) as f32 / 7.0;
            s.paid = fetches.min(costs.max(fetches * 0.5)) as f32;
            h.desks[there].outlay += (a_week * fetches) as f32;
            h.first_stock.push((0, good, Amount::from_f64(a_week * weeks)));
            h.first_stock.push((there as u8, good, Amount::from_f64(a_week)));
            for e in events {
                if let Event::Shelf { town, good, by } = e { let c = self.common.crowd_mut(town, good); c.shelves = (c.shelves as i32 + by).max(0) as u16; }
            }
        }
    }

    fn habit(look: &Look, key: Key) -> Habit { Habit::draw(look.givens, look.chance.who(key).why("habit"), look.given(&cost::WAITING), look.given(&DIFFER)) }

    pub(crate) fn new_house(&mut self, look: &Look, town: TownId, key: Key, families: Vec<u8>, from: Option<MerchantId>, tray: &mut Tray) -> usize {
        let at = self.houses.len();
        let id = self.seats.add(Seat::House(at as u32));
        let mut house = House::new(look, &self.common, id, key, town, families, Self::habit(look, key));
        house.from = from;
        tray.book(house.party(), 0, BookAct::Open { owner: house.party(), town });
        self.houses.push(house);
        at
    }

    fn new_carrier(&mut self, look: &Look, town: TownId, key: Key, coin: Coin, from: Option<MerchantId>, tray: &mut Tray) -> usize {
        let at = self.carriers.len();
        let id = self.seats.add(Seat::Carrier(at as u32));
        let key = key.and(key_of("carrier").0);
        let mut c = Carrier::new(look, id, key, town, Self::habit(look, key));
        c.first_coin = coin;
        c.from = from;
        tray.book(c.party(), 0, BookAct::Open { owner: c.party(), town });
        self.carriers.push(c);
        at
    }

    /// A purse and a store are open. Whoever has something coming to them gets it now.
    pub(crate) fn opened(&mut self, look: &Look, id: MerchantId, purse: PurseId, store: StoreId, tray: &mut Tray) {
        let town = look.books.purse(purse).home;
        match self.seats.get(id).copied() {
            Some(Seat::House(at)) => {
                let at = at as usize;
                let h = &mut self.houses[at];
                let me = h.party();
                let Some(d) = h.desks.iter().position(|d| d.town == town && d.purse.is_none()) else { return };
                h.desks[d].purse = Some(purse);
                h.desks[d].store = Some(store);
                h.desks[d].days = days(look, &self.common, town);
                if d == 0 && h.first_coin.is_some() {
                    let coin = std::mem::take(&mut h.first_coin);
                    tray.book(me, 0, BookAct::Coin { purse, coin });
                }
                let stock: Vec<(GoodId, Amount)> = h.first_stock.iter().filter(|s| s.0 as usize == d && s.2.is_some()).map(|s| (s.1, s.2)).collect();
                h.first_stock.retain(|s| s.0 as usize != d);
                if !stock.is_empty() { tray.book(me, 0, BookAct::Run { store, takes: Vec::new(), gives: stock, why: Why::ByHand, rest: books::Rest::Usual }); }
                // Only in its first days: a desk opened later is its own affair.
                if look.day - h.since > 7 {
                    h.from = None;
                }
                let key = h.key.and(key_of("owner").0);
                let parent = match h.from.and_then(|p| self.seats.get(p).copied()) {
                    Some(Seat::House(parent)) => parent,
                    // The carrier has put up the coin, and those who own his yard own the house.
                    Some(Seat::Carrier(c)) => {
                        let coin = h.venture.map_or(Coin::NONE, |v| Coin::from_f64(v.coin as f64));
                        h.from = None;
                        let c = &self.carriers[c as usize];
                        same_owners(look, c.party(), me, key, purse, tray);
                        if let Some(from) = c.purse { tray.book(c.party(), 0, BookAct::Pay { from, to: purse, most: coin, why: Why::Founded }); }
                        return;
                    }
                    None | Some(Seat::Ended) => return,
                };
                if d == 0 {
                    same_owners(look, self.houses[parent as usize].party(), me, key, purse, tray);
                }
                self.hand_down(look, parent as usize, at, d, tray);
            }
            Some(Seat::Carrier(at)) => {
                let at = at as usize;
                let me = self.carriers[at].party();
                self.carriers[at].purse = Some(purse);
                self.carriers[at].store = Some(store);
                let coin = self.carriers[at].first_coin;
                let key = self.carriers[at].key.and(key_of("owner").0);
                match self.carriers[at].from.take().and_then(|p| self.seats.get(p).copied()) {
                    Some(Seat::Carrier(p)) => {
                        let p = &self.carriers[p as usize];
                        same_owners(look, p.party(), me, key, purse, tray);
                        if let Some(from) = p.purse {
                            tray.book(p.party(), 0, BookAct::Pay { from, to: purse, most: coin, why: Why::Founded });
                        }
                    }
                    _ if coin.is_some() => tray.book(me, 0, BookAct::Coin { purse, coin }),
                    _ => {}
                }
            }
            None | Some(Seat::Ended) => {}
        }
    }

    /// The goods and coin of the old house in this town go to the new one, for the goods that
    /// it deals in now.
    fn hand_down(&mut self, look: &Look, parent: usize, child: usize, d: usize, tray: &mut Tray) {
        // A desk that has set up alone only buys where it came from. What lies there is on the shelves of the old house, which goes on selling it.
        if d != 0 && self.houses[child].home() != self.houses[parent].home() { return; }
        let town = self.houses[child].desks[d].town;
        let Some((to_purse, to_store)) = self.houses[child].desks[d].open() else { return };
        let p = &self.houses[parent];
        let Some(from) = p.desk_in(town) else { return };
        let Some((purse, store)) = p.desks[from].open() else { return };
        // All that is on its way to this desk, whether the books have moved it in yet or not.
        let under = |good: GoodId| p.trips.iter().filter(|t| t.good == good && t.to as usize == from).map(|t| t.amount).sum::<Amount>();
        let mut handed = Vec::new();
        // What goes to the daughter house belongs to the same owners as before, and is no loss of the old one: pounds of it.
        let mut gave = 0.0;
        for s in self.houses[child].shelves.iter().filter(|s| s.desk as usize == d) {
            let most = look.books.has(store, s.good) - under(s.good) - p.handed_on(store, s.good);
            if most.is_some() {
                tray.book(p.party(), 0, BookAct::Move { from: store, to: to_store, good: s.good, most, why: Why::Moved });
                handed.push((store, s.good, most));
                gave += most.to_f64() * s.held_at();
            }
        }
        if d == 0 {
            // As much of the coin as it has of the business.
            let value = |h: &House| h.shelves.iter().map(|s| (s.sells * s.worth) as f64).sum::<f64>();
            let (new, old) = (value(&self.houses[child]), value(p));
            let most = look.books.can_pay(purse).share(new / (new + old).max(1e-9));
            tray.book(p.party(), 0, BookAct::Pay { from: purse, to: to_purse, most, why: Why::Founded });
            gave += most.to_f64();
        }
        self.houses[parent].paid_out += gave as f32;
        self.houses[parent].handed.extend(handed);
    }

    /// Somebody sets up for themselves: at the first of these desks whose town has room for him, and where none has, at home with this family of goods.
    pub(crate) fn part(&mut self, look: &Look, parent: MerchantId, desks: &[u8], family: Option<u8>, tray: &mut Tray) {
        let Some(Seat::House(at)) = self.seats.get(parent).copied() else { return };
        let p = &self.houses[at as usize];
        if p.gone.is_some() {
            return;
        }
        // A town that has a house for these goods is served by it, and by the desks of others.
        let has = |town: TownId| self.houses.iter().any(|h| h.gone.is_none() && h.home() == town && h.families.iter().any(|f| p.families.contains(f)));
        let alone = desks.iter().copied().find(|d| p.desks.get(*d as usize).is_some_and(|d| !has(d.town)));
        let (desk, family) = match (alone, family) {
            (Some(desk), _) => (desk, None),
            (None, Some(_)) => (0, family),
            (None, None) => return,
        };
        let town = p.desks[desk as usize].town;
        let p = &mut self.houses[at as usize];
        let families = match family {
            Some(f) => {
                p.families.retain(|g| *g != f);
                vec![f]
            }
            None => p.families.clone(),
        };
        let mine = |s: &Shelf, common: &Common| match family {
            // All the shelves of one family, wherever they are,
            Some(f) => common.family_of[s.good] == f,
            // or all that are at one desk.
            None => s.desk == desk,
        };
        let (go, stay): (Vec<Shelf>, Vec<Shelf>) = p.shelves.iter().copied().partition(|s| mine(s, &self.common));
        p.shelves = stay.into();
        let (old_home, towns) = (p.home(), p.desks.iter().map(|d| d.town).collect::<Vec<_>>());
        let key = p.key.and(look.day.0 as i64 as u64).and(desk as u64);
        // What is on the road to those shelves still comes to the old house, which sells it.
        let coming: Vec<(GoodId, u8)> = p.trips.iter().filter(|t| go.iter().any(|s| s.good == t.good && s.desk == t.to)).map(|t| (t.good, t.to)).collect();
        let mut events = Vec::new();
        for (good, d) in coming {
            let (road, under) = go.iter().find(|s| s.good == good && s.desk == d).map_or((0.0, 0.0), |s| (s.road, s.under));
            let s = p.shelf_for(look, good, d, &mut events);
            p.shelves[s].road = road;
            p.shelves[s].under = under;
        }

        let new = self.new_house(look, town, key, families, Some(parent), tray);
        let common = &self.common;
        let child = &mut self.houses[new];
        for s in go {
            // At home the new house has the desks of the old one in the same towns; a desk
            // that stands alone keeps one where it came from, to buy there.
            let d = child.desk_for(look, common, towns[s.desk as usize], tray) as u8;
            let shelf = Shelf { desk: d, road: 0.0, under: 0.0, sold: 0.0, stirred: look.day, sent: 0.0, asked: 0.0, letters: Default::default(), ..s };
            if let Err(i) = child.find(s.good, d) {
                child.shelves.insert(i, shelf);
            }
            if family.is_none() && s.sells > 0.0 {
                let d = child.desk_for(look, common, old_home, tray) as u8;
                let i = child.shelf_for(look, s.good, d, &mut events);
                child.shelves[i].buys = true;
            }
        }
        tray.tell(told(look, What::FirmFounded, town, Said::new("merchant.house.founded").with(Arg::Town(town)).with(Arg::Town(old_home)), Some(Said::new("merchant.house.founded.why")), 0.2));
        self.settle(look, events, tray);
    }

    /// A house gives up. Whoever else deals in the same goods in the town takes its goods for
    /// what they are worth. Its coin goes to those whom it owes, and what is over to its owners (`world::over`).
    pub(crate) fn wind_up(&mut self, look: &Look, id: MerchantId, into: Option<TownId>, why: Said, tray: &mut Tray) {
        let Some(Seat::House(at)) = self.seats.get(id).copied() else { return };
        let at = at as usize;
        if self.houses[at].gone.is_some() {
            return;
        }
        let home = self.houses[at].home();
        let town = into.unwrap_or(home);
        let families = self.houses[at].families.clone();
        let heir = (0..self.houses.len())
            .filter(|i| *i != at && self.houses[*i].gone.is_none() && self.houses[*i].desks[0].open().is_some())
            // When the whole town goes, a merchant from anywhere takes what is left.
            .filter(|i| into.is_some() || self.houses[*i].home() == town)
            // A neighbour first; then somebody who deals in the same; then whoever is best off.
            .max_by(|a, b| {
                let near = |i: usize| self.houses[i].home() == town;
                let same = |i: usize| self.houses[i].families.iter().any(|f| families.contains(f));
                near(*a).cmp(&near(*b)).then(same(*a).cmp(&same(*b))).then(self.houses[*a].worth.total_cmp(&self.houses[*b].worth)).then(b.cmp(a))
            });
        // The last merchant of a town that lives on stays, poor as it is, and asks for partners as any other does.
        if heir.is_none() && into.is_none() {
            self.houses[at].venture = None;
            return;
        }
        let me = self.houses[at].party();
        let mut events = Vec::new();
        for s in &self.houses[at].shelves {
            events.push(Event::Shelf { town: self.houses[at].desks[s.desk as usize].town, good: s.good, by: -1 });
        }
        for t in &self.houses[at].trips {
            events.push(Event::Road { town: self.houses[at].desks[t.to as usize].town, good: t.good, by: -t.amount.to_f64() });
        }
        let desks: Vec<Desk> = self.houses[at].desks.clone();
        let stock = self.houses[at].stock(look);
        // Goods of which the heir has the custom from now on: how much a week, and pounds for a measure.
        let mut custom: Vec<(GoodId, f64, f64)> = Vec::new();
        for (n, d) in desks.iter().enumerate() {
            let (Some((_, store)), Some(heir)) = (d.open(), heir) else { continue };
            let there = if d.town == home { town } else { d.town };
            let h = &mut self.houses[heir];
            let desk = h.desk_for(look, &self.common, there, tray);
            // Where the heir has a desk already the goods change hands at once. Elsewhere they
            // come to its home, as part of moving house.
            let Some(to) = h.desks[desk].store.or(h.desks[0].store) else { continue };
            let into_desk = if h.desks[desk].store.is_some() { desk } else { 0 };
            let lies = &look.books.store(store).goods;
            for (good, amount) in lies.iter().filter(|g| self.common.deals_in(g.0)) {
                tray.book(me, 0, BookAct::Move { from: store, to, good: *good, most: *amount, why: Why::Moved });
            }
            // A place for what lies there, and for what is still on the road to it.
            let mut goods: Vec<GoodId> = lies.iter().map(|g| g.0).filter(|g| self.common.deals_in(*g)).collect();
            goods.extend(self.houses[at].trips.iter().filter(|t| t.to as usize == n).map(|t| t.good));
            goods.sort();
            goods.dedup();
            for good in goods {
                let paid = self.houses[at].shelves.iter().find(|s| s.good == good).map_or(0.0, |s| s.paid);
                let old = self.houses[at].find(good, n as u8).ok().map(|i| self.houses[at].shelves[i]);
                let h = &mut self.houses[heir];
                let s = h.shelf_for(look, good, into_desk as u8, &mut events);
                if h.shelves[s].paid <= 0.0 {
                    h.shelves[s].paid = paid;
                }
                // Whoever has always bought it over this counter comes on Monday as ever, and finds another face behind it. But of a shelf that has
                // stood half empty only half of what it meant to sell was ever sold.
                let Some(old) = old.filter(|s| into.is_none() && into_desk == desk && s.sells > 0.0 && s.want > 0.0) else { continue };
                let part = (lies.iter().find(|l| l.0 == good).map_or(0.0, |l| l.1.to_f64()) / old.want as f64).min(1.0);
                if part <= 0.0 { continue; }
                let s = &mut h.shelves[s];
                let new = s.sells <= 0.0;
                s.sells += (old.sells as f64 * part) as f32;
                s.goes += (old.goes as f64 * part) as f32;
                s.want += (old.want as f64 * part) as f32;
                s.asked += old.want as f64 * part;
                if s.worth <= 0.0 { s.worth = old.worth; }
                if new { (s.lead, s.short) = (old.lead, old.short); }
                s.stirred = look.day;
                s.is_meant(look.day);
                custom.push((good, old.sells as f64 * part, paid as f64));
            }
        }
        // And he fetches it from where it was always fetched; where that was several towns, from each a part.
        if let Some(heir) = heir {
            let fetched: Vec<Shelf> = self.houses[at].shelves.iter().filter(|s| s.buys).copied().collect();
            for old in &fetched {
                let a_week: f64 = custom.iter().filter(|c| c.0 == old.good).map(|c| c.1 * c.2).sum::<f64>() / fetched.iter().filter(|s| s.good == old.good).count() as f64;
                if a_week <= 0.0 { continue; }
                let h = &mut self.houses[heir];
                let desk = h.desk_for(look, &self.common, desks[old.desk as usize].town, tray);
                let s = h.shelf_for(look, old.good, desk as u8, &mut events);
                h.shelves[s].buys = true;
                h.desks[desk].outlay += a_week as f32;
            }
        }
        if let Some(heir) = heir {
            for f in &families {
                if !self.houses[heir].families.contains(f) {
                    self.houses[heir].families.push(*f);
                }
            }
            // The heir pays for the goods what is lent on them.
            if let (Some(from), Some(to)) = (self.houses[heir].desks[0].purse, desks[0].purse) {
                tray.book(self.houses[heir].party(), 0, BookAct::Pay { from, to, most: Coin::from_f64(stock * look.given(&judging::IN_A_HURRY)), why: Why::WoundUp });
            }
        }
        let heir = heir.map(|i| self.houses[i].id);
        // What still comes in for those whose shelves had gone to this house goes on to where its own have gone.
        let me = self.houses[at].id;
        for h in self.houses.iter_mut().filter(|h| h.heir == Some(me)) { h.heir = heir; }
        let h = &mut self.houses[at];
        h.gone = Some(look.day);
        h.heir = heir;
        h.shelves.clear();
        h.trips.clear();
        tray.tell(told(look, What::FirmFailed, home, Said::new("merchant.house.ended").with(Arg::Town(home)), Some(why), 0.2));
        self.settle(look, events, tray);
    }

    /// A town has begun. Its first carter comes from the nearest town that has one.
    pub(crate) fn town_founded(&mut self, look: &Look, town: TownId, tray: &mut Tray) {
        let Some(line) = look.board.towns.get(town) else { return };
        self.common.stale.insert(town);
        let mut near: Vec<(f64, TownId)> = look.board.towns_alive().filter(|(t, _)| *t != town).map(|(t, l)| (l.middle.far(line.middle), t)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // The towns round it look over their ways, so that their merchants hear of it.
        self.common.stale.extend(near.iter().take(look.given(&NEAR_TOWNS).max(0.0) as usize).map(|n| n.1));
        if self.carriers.iter().any(|c| c.town == town && c.gone.is_none()) {
            return;
        }
        let from = near.iter().find_map(|(_, t)| self.carriers.iter().position(|c| c.town == *t && c.stands()));
        let coin = from.and_then(|p| self.carriers[p].purse).map_or(Coin::NONE, |p| look.books.can_pay(p).share(look.given(&SETS_UP)));
        let parent = from.map(|p| self.carriers[p].id);
        self.new_carrier(look, town, line.key, coin, parent, tray);
    }

    /// A town is no more. Its merchants wind up, its carters move on with all they have.
    pub(crate) fn town_gone(&mut self, look: &Look, town: TownId, into: Option<TownId>, tray: &mut Tray) {
        // Nobody asks the way to a market that is no more, nor what a cart from there would take, and no cart comes home from there.
        for c in &mut self.carriers { c.homes.retain(|h| h.town != town.0); }
        for row in self.common.legs.rows_mut() { row.retain(|l| l.to != town.0); }
        if let Some(row) = self.common.legs.get_mut(town) { row.clear(); }
        for row in self.common.round.rows_mut().iter_mut().chain(self.common.hopes.rows_mut()) { row.retain(|l| l.to != town.0); }
        for row in self.common.round_by.rows_mut() { row.retain(|r| r.0 != town); }
        for table in [&mut self.common.round, &mut self.common.hopes] { if let Some(row) = table.get_mut(town) { row.clear(); } }
        if let Some(row) = self.common.round_by.get_mut(town) { row.clear(); }
        if let Some(row) = self.common.drives.get_mut(town) { row.clear(); }
        if let Some(row) = self.common.stops.get_mut(town) { row.clear(); }
        for table in [&mut self.common.always, &mut self.travels] {
            if let Some(row) = table.get_mut(town) { row.clear(); }
            for row in table.rows_mut() { row.retain(|t| t.0 != town); }
        }
        let to = into.or_else(|| look.board.next_town(town, |_| true));
        let Some(to) = to else { return };
        for at in 0..self.houses.len() {
            if self.houses[at].gone.is_none() && self.houses[at].home() == town {
                let id = self.houses[at].id;
                self.wind_up(look, id, Some(to), Said::new("merchant.house.ended.town"), tray);
            }
        }
        let Some(old) = self.carriers.iter().position(|c| c.town == town && c.gone.is_none()) else { return };
        self.carriers[old].gone = Some(look.day);
        let Some(new) = self.carriers.iter().position(|c| c.town == to && c.stands()) else { return };
        let me = self.carriers[old].party();
        if let (Some((from, from_store)), Some((purse, store))) = (self.carriers[old].purse.zip(self.carriers[old].store), self.carriers[new].purse.zip(self.carriers[new].store)) {
            self.carriers[old].jobs.all_go(|act| tray.book(me, 0, act));
            tray.book(me, 0, BookAct::Pay { from, to: purse, most: look.books.can_pay(from), why: Why::Moved });
            for (good, amount) in &look.books.store(from_store).goods {
                tray.book(me, 0, BookAct::Move { from: from_store, to: store, good: *good, most: *amount, why: Why::Moved });
            }
        }
        let c = &mut self.carriers[old];
        c.jobs.clear();
        c.waits_h = 0.0;
        c.drove_h = 0.0;
        for w in &mut c.work { w.forget(); }
        c.homes.clear();
    }

    /// Somebody could not pay. The bank has let go of what the house could not bear and names
    /// who takes it over. The old owners come last, and there was nothing left for them. The
    /// house and its goods stay, and it trades on tomorrow; it only stops asking for more until
    /// it has counted again. One that has given up has no counter behind which anybody could stand: what it cannot pay is lost, and that is no news of the town's.
    pub(crate) fn failed(&mut self, look: &Look, id: MerchantId, to: Party, tray: &mut Tray) {
        let me = Party::Merchant(id);
        let (purse, key, town) = match self.seats.get(id).copied() {
            Some(Seat::House(at)) if self.houses[at as usize].gone.is_some() => return,
            Some(Seat::House(at)) => {
                let h = &mut self.houses[at as usize];
                h.borrows = 0.0;
                h.worth = 0.0;
                h.paid_out = 0.0;
                // A new face behind the counter.
                h.trust.since = look.day;
                tray.book(me, 0, BookAct::Anew { who: me });
                (h.desks[0].purse, h.key, h.home())
            }
            Some(Seat::Carrier(at)) if self.carriers[at as usize].gone.is_some() => return,
            Some(Seat::Carrier(at)) => {
                let c = &self.carriers[at as usize];
                (c.purse, c.key, c.town)
            }
            None | Some(Seat::Ended) => return,
        };
        if to == me {
            return;
        }
        let mut has_it = false;
        for (deal, owner, ..) in look.books.owners(me) {
            if owner == to {
                has_it = true;
            } else {
                tray.book(me, 0, BookAct::End { deal });
            }
        }
        if let (false, Some(purse), Some(theirs)) = (has_it, purse, look.books.purses_of(to).first()) {
            tray.book(me, 0, BookAct::Agree(own_deal(key.and(look.day.0 as i64 as u64), me, purse, to, *theirs, 1000, look.day)));
        }
        tray.tell(told(look, What::FirmFailed, town, Said::new("merchant.house.failed").with(Arg::Town(town)), Some(Said::new("merchant.house.failed.why")), 0.3));
    }
}

/// Days after which a house that has ended sends after the others what was still on the road to it. Its books are gone through from the day after (`world::over`).
const GOODS_FOLLOW: i32 = 3;

impl House {
    /// Goods that come in after a house has ended go after the others, to the shop that took those over. For its coin, for what it owes and for what its customers owe it, one
    /// place sees to everybody who is no more (`world::over`).
    pub fn after_end(&mut self, look: &Look, out: &mut Out) {
        let Some(gone) = self.gone else { return };
        let me = self.party();
        let days = look.day - gone;
        if days != GOODS_FOLLOW && days % 30 != 6 { return; }
        let Some(heir) = self.heir.map(Party::Merchant) else { return };
        for from in look.books.stores_of(me) {
            let store = look.books.store(from);
            let Some(to) = look.books.store_at(heir, store.town).or_else(|| look.books.stores_of(heir).first().copied()) else { continue };
            for (good, amount) in &store.goods {
                out.tray.book(me, 0, BookAct::Move { from, to, good: *good, most: *amount, why: Why::Moved });
            }
        }
    }

    /// Has it stood long enough to be asked what it lives on?
    pub fn is_tried(&self, look: &Look) -> bool { look.day.years_since(self.since) >= look.given(&TRIED_YEARS) }
    /// Pounds a year without which it is given up where others deal in the same.
    pub fn has_to_gain(&self, look: &Look, common: &Common) -> f64 { wage(look, common, self.home(), common.labourer) * cost::year_hours(look, self.home()).0 * look.given(&LIVES_ON) }

    /// Once a year, each on its own day: does everything it does still belong together, and
    /// does it live by it?
    pub fn stock_taking(&self, look: &Look, common: &Common, out: &mut Out) {
        // What feeds one family for a year at common work.
        let living = |town: TownId| wage(look, common, town, common.labourer) * cost::year_hours(look, town).0;
        // What he adds to all that his shelves mean to sell is a hope. An empty shelf goes on meaning to sell what it cannot get, and
        // houses with four pounds in the purse and nothing in the store thought for fifteen years that they brought in the living of thirty families. What
        // has come in stands in the books ([`House::reckon`]), and each shelf has its part of that.
        let margin = self.habit.margin.max(0.0);
        let hopes = |s: &Shelf| s.sells as f64 * s.worth as f64 * margin * rate::WEEKS_IN_YEAR;
        let all_hopes: f64 = self.shelves.iter().map(hopes).sum();
        let came = if all_hopes > 0.0 { self.gains.max(0.0) as f64 / all_hopes } else { 0.0 };
        let brings = |s: &Shelf| hopes(s) * came;
        let young = !self.is_tried(look);
        if self.worth <= 0.0 && self.shelves.is_empty() && !young {
            out.events.push(Event::Ends { house: self.id, why: Said::new("merchant.house.ended.nothing") });
            return;
        }
        // Whoever can live by one desk alone. Whether the town has room for them is seen when
        // they ask ([`Trade::part`]). As long as a refusal ended the stock taking, a house with one good desk in an old town asked for it every year, and nothing else in it ever stood alone.
        let lives = |(d, desk): &(usize, &Desk)| {
            let alone: f64 = self.shelves.iter().filter(|s| s.desk as usize == *d).map(brings).sum();
            alone > living(desk.town) && alive(look, desk.town) && desk.open().is_some()
        };
        let desks: Vec<u8> = self.desks.iter().enumerate().skip(1).filter(lives).map(|(d, _)| d as u8).collect();
        // Where others deal in the same, a shop that does not feed a family is given up when it has stood for two years, and they have its customers. The
        // last months count most in what it gained, and those before the last year for a third of it still ([`House::gains`]).
        let all = self.gains as f64;
        let others = || self.families.iter().all(|f| common.goods_of(*f).any(|g| common.crowd(self.home(), g).shelves > self.find(g, 0).is_ok() as u16));
        if !young && self.venture.is_none() && all < self.has_to_gain(look, common) && others() {
            out.events.push(Event::Ends { house: self.id, why: Said::new("merchant.house.ended.little") });
            return;
        }
        let mut family = None;
        if self.families.len() > 1 {
            let by_family = |f: u8| self.shelves.iter().filter(|s| common.family_of[s.good] == f).map(brings).sum::<f64>();
            let feeds = living(self.home());
            let whole: f64 = self.families.iter().map(|f| by_family(*f)).sum();
            family = self.families.iter().map(|f| (by_family(*f), *f)).filter(|(b, _)| *b > feeds && whole - b > feeds).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, f)| f);
        }
        if !desks.is_empty() || family.is_some() { out.events.push(Event::Part { parent: self.id, desks, family }); }
    }
}
