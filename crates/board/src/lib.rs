//! The board in the market place: what everybody can see of everybody else, as it
//! stood last night.
//!
//! This is how the economy's parts work together without knowing each other
//! (`people`, `works`, `fields`, `trade`, `building`, `towns`, `banks`, `state`,
//! `knowing`). A part
//!
//! 1. **looks**: reads the [`Board`], the books, the ground and the ways as they were
//!    left last night ([`Look`]), and its own memory;
//! 2. **acts**: puts what it wants done on its [`Tray`]. It changes nothing itself;
//! 3. **hears** what came of it ([`Done`]);
//! 4. **posts** its own pages of the board for tomorrow, and can write on no other ([`whose`]).
//!
//! Nobody sees what another decides today, so it does not matter which part goes
//! first, all of them can work at once, and one can be taken out and the rest still
//! run. And only a few of each kind decide on any day ([`Look::turn`]), so the board
//! moves a little every day and never all at once.
//!
//! The board is also where every figure on the screen comes from. `record` keeps it
//! month by month; map views, graphs and cards read either. A figure that is not on
//! the board does not exist.

pub mod afield;
pub mod calls;
pub mod cards;
pub mod edits;
pub mod happenings;
pub mod hearing;
pub mod now;
pub mod opening;
pub mod pages;
pub mod today;
pub mod whose;

pub use afield::*;
pub use calls::*;
pub use cards::*;
pub use edits::*;
pub use happenings::*;
pub use hearing::*;
/// By these a line says what was risked and what ran short, for whoever only reads it.
pub use judging::{Of, On};
pub use opening::*;
pub use pages::*;
pub use today::{BedLeft, Today};
pub use whose::*;

use base::*;
use books::{BookAct, BookDone, Books, Kept};
use facts::Catalogue;
use land::{GroundAct, GroundDone, Land, Refused};
use market::{Ask, Bid};
use ways::{WayAct, WayDone, WayRefused, Ways};

/// Everything a part may look at when it decides. All of it as it stood last night.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub day: Day,
    pub facts: &'a Catalogue,
    pub givens: &'a Givens,
    pub board: &'a Board,
    /// A part reads its own lines here, not other people's.
    pub books: &'a Books,
    pub land: &'a Land,
    pub ways: &'a Ways,
    /// Already narrowed to this game. Say who, on which day and why.
    pub chance: Chance,
}

impl Look<'_> {
    /// Is it this one's day for something each does once in `every` days? One in
    /// `every` of them has its turn on any day, drawn afresh in each round
    /// ([`Day::is_turn_of`]).
    pub fn turn(&self, who: Key, every: i32, why: &str) -> bool {
        self.day.is_turn_of(self.chance.who(who), every, why)
    }
    /// The same for whoever looks up only once in each round of so many `days`: one in `every` of those rounds is his. A day drawn out of a month falls between two weekly
    /// reckonings six times out of seven, and whoever asked for it there had his turn once in seven months.
    pub fn turn_among(&self, who: Key, days: i32, every: i32, why: &str) -> bool { Day(self.day.0.div_euclid(days)).is_turn_of(self.chance.who(who), every, why) }
    /// The same for whoever asks it of thousands.
    pub fn turns(&self, every: i32, why: &str) -> Turns { Turns::of(self.chance, self.day, every, why) }
    /// Does this ware meet its buyers in this town today? Goods that spoil or are eaten
    /// meet every week; so does everything else, each on a weekday of its own.
    pub fn meets(&self, town: TownId, ware: WareId) -> bool { self.day.of_week() == self.market_day(town, ware) }
    /// The weekday on which a ware meets in a town, 0 to 6.
    pub fn market_day(&self, town: TownId, ware: WareId) -> i32 {
        match self.board.today.weekdays.get(town.index()).and_then(|t| t.get(ware.index())) {
            Some(day) => *day as i32,
            None => self.draw_market_day(town, ware),
        }
    }
    fn draw_market_day(&self, town: TownId, ware: WareId) -> i32 {
        // Rooms in the villages are let on another day than those in the town. Whoever has no roof bids for either, and on one day he would
        // take both, since nobody hears before the evening what he has got.
        if let facts::Ware::Room(facts::RoomKind::Lane) = self.facts.wares[ware] {
            let streets = self.draw_market_day(town, self.facts.ware(facts::Ware::Room(facts::RoomKind::Home)));
            return (streets + 1 + self.chance.who(self.board.towns[town].key).who(self.facts.ware_key(ware)).why("market day").below(6) as i32) % 7;
        }
        // And shops with the lanes. No merchant wants a room in a village and no family one behind a shop window, so neither is in the other's way, and all that is to let in
        // a town is gone through twice a week and not three times.
        if let facts::Ware::Room(facts::RoomKind::Shop) = self.facts.wares[ware] { return self.draw_market_day(town, self.facts.ware(facts::Ware::Room(facts::RoomKind::Lane))); }
        let by_wire = matches!(self.facts.wares[ware], facts::Ware::Good(g)
            if matches!(self.facts.goods[g].travels, facts::Travels::Wire | facts::Travels::Pipe | facts::Travels::Signal));
        // Joined towns are one market for what goes by wire or pipe, and all of them for what is
        // sent out to everybody, so they meet together.
        let there = if by_wire { self.chance } else { self.chance.who(self.board.towns[town].key) };
        there.who(self.facts.ware_key(ware)).why("market day").below(7) as i32
    }
    /// Luck for one actor today.
    pub fn luck(&self, who: Key, why: &str) -> Chance {
        self.chance.who(who).on(self.day).why(why)
    }
    pub fn given(&self, given: &Given) -> f64 {
        self.givens.get(given)
    }
}

/// The [`Look`] of whoever holds all of it in fields of these names. Lent out piece by piece, so that whatever else he holds can be changed
/// while it is out.
#[macro_export]
macro_rules! look {
    ($w:ident) => {
        $crate::Look {
            day: $w.day,
            facts: &*$w.facts,
            givens: &$w.givens,
            board: &$w.board,
            books: &$w.books,
            land: &$w.land,
            ways: &$w.ways,
            chance: base::Chance::new($w.seed),
        }
    };
}

/// A look without the board, for the time when the board is being written ([`Board::taken_apart`]).
#[derive(Clone, Copy)]
pub struct Night<'a> {
    pub day: Day,
    pub facts: &'a Catalogue,
    pub givens: &'a Givens,
    pub books: &'a Books,
    pub land: &'a Land,
    pub ways: &'a Ways,
    pub chance: Chance,
}

/// What a part wants done today. Everything carries who asks and a tag of the asker's
/// own, so that they can find the answer in [`Done`].
#[derive(Default)]
pub struct Tray {
    pub book: Vec<(Party, u32, BookAct)>,
    pub ground: Vec<(Party, u32, GroundAct)>,
    pub ways: Vec<(Party, u32, WayAct)>,
    pub asks: Vec<(TownId, WareId, Ask)>,
    pub bids: Vec<(TownId, WareId, Bid)>,
    pub orders: Vec<Order>,
    pub calls: Vec<Call>,
    pub tells: Vec<Happening>,
}

/// What somebody sends for to another town because his own has none and he stands still for want of it: a letter goes there, and a carrier brings the thing home. It
/// is bought on the first market there after both could have been on the road, from what is left then, at what is asked then, or not at all; the carriers are paid for the way.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Order {
    pub who: Party,
    pub purse: PurseId,
    pub store: StoreId,
    pub home: TownId,
    pub from: TownId,
    pub good: GoodId,
    /// The most that he gives for a measure, with the way; how many he would have, and the coin that he lays out for them.
    pub most: Price,
    pub much: Amount,
    pub spend: Coin,
    /// When it was written, and from when on it can be served. The world enters both.
    pub written: Day,
    pub due: Day,
}

/// A load that was fetched so, for the carriers who had it on their carts and for whoever paid them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Errand {
    pub who: Party,
    pub from: TownId,
    pub to: TownId,
    pub good: GoodId,
    pub much: Amount,
    /// What the seller had for it, and what the way cost.
    pub coin: Coin,
    pub freight: Coin,
    /// Of which of the two towns the carriers are, which place on the cart it had, and whether it was one that went home anyhow.
    pub by: TownId,
    pub place: u8,
    pub home: bool,
    /// It went round by the roads, for want of a train or a boat.
    pub round: bool,
}

impl Tray {
    pub fn new() -> Self { Self::default() }
    pub fn book(&mut self, who: Party, tag: u32, act: BookAct) { self.book.push((who, tag, act)); }
    pub fn ground(&mut self, who: Party, tag: u32, act: GroundAct) { self.ground.push((who, tag, act)); }
    pub fn way(&mut self, who: Party, tag: u32, act: WayAct) { self.ways.push((who, tag, act)); }
    /// Only on a day when the ware meets there; otherwise it is dropped.
    pub fn ask(&mut self, town: TownId, ware: WareId, ask: Ask) { self.asks.push((town, ware, ask)); }
    pub fn bid(&mut self, town: TownId, ware: WareId, bid: Bid) { self.bids.push((town, ware, bid)); }
    /// Sends for something to another town.
    pub fn order(&mut self, order: Order) { self.orders.push(order); }
    /// Asks something of another part. It is heard tomorrow morning.
    pub fn call(&mut self, call: Call) { self.calls.push(call); }
    pub fn tell(&mut self, what: Happening) { self.tells.push(what); }
    /// Adds another tray behind this one, for parts that decide in several threads. Join
    /// them in a fixed order.
    pub fn join(&mut self, mut other: Tray) {
        self.book.append(&mut other.book);
        self.ground.append(&mut other.ground);
        self.ways.append(&mut other.ways);
        self.asks.append(&mut other.asks);
        self.bids.append(&mut other.bids);
        self.orders.append(&mut other.orders);
        self.calls.append(&mut other.calls);
        self.tells.append(&mut other.tells);
    }
}

/// What came of today, for everybody to pick their own from.
#[derive(Default)]
pub struct Done {
    pub book: Vec<(Party, u32, BookDone)>,
    pub ground: Vec<(Party, u32, Result<GroundDone, Refused>)>,
    pub ways: Vec<(Party, u32, Result<WayDone, WayRefused>)>,
    /// Every trade of today, sorted by buyer.
    pub trades: Vec<TradeDone>,
    /// What was fetched from other towns for those who had sent for it. The goods themselves are among the trades, in the town where they were bought.
    pub errands: Vec<Errand>,
    /// Promises that fell due this morning.
    pub kept: Vec<Kept>,
    /// And those that somebody has ended today, with what was paid for the days since they last fell due: the last wages of whoever was sent home or has left.
    pub ended: Vec<Kept>,
    /// Coin that came into a purse today by whatever way, sorted by who was paid.
    pub received: Vec<Received>,
    /// What other parts called yesterday, and the world's own calls.
    pub calls: Vec<Call>,
}

impl Done {
    pub fn bought(&self, who: Party) -> &[TradeDone] {
        let from = self.trades.partition_point(|t| t.buyer < who);
        let to = self.trades.partition_point(|t| t.buyer <= who);
        &self.trades[from..to]
    }
    /// The answers to one asker, in the order asked.
    pub fn answers(&self, who: Party) -> impl Iterator<Item = (u32, &BookDone)> + '_ {
        self.book.iter().filter(move |b| b.0 == who).map(|b| (b.1, &b.2))
    }
}

impl Done {
    /// Everything somebody was paid today, and why.
    pub fn came_to(&self, who: Party) -> &[Received] {
        let from = self.received.partition_point(|r| r.to < who);
        let to = self.received.partition_point(|r| r.to <= who);
        &self.received[from..to]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Received { pub to: Party, pub purse: PurseId, pub from: Party, pub why: books::Why, pub coin: Coin }

/// One sale, after coin and goods have changed hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeDone {
    pub town: TownId,
    pub ware: WareId,
    pub buyer: Party,
    pub seller: Party,
    pub amount: Amount,
    /// All that was agreed for it.
    pub coin: Coin,
    /// So much of that will be paid in some months, by the promise in `deal`: goods had on trust.
    pub later: Coin,
    /// For hours, rooms, ground and loans, and for goods had on trust: the promise that came of it.
    pub deal: Option<DealId>,
    /// Of goods: whoever bought them keeps house as well, and bought these for the work that he does at home (`market::TO_WORK_UP`).
    pub to_work_up: bool,
}

/// One part of the economy. `world` holds one of each and knows nothing else of them.
///
/// A part keeps its own memory in its own struct and derives `Serialize` and
/// `Deserialize` on it; that is all it has to say about being saved.
pub trait Part: Send + Sync {
    /// "people", "works". Stands before the names of its givens.
    fn name(&self) -> &'static str;
    fn givens(&self) -> &'static [&'static Given];

    /// Decide. Work over actors with rayon if there are many, one tray for each batch,
    /// and join the trays in the order of the batches.
    fn act(&mut self, look: &Look, tray: &mut Tray);
    /// Learn what came of it, and what others called. What it wants done about that goes
    /// on the tray it is given and is carried out tomorrow.
    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray);
    // And every part has a `post(&self, night, mine, ..)`, which puts its own pages in order for tomorrow. It stands in none of the lines here, because each is
    // lent pages of its own ([`Apart`]) and, beside them, those of others that it reads while they are written.

    /// On the evening on which an old country is laid out, when everybody's purse is open. A country
    /// that has stood for centuries is a going concern, and its people were taken on long ago: whoever
    /// keeps hands puts a bid on the tray for the hours that the plan of the first day gives him, with
    /// the usual length of such a bargain, and whoever goes out to work an ask for the hours that he
    /// has for hire. What else lies on the tray is carried
    /// out on the same evening. The price is the one that the bid names, the
    /// bargains are of all ages, and everybody hears of them as of any other day's
    /// (`TREATIES.md`, 115).
    fn engage(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) { let _ = (look, opening, tray); }
    /// When it is known who works for whom, on the same evening: landlords name their rooms, those nearest to the market place
    /// first, and everybody bids for those that he has lived in for years.
    fn house(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) { let _ = (look, opening, tray); }

    /// A change by the player. True if it was this part's to make.
    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool { let _ = (look, edit, tray); false }
    /// All there is to say about one of its things, for the panel. Only what the board
    /// does not already say.
    fn card(&self, look: &Look, thing: Thing) -> Option<Card> { let _ = (look, thing); None }
    /// What one of its own has in mind and nobody else can see, figure by figure with its name:
    /// for whoever follows somebody through their days (`iso-run follow`) and never for the
    /// screen.
    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> { let _ = (look, who); Vec::new() }
    /// What does not add up in its own memory. Asked at the end of every month.
    fn check(&self, look: &Look) -> Vec<String> { let _ = look; Vec::new() }

    /// Everybody and every place whose name stands in its memory: with the list, and with the very row for whoever asks for it.
    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name));
    /// Those of its lists that may name somebody who is no more, each with the reason: a field, and with it all that is in it. In all others whoever has gone is put right or struck out.
    fn remembers(&self) -> &'static [(&'static str, &'static str)] { &[] }

    /// Who goes on for one of its own who is no more, by its own memory: for a part that has to know it on the very morning, before the board does. None: it asks the
    /// board like everybody else. On the evening both have to say the same.
    fn goes_by(&self, name: Name) -> Option<Option<Name>> { let _ = name; None }

    fn keep(&self) -> Vec<u8>;
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), base::keep::Unreadable>;
}
