//! A merchant house: one family's business in one town, in one kind of goods or a few.
//!
//! It has a desk at home and one in each town it deals with. A desk is a purse and a store:
//! nothing of the house can lie, be paid or be sold where it has none. On a shelf lies one
//! good at one desk, with what the house thinks about it.

use crate::common::{Common, SERVICES, weekday};
use base::*;
use board::{Happening, Look, TrustLine, Tray};
use books::BookAct;
use facts::Ware;
use market::Habit;
use serde::{Deserialize, Serialize};

/// Who a merchant's id belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Seat {
    House(u32),
    Carrier(u32),
    /// A house that has given up and whose books are closed.
    Ended,
}

/// The tags on a carrier's week, whose answers matter: from here on, one for each kind of way.
/// Everything below is the number of a trip.
pub(crate) const RUN: u32 = u32::MAX - 255;
/// And of the seats that a carrier makes ready.
pub(crate) const SEATS: u32 = RUN - 1;

/// What is on the road when a load has come. Loads are whole numbers of the smallest measure, and so is what is left of them: a crumb of the sum was taken for a load
/// that is still under way, and nothing was stolen from such a shelf any more.
fn without(road: f64, load: Amount) -> f64 { (Amount::from_f64(road) - load).at_least_none().to_f64() }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct House {
    pub id: MerchantId,
    pub key: Key,
    /// By their places in the list of families.
    pub families: Vec<u8>,
    pub habit: Habit,
    pub since: Day,
    pub gone: Option<Day>,
    /// The first is home.
    pub desks: Vec<Desk>,
    /// In the order of the goods, then of the desks.
    pub shelves: Shelves,
    pub trips: Vec<Trip>,
    /// What was given to a daughter house this evening. The books move it tomorrow morning, and
    /// until then it seems to lie on the shelf still: whoever sent or sold it once more would
    /// send and sell what is under seal beside it.
    pub handed: Vec<(StoreId, GoodId, Amount)>,
    pub next_trip: u32,
    /// Promises by which it owes a bank.
    pub loans: Vec<DealId>,
    /// The weekday on which it counts its coin.
    pub reckons: u8,
    /// Coin that a region begins with, put in when the purse is open.
    pub first_coin: Coin,
    /// What lies on its shelves when a region begins, by desk: put in when each store is open.
    pub first_stock: Vec<(u8, GoodId, Amount)>,
    /// The house it came out of, or the carrier who set it up, until it has got its share.
    pub from: Option<MerchantId>,
    /// What whoever set it up on his own thought it out to be, until somebody has put his coin in.
    pub venture: Option<Venture>,
    /// Who that was.
    pub set_up: Option<Founder>,
    /// How it stands in trade, as it says on the board; and what it owes for goods, and others owe it.
    pub trust: TrustLine,
    pub owes: f32,
    pub owed: f32,
    /// Pounds that it would still borrow, by its last reckoning.
    pub borrows: f32,
    /// What a pound has to bring before he lays it out, beside his usual margin. Nought while there is coin for
    /// everything he has a use for.
    pub pinch: f32,
    /// How often there was no coin for what it meant to lay out, and weeks of that which stay in the purse since
    /// ([`crate::stores`]).
    pub broke: judging::Short,
    pub purse_weeks: f32,
    /// What it had when it last counted, and what it has paid out since; a year's gain,
    /// gliding: from nought when it begins, and each week weighs a fiftieth less than the next.
    pub worth: f32,
    pub paid_out: f32,
    pub gains: f32,
    /// Until when it waits for partners, if it has asked for some.
    pub asked: Option<Day>,
    /// Who took over its goods when it ended.
    pub heir: Option<MerchantId>,
}

/// Who has opened a second shop ([`crate::rivals`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Founder { Clerk, Carrier, Drover }

/// Pounds that a new house needs, and what each of them should bring in a year.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Venture { pub coin: f32, pub earns: f32, pub who: Founder }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Desk {
    pub town: TownId,
    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,
    /// Pounds laid out here in a week, gliding, and what it meant to lay out in this one.
    pub outlay: f32,
    pub meant: f32,
    /// Of what lies in its purse, so much is due to others within the month for goods had on trust, less what comes in.
    pub bound: f32,
    /// Hours at the counter, hours of a clerk and thousands of letters not yet had.
    pub due: [f32; SERVICES],
    /// The weekdays on which services, shop rooms and safe loans meet here.
    pub days: [u8; SERVICES + 2],
    /// Shop rooms rented here.
    pub rooms: Vec<DealId>,
}
pub(crate) const ROOMS: usize = SERVICES;
pub(crate) const LOANS: usize = SERVICES + 1;

/// One good at one desk. Amounts are in the good's own measure.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Shelf {
    pub good: GoodId,
    pub desk: u8,
    /// The weekday on which this good meets in this town.
    pub weekday: u8,
    /// The house buys this good here, for this shelf or for another.
    pub buys: bool,
    /// Sold in a week here, gliding, with what he believes that he would have sold while the shelf was empty; and since the last market day.
    pub sells: f32,
    pub sold: f32,
    /// Of what was sold since then, what went to a merchant who has it for sale in the same town. That is no custom: with three shelves of pumps in a street
    /// each sold them to the next, each took what he had sold for what the town uses, and laid in more.
    pub passed: f32,
    /// What it has really sold in a week, on the mean of a year.
    pub goes: f32,
    /// How much he put out at his price on the last market day.
    pub put: f32,
    /// What a sack is thought to fetch here, by the last market day.
    pub worth: f32,
    /// The price that is written on the door, for what has one (`market::Habit::tag`).
    pub tag: Price,
    /// How much there ought to be, and how much is fetched at one time.
    pub want: f32,
    pub lot: f32,
    /// Pounds paid for what lies here, the way included, for one measure.
    pub paid: f32,
    /// On its way here, all of it; and the part of it that is in the store already, by the
    /// books, and cannot be touched before it has come.
    pub road: f64,
    pub under: f64,
    /// Weeks from asking for more until it is here.
    pub lead: f32,
    /// Of what there ought to be, what is laid in for the weeks in which it would be dear to bring; and
    /// the town it comes from, where the way has such weeks.
    pub laid: f32,
    pub comes: Option<TownId>,
    /// And of it, what is bought here after the harvest to last until the next. That lies where it was reaped: nobody sends it to another town before
    /// somebody there wants to eat it.
    pub season: f32,
    /// The last day on which anything came or went.
    pub stirred: Day,
    /// How often the town ran short of it.
    pub short: judging::Short,
    /// All that was ever sent here, and all that was ever added at home to what there ought to be; and what the man at this
    /// desk has written home on the last market days, the newest anywhere among them.
    pub sent: f64,
    pub asked: f64,
    pub letters: [Letter; LETTERS_KEPT],
}

/// What the man at a desk writes home on a market day of one good: what a sack fetches there, how much there ought to be,
/// what lies there or is on its way, and how much had been sent when he wrote. It is read when it has come.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Letter { pub day: Option<Day>, pub worth: f32, pub want: f32, pub laid: f32, pub season: f32, pub sells: f32, pub lot: f32, pub has: f32, pub sent: f64, pub asked: f64 }

/// The shelves of a house, in the order of the goods, then of the desks. Beside them lie the good, the desk and the weekday of each by
/// themselves, close together: a house with a hundred shelves asks twice a day whose market day it is, and some thousand times where one of
/// them stands. None of the three ever changes while the shelf is there.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shelves { all: Vec<Shelf>, keys: Vec<(GoodId, u8, u8)> }

impl Shelves {
    pub fn insert(&mut self, at: usize, s: Shelf) {
        self.keys.insert(at, (s.good, s.desk, s.weekday));
        self.all.insert(at, s);
    }
    pub fn remove(&mut self, at: usize) {
        self.keys.remove(at);
        self.all.remove(at);
    }
    pub fn clear(&mut self) { *self = Shelves::default(); }
    pub fn weekday(&self, at: usize) -> u8 { self.keys[at].2 }
    fn find(&self, good: GoodId, desk: u8) -> Result<usize, usize> { self.keys.binary_search_by_key(&(good, desk), |k| (k.0, k.1)) }
    /// Those with one good: a handful at the most, one at each desk.
    fn of(&self, good: GoodId) -> std::ops::Range<usize> {
        let from = self.keys.partition_point(|k| k.0 < good);
        from..from + self.keys[from..].iter().take_while(|k| k.0 == good).count()
    }
}
impl From<Vec<Shelf>> for Shelves {
    fn from(all: Vec<Shelf>) -> Shelves { Shelves { keys: all.iter().map(|s| (s.good, s.desk, s.weekday)).collect(), all } }
}
impl std::ops::Deref for Shelves {
    type Target = [Shelf];
    fn deref(&self) -> &[Shelf] { &self.all }
}
impl std::ops::DerefMut for Shelves {
    fn deref_mut(&mut self) -> &mut [Shelf] { &mut self.all }
}
impl<'a> IntoIterator for &'a Shelves {
    type Item = &'a Shelf;
    type IntoIter = std::slice::Iter<'a, Shelf>;
    fn into_iter(self) -> Self::IntoIter { self.all.iter() }
}
impl Serialize for Shelves {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> { self.all.serialize(to) }
}
impl<'de> Deserialize<'de> for Shelves {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> { Vec::<Shelf>::deserialize(from).map(Shelves::from) }
}

/// So many weeks of letters. No news takes longer that anybody would send a cart by.
pub(crate) const LETTERS_KEPT: usize = 6;

impl Shelf {
    /// What is known of this shelf at home, where they have read whatever was written here up to a day: the last of those letters.
    /// In the first weeks of a game there is none, and the first one speaks for the years before.
    pub fn as_told(&self, today: Day, read: Day) -> Letter {
        let come = self.letters.iter().filter(|l| l.day.is_some_and(|d| d <= read)).max_by_key(|l| l.day);
        let first = || self.letters.iter().filter(|l| l.day.is_some()).min_by_key(|l| l.day);
        come.or_else(first).copied().unwrap_or(Letter { has: 0.0, sent: 0.0, ..self.letter(today, 0.0) })
    }
    fn letter(&self, on: Day, has: f64) -> Letter { Letter { day: Some(on), worth: self.worth, want: self.want, laid: self.laid, season: self.season, sells: self.sells, lot: self.lot, has: has as f32, sent: self.sent, asked: self.asked } }
    /// Whoever begins something at a desk far from home knows what he meant it to be, and waits for no letter.
    pub fn is_meant(&mut self, today: Day) {
        if self.letters.iter().all(|l| l.day.is_none()) { self.letters[0] = self.letter(today - calendar::DAYS_IN_YEAR, 0.0); }
    }
    /// The oldest one is no longer needed.
    pub fn writes(&mut self, today: Day, has: f64) {
        let letter = self.letter(today, has);
        if let Some(l) = self.letters.iter_mut().min_by_key(|l| l.day) { *l = letter; }
    }
}

/// Goods on the road. The books have them in the store they are going to; nobody can sell
/// them before the day on which they come.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Trip {
    pub id: u32,
    pub good: GoodId,
    pub from: u8,
    pub to: u8,
    /// The town whose carriers have it.
    pub by: TownId,
    pub amount: Amount,
    pub coin: Coin,
    pub comes: Day,
    /// It goes round by the roads.
    pub round: bool,
    /// The water on its way that freezes first.
    pub ice: Option<LinkId>,
    /// The books have moved it.
    pub left: bool,
}

/// What the houses of one batch want done: on the tray, and to things all of them share.
#[derive(Default)]
pub(crate) struct Out {
    pub tray: Tray,
    pub events: Vec<Event>,
}

pub(crate) enum Event {
    /// Handed to the carriers of one of the two towns, for this place on the cart.
    Sent { load: crate::common::Load, way: crate::legs::Way, tonnes: f64 },
    /// So many tonnes more would have gone, if the carriers had had room for them.
    Stays { from: TownId, to: TownId, good: GoodId, tonnes: f64 },
    /// A part of a journey in the trains of another town.
    Aside(crate::drives::Aside),
    Road { town: TownId, good: GoodId, by: f64 },
    /// A load that was due is held by the ice, and not here before tomorrow.
    Waits { from: TownId, to: TownId, good: GoodId, by: MerchantId, trip: u32 },
    Shelf { town: TownId, good: GoodId, by: i32 },
    /// Somebody would set up for themselves, with one of these desks or, where none of their towns has room, with one family of goods.
    Part { parent: MerchantId, desks: Vec<u8>, family: Option<u8> },
    /// A house gives up. Its goods go to whoever deals on.
    Ends { house: MerchantId, why: Said },
    SeeksOwner,
}

impl Event {
    pub fn load(&self) -> Option<crate::common::Load> { if let Event::Sent { load, .. } = self { Some(*load) } else { None } }
}

impl Desk {
    pub fn new(look: &Look, common: &Common, town: TownId) -> Desk {
        Desk { town, purse: None, store: None, outlay: 0.0, meant: 0.0, bound: 0.0, due: [0.0; SERVICES], days: days(look, common, town), rooms: Vec::new() }
    }
    pub fn open(&self) -> Option<(PurseId, StoreId)> { self.purse.zip(self.store) }
}

pub(crate) fn days(look: &Look, common: &Common, town: TownId) -> [u8; SERVICES + 2] {
    let mut days = [0; SERVICES + 2];
    for (day, good) in days.iter_mut().zip(common.services) {
        if let Some(g) = good {
            *day = weekday(look, town, look.facts.ware(Ware::Good(g)));
        }
    }
    days[ROOMS] = common.shop_room.map_or(0, |w| weekday(look, town, w));
    days[LOANS] = common.safe_loan.map_or(0, |w| weekday(look, town, w));
    days
}

impl Shelf {
    /// Pounds at which a measure of what lies here stands in the books of the house: what was paid for it, or what it fetches if that is less.
    pub fn held_at(&self) -> f64 { self.paid.min(self.worth.max(self.paid * 0.1)) as f64 }
    /// So much more comes in, at so many pounds a measure with the way. What was there before stays at what it cost.
    ///
    /// Before was once what there ought to be and not what there was. A house that meant to have seventy thousand tonnes of hay
    /// and had none bought eighty at three hundred pounds each, believed that they had cost it seven, meant to have more of what
    /// sold so far above that, and had twenty-five thousand pounds less a week later.
    pub fn takes_in(&mut self, before: f64, new: f64, each: f64) {
        let before = if self.paid > 0.0 { before.max(0.0) } else { 0.0 };
        if new > 0.0 { self.paid = ((self.paid as f64 * before + each * new) / (before + new)) as f32; }
    }
    pub fn new(look: &Look, town: TownId, good: GoodId, desk: u8) -> Shelf {
        Shelf {
            good,
            desk,
            weekday: weekday(look, town, look.facts.ware(Ware::Good(good))),
            buys: false,
            sells: 0.0,
            goes: 0.0,
            sold: 0.0,
            passed: 0.0,
            put: 0.0,
            worth: 0.0,
            tag: Price(0),
            want: 0.0,
            lot: 0.0,
            paid: 0.0,
            road: 0.0,
            under: 0.0,
            lead: 1.0,
            laid: 0.0,
            comes: None,
            season: 0.0,
            stirred: look.day,
            short: Default::default(),
            sent: 0.0,
            asked: 0.0,
            letters: Default::default(),
        }
    }
}

impl House {
    pub fn new(look: &Look, common: &Common, id: MerchantId, key: Key, home: TownId, families: Vec<u8>, habit: Habit) -> House {
        House {
            id,
            key,
            families,
            habit,
            since: look.day,
            gone: None,
            desks: vec![Desk::new(look, common, home)],
            shelves: Shelves::default(),
            trips: Vec::new(),
            handed: Vec::new(),
            next_trip: 1,
            loans: Vec::new(),
            reckons: (key.0 % 7) as u8,
            first_coin: Coin::NONE,
            first_stock: Vec::new(),
            from: None,
            venture: None,
            set_up: None,
            trust: TrustLine { since: look.day, town: home, ..TrustLine::default() },
            owes: 0.0,
            owed: 0.0,
            borrows: 0.0,
            pinch: 0.0,
            broke: Default::default(),
            purse_weeks: 1.0,
            worth: 0.0,
            paid_out: 0.0,
            gains: 0.0,
            asked: None,
            heir: None,
        }
    }
    pub fn party(&self) -> Party { Party::Merchant(self.id) }
    pub fn home(&self) -> TownId { self.desks[0].town }
    pub fn desk_in(&self, town: TownId) -> Option<usize> { self.desks.iter().position(|d| d.town == town) }

    /// What it buys and sells in a usual month when a country is laid out, for whoever writes down what it owes and is owed.
    pub fn trades(&self, look: &Look, tray: &mut Tray) {
        let none = (Price::default(), Amount::NONE);
        for s in &self.shelves {
            let desk = &self.desks[s.desk as usize];
            let Some((purse, store)) = desk.open() else { continue };
            let ware = look.facts.ware(Ware::Good(s.good));
            let Some(price) = crate::common::line(look, desk.town, ware).price else { continue };
            // What is bought here for a shelf at home is sold there.
            let a_week = if s.buys { self.of(s.good).map(|i| self.shelves[i].sells as f64).sum::<f64>() } else { s.sells as f64 };
            let amount = Amount::from_f64(a_week * rate::WEEKS_IN_MONTH);
            if !amount.is_some() { continue; }
            if s.buys {
                tray.bid(desk.town, ware, market::Bid { who: self.party(), purse, store: Some(store), steps: [(price, amount), none, none, none], spend: price.of(amount), days: market::TRUST_FIRST, pledge: None });
            } else {
                tray.ask(desk.town, ware, market::Ask { who: self.party(), purse, store: Some(store), amount, least: price, each: None, what: None });
            }
        }
    }

    /// The desk in a town, opened if there is none. It can be used some days later.
    pub fn desk_for(&mut self, look: &Look, common: &Common, town: TownId, tray: &mut Tray) -> usize {
        if let Some(at) = self.desk_in(town) {
            // It may have been closed for want of use.
            if self.desks[at].open().is_none() { tray.book(self.party(), 0, BookAct::Open { owner: self.party(), town }); }
            return at;
        }
        self.desks.push(Desk::new(look, common, town));
        tray.book(self.party(), 0, BookAct::Open { owner: self.party(), town });
        self.desks.len() - 1
    }

    /// Where a shelf stands in the list, or where it would.
    pub fn find(&self, good: GoodId, desk: u8) -> Result<usize, usize> { self.shelves.find(good, desk) }
    /// All shelves with one good.
    pub fn of(&self, good: GoodId) -> std::ops::Range<usize> { self.shelves.of(good) }

    /// A shelf for a good at a desk, put up if there is none.
    pub fn shelf_for(&mut self, look: &Look, good: GoodId, desk: u8, out: &mut Vec<Event>) -> usize {
        match self.find(good, desk) {
            Ok(at) => at,
            Err(at) => {
                let town = self.desks[desk as usize].town;
                self.shelves.insert(at, Shelf::new(look, town, good, desk));
                out.push(Event::Shelf { town, good, by: 1 });
                at
            }
        }
    }

    /// What really lies on a shelf and can be sold today.
    pub fn lies(&self, look: &Look, at: usize) -> f64 {
        let s = &self.shelves[at];
        let Some(store) = self.desks[s.desk as usize].store else { return 0.0 };
        (look.books.has(store, s.good).to_f64() - s.under - self.handed_on(store, s.good).to_f64()).max(0.0)
    }

    /// What this house has of a good at a desk, all of which has its part in what a measure of it cost: what lies there, under seal or not, and
    /// what is on its way there and still in the store that it leaves.
    pub fn at_hand(&self, look: &Look, at: usize) -> f64 {
        let s = &self.shelves[at];
        let Some(store) = self.desks[s.desk as usize].store else { return 0.0 };
        (look.books.has(store, s.good).to_f64() - self.handed_on(store, s.good).to_f64()).max(0.0) + (s.road - s.under).max(0.0)
    }

    /// What a daughter house gets of a good in a store tomorrow morning.
    pub fn handed_on(&self, store: StoreId, good: GoodId) -> Amount { self.handed.iter().filter(|h| h.0 == store && h.1 == good).map(|h| h.2).sum() }

    /// What was on the road and is due today comes in.
    pub fn arrivals(&mut self, look: &Look, out: &mut Out) {
        let mut at = 0;
        while at < self.trips.len() {
            let t = self.trips[at];
            // A load the books never moved is forgotten after a while.
            if t.comes > look.day || (!t.left && t.comes + 7 > look.day) {
                at += 1;
                continue;
            }
            // The boat lies in the ice with everything that is in it.
            if t.left && crate::ice::holds(look, t.ice) {
                self.trips[at].comes = look.day + 1;
                let (from, to) = (self.desks[t.from as usize].town, self.desks[t.to as usize].town);
                out.events.push(Event::Waits { from, to, good: t.good, by: self.id, trip: t.id });
                at += 1;
                continue;
            }
            self.trips.swap_remove(at);
            self.come(look, &t, out);
        }
    }

    fn come(&mut self, look: &Look, t: &Trip, out: &mut Out) {
        let by = t.amount.to_f64();
        out.events.push(Event::Road { town: self.desks[t.to as usize].town, good: t.good, by: -by });
        if let Ok(s) = self.find(t.good, t.to) {
            let s = &mut self.shelves[s];
            s.road = without(s.road, t.amount);
            if t.left {
                s.under = without(s.under, t.amount);
                s.stirred = look.day;
            }
        }
    }

    /// The books say how much of a load really left. What did not is not on the road.
    pub fn left(&mut self, look: &Look, id: u32, moved: Amount, events: &mut Vec<Event>) -> Option<Trip> {
        let at = self.trips.iter().position(|t| t.id == id && !t.left)?;
        let less = (self.trips[at].amount - moved).at_least_none();
        let trip = &mut self.trips[at];
        trip.left = true;
        trip.amount = moved;
        let trip = *trip;
        if moved.is_none() {
            self.trips.swap_remove(at);
        }
        if less.is_some() {
            events.push(Event::Road { town: self.desks[trip.to as usize].town, good: trip.good, by: -less.to_f64() });
        }
        if let Ok(s) = self.find(trip.good, trip.to) {
            let s = &mut self.shelves[s];
            s.road = without(s.road, less);
            s.under += moved.to_f64();
            s.stirred = look.day;
        }
        moved.is_some().then_some(trip)
    }

    /// What the coin at a desk can still buy: not what is due to others soon.
    pub fn spare(&self, look: &Look, desk: usize) -> Coin {
        let d = &self.desks[desk];
        d.purse.map_or(Coin::NONE, |p| (look.books.can_pay(p) - Coin::from_f64(d.bound as f64)).at_least_none())
    }
    /// Coin in all its purses.
    pub fn coin(&self, look: &Look) -> Coin { self.desks.iter().filter_map(|d| d.purse).map(|p| look.books.can_pay(p)).sum() }
    /// What lies on its shelves and is under way, at what was paid for it.
    pub fn stock(&self, look: &Look) -> f64 {
        self.shelves
            .iter()
            .filter_map(|s| Some(look.books.has(self.desks[s.desk as usize].store?, s.good).to_f64() * s.held_at()))
            .sum()
    }
}

pub(crate) fn told(look: &Look, what: board::What, town: TownId, said: Said, because: Option<Said>, weight: f32) -> Happening {
    Happening { day: look.day, what, of: vec![board::Thing::Town(town)], at: look.board.towns.get(town).map(|t| t.middle), said, because, weight }
}
