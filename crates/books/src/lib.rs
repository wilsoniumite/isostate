//! Every coin, every load and every promise (design page 2, "Nothing comes from
//! nothing"; page 11).
//!
//! Knows: who has how much coin, what lies in which store, who owes what to whom.
//! Does not know: whether a payment is wise, or what anything is for.
//! Promises: coin only moves. No purse and no store goes below nothing. A loaf that is
//! eaten was baked. When a purse cannot pay everybody, the order is known: wages, rent
//! and taxes, lenders, owners. The books can be checked at the end of any day, purse
//! by purse and good by good.
//!
//! Books are parted by town, so that all towns can trade at the same time. What
//! crosses from one town to another is settled at night, in a fixed order.
//!
//! # Whoever uses the books should know
//!
//! * **What a purse can pay** is its coin and the savings it can draw. When a purse is
//!   short, whatever asks it to pay ([`BookAct::Pay`], a promise that falls due, a market
//!   desk) draws on its savings first. Nobody has to fetch them beforehand. Banks are the
//!   exception: they ask for their own coin at other banks by [`BookAct::Settle`].
//! * **A debt is owed by somebody and not by one of his purses.** The purse that a promise names pays first, and what it is
//!   short of comes out of the others of the same owner, whether the promise falls due by itself or is ended or settled. A
//!   merchant's bill is made out in the town where he bought, and his coin lies at home. ([`BookAct::Pay`] and the market
//!   desks take from the one purse that they are told, and a bank's tills each keep what they have.)
//! * **What falls due by itself:** wages, rents, dues, loans, supplies and what savers
//!   asked for in vain. **What does not:** the share of an owner. Only whoever runs a
//!   thing knows how much of its coin is left over, so they pay it out themselves, by
//!   [`BookAct::Settle`] on the deal of each owner ([`Books::owners`]). It then goes by the
//!   name of [`Why::Share`], and whoever is paid can tell it from a gift.
//! * **What a loan owes** always counts everything: interest is added to `owed` on the
//!   day a payment falls due, and a payment takes away from it. A loan without an end
//!   (`until` is None) is still being paid out: its interest is added and nothing has to
//!   be paid yet. That is how a plant is lent to while it rises. `lent` counts the coin
//!   alone: what was paid out and has not come back before its time.
//! * **Whoever is sent home keeps the claim on their wages.** A job that ends while wages
//!   are owed on it stands on without hours until they are paid. Whoever adds up hours finds
//!   nought there, and it cannot be taken up again.
//! * **An id that leads nowhere** stops nobody: an act on it is [`BookDone::Refused`], and
//!   [`Books::get_deal`] and its like answer None.
//! * **What lies in a purse may be paper.** A bank can pay with notes of its own, and they go on from
//!   hand to hand ([`Paper`]). Whoever asks what somebody has ([`Books::coin`]) hears of both together, and that is
//!   right for all but banks and mints. A bank's own till can pay more than lies in it, by
//!   the notes it may still write ([`Books::can_pay`]).
//! * **Goods had on trust** ([`Terms::Trust`]) are paid for in one sum on the last day, and tried again every month
//!   after it. How somebody has kept such promises is written down here ([`Books::name`], [`Books::known`]), and a
//!   promise can be passed on ([`BookAct::HandOn`]). See [`trust`].
//! * **A promise that has ended keeps its place for [`RESTS`] days** and then gives it to
//!   a new one. A region makes some hundred thousand promises a year, and nobody asks in
//!   1950 about a job of 1812. Its `key` tells it from the one that comes after.
//! * **So does a purse or a store that is closed**, after two years ([`RESTS_LONG`]). Whoever has a purse written down and means somebody
//!   looks whether it is still his, and whoever remembers him for longer writes down his name and asks for his purse on the day.
//!   One away from home that has been empty for a year is closed by itself, and whoever comes there again opens a new one.

mod acres;
mod act;
mod check;
mod deal;
mod desk;
mod due;
mod index;
mod notes;
mod over;
mod places;
mod still;
mod stock;
mod together;
pub mod trust;

pub use together::Batch;

pub use notes::Paper;
pub use over::{A_YEAR_AND_A_DAY, After};
pub use places::RESTS_LONG;
pub use still::A_YEAR;
pub use trust::{Known, Name};

use base::*;
use facts::Catalogue;
use index::Index;
use serde::{Deserialize, Serialize};

/// Working days in a week of seven. A price for hours is for one hour on each working
/// day, so a week's wage is six of them. Custom and law change how long a day is, not how
/// many there are.
pub const WORKING_DAYS: i64 = 6;
/// What loses more than this in a day does not keep from one market to the next, and what loses more than the
/// second is gone by the evening: a service.
pub const FRESH: [f64; 2] = [0.09, 0.5];
/// Does something of which so much is lost in a day go bad within days ([`Books::sour`])?
pub fn sours(a_day: f64) -> bool { a_day > FRESH[0] && a_day <= FRESH[1] }
/// How much of a good went bad in a store since yesterday, for each measure that lies there this morning. What goes bad within days does so on the evening of its market.
pub fn gone_bad(a_day: f64, met_yesterday: bool) -> f64 {
    let part = if !sours(a_day) { a_day } else if met_yesterday { 1.0 - maths::pow(1.0 - a_day, 7.0) } else { 0.0 };
    if part < 1.0 { part / (1.0 - part) } else { 0.0 }
}

/// Days for which a promise that has ended can still be looked up. Longer than the longest
/// time between two payments, a quarter, so whoever waits for one has noticed by then.
pub const RESTS: i32 = 100;

/// Months of rent that a tenant can be behind with. With half a year's rent owing a landlord in England could go to court for
/// his ground at once, without having asked for the rent in due form (Landlord and Tenant Act 1730, 4 Geo. 2 c. 28), and in bad
/// years many struck out old rents and kept the tenant (from memory). Without an end to it unpaid rents came to 58 million pounds
/// in a hundred years, in a country with 41 million of coin.
pub const RENT_STANDS: i64 = 6;

/// Before anything: no day of a game is earlier.
const BEFORE: Day = Day(i32::MIN / 4);

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "Written")]
pub struct Books {
    pub(crate) purses: Table<PurseId, Purse>,
    pub(crate) stores: Table<StoreId, Store>,
    pub(crate) deals: Table<DealId, Deal>,
    /// The notes of each bank.
    pub(crate) paper: Table<BankId, Paper>,
    /// How people have paid for what they had on trust.
    pub(crate) trust: trust::Names,
    pub(crate) tally: Tally,
    /// How much of what lies in each purse has lain there for how long.
    pub(crate) still: still::Still,
    /// Purses and stores that nobody uses, and places that can be had again.
    pub(crate) places: (places::Places<PurseId>, places::Places<StoreId>),
    /// The last day on which anything was entered.
    pub(crate) morning: Day,
    /// For finding things. Follows from the rest, so it is not kept but made again.
    #[serde(skip_serializing)]
    pub(crate) index: Index,
}

/// The books as they are kept.
#[derive(Deserialize)]
struct Written {
    purses: Table<PurseId, Purse>,
    stores: Table<StoreId, Store>,
    deals: Table<DealId, Deal>,
    paper: Table<BankId, Paper>,
    trust: trust::Names,
    tally: Tally,
    still: still::Still,
    places: (places::Places<PurseId>, places::Places<StoreId>),
    morning: Day,
}

impl From<Written> for Books {
    fn from(w: Written) -> Books {
        let index = Index::build(&w.purses, &w.stores, &w.deals, w.morning);
        let mut trust = w.trust;
        trust.find_sellers();
        Books { purses: w.purses, stores: w.stores, deals: w.deals, paper: w.paper, trust, tally: w.tally, still: w.still, places: w.places, morning: w.morning, index }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purse {
    pub owner: Party,
    pub home: TownId,
    /// All that lies in it and can be paid with: coin, and the notes of banks.
    pub coin: Coin,
    /// The part of it that is notes: whose, and how many pounds of each. In the order of the
    /// banks, and never nought (`notes`).
    pub paper: Vec<(BankId, Coin)>,
    pub closed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Store {
    pub owner: Party,
    pub town: TownId,
    /// Only goods that are there, in the order of their ids.
    pub goods: Vec<(GoodId, Amount)>,
    pub closed: bool,
}

/// Where goods came from and went, and coin that a player or a mine added, for the
/// check. One row a town, one column a good.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub since: Day,
    pub coin_at_start: Coin,
    pub coin_added: Coin,
    /// All since the first day, over the whole region.
    pub goods: Table<GoodId, Through>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Through { pub at_start: Amount, pub came: Amount, pub went: Amount }

/// Why coin or goods moved. The record sums by it, and every card that says "what it
/// spent" reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Why {
    // Coin
    Bought(WareId), Wages, Rent, Interest, Repaid, Lent, Saved, Drawn, Share, Tax, Relief, Pension, PublicPay,
    Toll, Freight, Compensation, Inherited, Moved, Founded, WoundUp, ByHand,
    /// Whoever owned a thing that failed is called on for what it could not pay.
    Called,
    /// What was had on trust some months ago is paid for.
    OnTrust,
    /// What a master takes home out of the shop in which he works himself: his living, and no share of what others earn there.
    OwnShop,
    // Goods. `Built` is also said of coin that was spent on building and mending, where
    // somebody adds up what they spent.
    Grown, Dug, Made, UsedUp, Eaten, Burnt, Built, Spoiled, Lost, Shipped, Sold, Scrapped,
    /// Coin again, to each head alike, rich and poor: everybody's part of the rent of the ground, where a law shares that out, and what a government or a town has
    /// beyond all that it needs.
    Dividend,
}

// ---------------------------------------------------------------- promises

/// Something owed from one to another over time. A job, a lease, a loan, savings at a
/// bank, a standing order, a pension: one more kind is one more [`Terms`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Deal {
    pub key: Key,
    /// Who pays, and from which purse.
    pub from: Party,
    pub from_purse: PurseId,
    /// Who is paid, and into which purse.
    pub to: Party,
    pub to_purse: PurseId,
    pub terms: Terms,
    pub since: Day,
    /// When it lapses or has to be agreed anew.
    pub until: Option<Day>,
    /// Paid every so many days, counted from `since`.
    pub every: i32,
    /// Due and not paid.
    pub behind: Coin,
    pub missed: u16,
    pub ended: Option<Day>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Terms {
    /// So many hours a day of a trade, at a wage.
    ///
    /// With no hours it is over, and only wages that were not paid are still to come.
    Job { trade: TradeId, hours_a_day: Amount, wage: Price },
    /// Rooms, or ground under a works or a farm.
    Lease { what: Leased, a_month: ByMonth<Coin> },
    /// `lent` is coin that was paid out and has not come back early; `owed` is all of it, with
    /// the interest.
    Loan { kind: facts::LoanKind, lent: Coin, owed: Coin, rate: Price, days: i32, against: Pledge },
    /// What a bank owes a saver. Can be asked for on any day. What was asked for and not
    /// there stands in `behind`, and is tried again every morning.
    Savings { owed: Coin },
    /// Goods brought at an agreed price, out of the store of whoever is paid into the
    /// store of whoever pays, both in the payer's town. Only what is brought is paid.
    Supply { good: GoodId, a_week: Amount, price: Price },
    /// Goods that somebody has had and not paid for yet, all he fetched there in one month together: `good` is the
    /// first of them. All of it is due on the last day, without interest. `backs` has
    /// passed the promise on, the last of them last, and is good for it if it is not paid.
    Trust { owed: Coin, good: GoodId, backs: Vec<Party> },
    /// So many parts in a thousand of what is left over. Never falls due by itself: whoever
    /// runs the thing works out what is left and pays each owner by [`BookAct::Settle`].
    Owned { of: Party, parts: u32 },
    /// Owed by law: a pension, relief, a rate on ground.
    Dues { a_month: ByMonth<Coin>, why: Why },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leased { Rooms { street: StreetId, rooms: u32 }, Site(SiteId), Farm { tract: TractId, m2: i64 } }

/// What a lender can take if a loan is not paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pledge {
    Goods(StoreId), Works(WorksId), Ground(TractId), Link(LinkId), Houses(StreetId), Taxes, Project(ProjectId),
    /// What others owe him for goods. No loan comes of it: whoever lends on it has that promise from then on, and gives less for
    /// it than will be paid on its day.
    Promise(DealId),
}

/// Who comes first when a purse cannot pay all it owes on one day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rank { Wages, RentAndTax, Lenders, Savers, Owners }

impl Terms {
    /// A supplier who has not been paid yet is a lender like others.
    pub fn rank(&self) -> Rank { deal::rank(self) }
    /// What a payment on it is called. A payment on a loan is part interest, part paying
    /// back; it goes by the second name.
    pub fn why(&self) -> Why { deal::why(self) }
}

impl Deal {
    /// Pounds a payer has to find for it, as the terms stand. Nought
    /// for savings and shares, which nobody can foresee.
    pub fn a_year(&self) -> ByYear<f64> { ByYear::of(deal::a_year(self)) }
}

/// What came of a promise on the day it fell due. For a job without hours: wages of days long
/// worked. For savings: coin that a saver had
/// asked for before, or that was drawn this morning because their purse was short. `into` is the purse that was paid: when everybody hears of it
/// the promise may have gone back to the one before, because not all was paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept { pub deal: DealId, pub into: PurseId, pub due: Coin, pub paid: Coin }

// ---------------------------------------------------------------- acting

/// Where that part of a run goes that does not come out of it. Matter stays: the books only count goods, and the world
/// weighs what is left over and puts it where this says.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Rest {
    /// Where its reason says. What was eaten goes to the fields and out with the breath, what was burnt up the
    /// chimney and onto the ash heap, what was worn out onto the rubbish, and what was left over in making
    /// something lies beside the bench.
    #[default]
    Usual,
    /// Nowhere yet: it was put into something that takes weeks, and lies in the works until that is ready.
    InHand,
    /// What comes out now was put in hand before, and of this.
    OutOf(Vec<(GoodId, Amount)>),
    /// Into something that stands: walls, rails, a machine that is fitted.
    Stands,
    /// Into the place of something that was worn. As much of the same comes down, and lies there.
    Replaces,
    /// What comes out had stood somewhere and still runs: a loom out of a mill that is cleared.
    TakenOut,
    /// Struck into coin.
    Coined,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum BookAct {
    /// A purse and a store for somebody new. They can be used from the next day.
    Open { owner: Party, town: TownId },
    /// Closes them, once what was in them has been passed on. Refused while coin or goods
    /// are left, or while somebody still owes them. What they owe ends with them: a claim
    /// on an empty purse is worth nothing.
    Close { owner: Party },
    /// People and works move, or a district comes under another town. The purse and store
    /// they have had longest go along with everything else they keep in that same town; a
    /// merchant's shelves elsewhere stay.
    Rehome { owner: Party, home: TownId },
    /// Pays as much of `most` as the purse can, savings and all.
    Pay { from: PurseId, to: PurseId, most: Coin, why: Why },
    /// Moves as much of `most` as is there.
    Move { from: StoreId, to: StoreId, good: GoodId, most: Amount, why: Why },
    /// Carries out a run of a recipe, a harvest or a meal: takes everything in `takes`
    /// or, if some is missing, the same smaller share of all; then adds that share of
    /// `gives`. What goes in and does not come out is somewhere all the same, and `rest` says where.
    Run { store: StoreId, takes: Vec<(GoodId, Amount)>, gives: Vec<(GoodId, Amount)>, why: Why, rest: Rest },
    /// Writes a promise down. No coin moves, with one exception: savings agreed with
    /// something `owed` are opened by paying that in, as far as the saver has it. Whoever
    /// already has a savings book at that bank, or shares in that firm, gets them added to
    /// it and hears its number.
    Agree(Deal),
    /// Changes the terms of a deal that stands, by consent. What is owed on a loan or
    /// savings stays what it is, whatever the new terms say: that changes only by coin
    /// ([`BookAct::Settle`]) or by a loss ([`BookAct::WriteOff`]). A loan agreed anew has
    /// nothing behind: what was missed is part of what is owed, and with a last day it is all
    /// paid back in even payments from now on. For goods had on trust it gives time: only the day is another. Refused for a job that is over.
    Alter { deal: DealId, terms: Terms, until: Option<Day> },
    /// So many square metres more on a lease of fields, and so much more rent a month for it; less of both below nought.
    /// As amounts to add, and not as new terms, so that what somebody else wrote on the same day is not undone. And another
    /// last day, where one is said.
    Fields { deal: DealId, m2: i64, a_month: ByMonth<Coin>, until: Option<Day> },
    /// Fields of a landlord are let afresh to the farms that have them already: so much of what he has let, at a new rent
    /// and for new years. The lease that runs out first is less by as much in the same stroke, so no field is ever let
    /// twice, and what is let anew is put to what else he has let there. Refused where he has nothing let to them.
    LetAnew(Deal),
    /// Ends it. Wages, rents and dues are paid up to today first, as far as the purse
    /// goes. Wages that are still behind then stay owed, and fall due every week until they
    /// are paid; rents and dues that are behind are lost to whoever was owed. A loan is paid
    /// off and savings are paid out; if the purse cannot do it all, the rest stands.
    End { deal: DealId },
    /// Pays off so much of a loan, or puts into or takes out of savings.
    ///
    /// More than nought pays off a loan, or puts coin into savings. Whoever brings all that
    /// is owed on a loan pays the interest up to today with it, and is rid of it. Less than
    /// nought is the other way: the lender pays out so much more, or the saver takes so much
    /// out. On anything else it pays what is behind; on shares it pays the owner so much.
    Settle { deal: DealId, coin: Coin },
    /// Everything somebody owned or owed passes to somebody else. Coin and debts go to the
    /// new owner's purse at `home`, or to the one they have had longest if they have none
    /// there. Goods stay in the town where they lie, in a store of the new owner. What the
    /// two owed each other is settled by it, and shares in somebody who has passed on
    /// everything are worth nothing and end.
    PassOn { from: Party, to: Party, home: TownId },
    /// Somebody takes over a promise from whoever gave it, and keeps it as it stands: a family
    /// that comes under another town goes on living in its rooms, at the same rent and for as
    /// long. Paid from `purse`, which has to be theirs. Not for what somebody was lent, or has
    /// saved or put in: that was given to them and to nobody else.
    TakeOver { deal: DealId, by: Party, purse: PurseId },
    /// What somebody was lent is owed to somebody else from now on, on the same terms: a deed that an heir
    /// finds in the drawer. Paid into `purse`, which has to be the heir's. Whoever owes it is not asked.
    Bequeath { deal: DealId, to: Party, purse: PurseId },
    /// Whoever has a promise for goods had on trust passes it on, or so much of it, to the owner of `purse`, and
    /// is good for it from then on. What he gets for it is an act of its own. If it is the word of that same
    /// owner, it is kept with that. Tells which promise the other has now. Refused for one that is behind.
    HandOn { deal: DealId, purse: PurseId, much: Coin },
    /// Pays what was had on trust with a promise of others, or as much of it as is needed: each pound of that is taken for `worth`, since
    /// it is paid later. Tells how much of the debt is gone. Refused if whoever is to take it is not the one who is owed.
    PayWith { debt: DealId, with: DealId, worth: Price },
    /// Whoever has such a promise goes back with it to the last who passed it on, and has his word for it from
    /// now on; that one has the claim on the debtor again. Happens by itself a month after a day on which nobody paid.
    GoesBack { deal: DealId },
    /// Somebody else keeps this shop now. What was said of how the last one paid is forgotten.
    Anew { who: Party },
    /// By the player, or silver from a mine to the mint. Counted apart.
    Coin { purse: PurseId, coin: Coin },
    /// A bank says from which purse its notes are paid, how much it means to have out of them, and in
    /// which towns people take them. Refused for a purse that is not its own, and while its doors are shut.
    Paper { bank: BankId, till: PurseId, most: Coin, passes: Vec<TownId> },
    /// Takes the notes in a purse to the banks that wrote them, and brings home coin for them, up to so
    /// much and as far as those banks have any. Or only those of one bank: whoever has heard bad things of
    /// one house does not empty the till of another.
    Cash { purse: PurseId, of: Option<BankId>, most: Coin },
    /// A bank shuts its doors. Its notes pass nowhere any more: each becomes a claim of whoever has it,
    /// beside those of the savers. Nobody can draw or put in. Tells how much of its paper was out.
    Shut { bank: BankId },
    /// It opens them again. Those with claims have savings there as before.
    Unshut { bank: BankId },
    /// A house whose doors are shut pays out so much on one of the claims on it.
    PayOut { deal: DealId, coin: Coin },
    /// It is wound up. What is still owed to whoever had a claim is lost, and the claims end.
    WoundUp { bank: BankId },
    /// Somebody who is no more pays what he owes with what others owe him: so much of `with`, pound for pound, be it late or not. Whoever takes
    /// it has the claim from now on, and nobody is good for it but the debtor; if he is the debtor himself, the two are set off. Tells how much of the debt
    /// is gone. See [`Books::winds_up`].
    Cede { debt: DealId, with: DealId, much: Coin },
    /// Lets go of so much that is owed on a loan or on savings. No coin moves: it is a
    /// loss, and it lands on whoever was owed. As an amount to take off, and not as a new
    /// sum, so that a payment on the same day is not undone.
    WriteOff { deal: DealId, coin: Coin },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BookDone {
    Opened(PurseId, StoreId),
    Paid(Coin),
    Moved(Amount),
    /// Which share of the run could be carried out.
    Ran(f64),
    Agreed(DealId),
    Done,
    Refused,
}

impl Books {
    pub fn new(all: &Catalogue) -> Books {
        Books {
            tally: Tally { since: BEFORE, goods: Table::filled(all.goods.len(), Through::default()), ..Tally::default() },
            morning: BEFORE,
            ..Books::default()
        }
    }

    /// The purse somebody has in a town. A new one if they have none there.
    pub fn open_purse(&mut self, owner: Party, home: TownId) -> PurseId { act::open_purse(self, owner, home) }
    /// The store somebody has in a town. A new one if they have none there.
    pub fn open_store(&mut self, owner: Party, town: TownId) -> StoreId { act::open_store(self, owner, town) }
    /// Closes them, once what was in them has been passed on.
    pub fn close(&mut self, owner: Party) {
        let today = self.morning;
        act::close(self, owner, today);
    }
    /// People and works move, or a district comes under another town.
    pub fn rehome(&mut self, owner: Party, home: TownId) { act::rehome(self, owner, home) }

    /// For an id out of the books themselves. One that came from somewhere else is asked for
    /// with [`Books::get_purse`].
    pub fn purse(&self, id: PurseId) -> &Purse { &self.purses[id] }
    pub fn get_purse(&self, id: PurseId) -> Option<&Purse> { self.purses.get(id) }
    /// Nothing where there is no such purse.
    pub fn coin(&self, id: PurseId) -> Coin { self.purses.get(id).map_or(Coin::NONE, |p| p.coin) }
    /// Everybody's open purses, in the order of their ids.
    pub fn purses(&self) -> impl Iterator<Item = (PurseId, &Purse)> + '_ { self.purses.iter().filter(|(_, p)| !p.closed) }
    /// Open ones, the oldest first.
    pub fn purses_of(&self, owner: Party) -> Vec<PurseId> { self.index.of(owner).map(|o| o.purses.clone()).unwrap_or_default() }
    pub fn purse_at(&self, owner: Party, town: TownId) -> Option<PurseId> {
        self.index.of(owner)?.purses.iter().copied().find(|p| self.purses[*p].home == town)
    }
    /// For an id out of the books themselves, as with [`Books::purse`].
    pub fn store(&self, id: StoreId) -> &Store { &self.stores[id] }
    pub fn get_store(&self, id: StoreId) -> Option<&Store> { self.stores.get(id) }
    /// Everybody's open stores, in the order of their ids.
    pub fn stores(&self) -> impl Iterator<Item = (StoreId, &Store)> + '_ { self.stores.iter().filter(|(_, s)| !s.closed) }
    /// Open ones, the oldest first.
    pub fn stores_of(&self, owner: Party) -> Vec<StoreId> { self.index.of(owner).map(|o| o.stores.clone()).unwrap_or_default() }
    pub fn store_at(&self, owner: Party, town: TownId) -> Option<StoreId> {
        self.index.of(owner)?.stores.iter().copied().find(|s| self.stores[*s].town == town)
    }
    pub fn has(&self, id: StoreId, good: GoodId) -> Amount { self.stores.get(id).map_or(Amount::NONE, |s| stock::has(&s.goods, good)) }
    /// What people say of how somebody pays for what he has on trust. None of whoever never had anything so.
    pub fn name(&self, who: Party) -> Option<&Name> { self.trust.name(who) }
    /// What a seller let buyers of the same kind as this one have in the last years, and what of that he never saw again.
    pub fn with_such(&self, seller: Party, buyer: Party) -> [Coin; 2] { self.trust.with_such(seller, buyer) }
    /// The same for all his buyers together.
    pub fn let_have(&self, seller: Party) -> [Coin; 2] { self.trust.let_have(seller) }
    /// On the first day of an old country: these two have done business for years. So many promises were kept, each as large as this one,
    /// that was given on that day.
    pub fn old_custom(&mut self, seller: Party, buyer: Party, kept: u16, much: Coin, since: Day) { self.trust.old_custom(seller, buyer, kept, much, since); }
    /// Everybody of whom anything is said, in the order of their names.
    pub fn names(&self) -> impl Iterator<Item = (Party, &Name)> + '_ { self.trust.all() }
    /// What a seller has seen of a buyer himself.
    pub fn known(&self, seller: Party, buyer: Party) -> Option<&Known> { self.trust.known(seller, buyer) }
    /// The same of every buyer whom he has ever let have anything, in the order of their names: for whoever asks it of a whole market.
    pub fn knows(&self, seller: Party) -> &[(Party, Known)] { self.trust.knows(seller) }
    /// For an id out of the books themselves, as with [`Books::purse`].
    pub fn deal(&self, id: DealId) -> &Deal { &self.deals[id] }
    pub fn get_deal(&self, id: DealId) -> Option<&Deal> { self.deals.get(id) }
    pub fn deals(&self) -> impl Iterator<Item = (DealId, &Deal)> + '_ { self.deals.iter().filter(|(_, d)| d.ended.is_none()) }
    /// Deals still standing in which somebody pays, and those in which they are paid.
    pub fn owes(&self, who: Party) -> Vec<DealId> { self.index.of(who).map(|o| o.owes.clone()).unwrap_or_default() }
    pub fn is_owed(&self, who: Party) -> Vec<DealId> { self.index.of(who).map(|o| o.owed.clone()).unwrap_or_default() }
    /// Leases of rooms in a street, whoever has the rent of them. That may be somebody who has no house there any more: when one goes to an heir or is sold, its tenants pay the old owner until
    /// their agreement runs out.
    pub fn let_in(&self, street: StreetId) -> &[DealId] { self.index.rooms.get(&street).map_or(&[], |l| l) }
    /// Of those who owe and are owed, goods had on trust: what somebody owes for such, and what others owe him.
    pub fn on_trust(&self, who: Party) -> [&[DealId]; 2] { self.index.of(who).map_or([&[], &[]], |o| [&o.on_trust[0], &o.on_trust[1]]) }
    /// Hours a day of a trade that somebody has hired. Makes no list, so it can be asked often.
    pub fn hired(&self, who: Party, trade: TradeId) -> Amount {
        let Some(list) = self.index.of(who) else { return Amount::NONE };
        list.owes.iter().map(|id| match self.deals[*id].terms {
            Terms::Job { trade: t, hours_a_day, .. } if t == trade => hours_a_day,
            _ => Amount::NONE,
        }).sum()
    }
    /// Who owns somebody, into which purse they are paid, and how many parts each has. The
    /// parts of all of them together are the whole, whatever they add up to.
    pub fn owners(&self, of: Party) -> Vec<(DealId, Party, PurseId, u32)> {
        let Some(list) = self.index.of(of) else { return Vec::new() };
        list.owes.iter().filter_map(|id| {
            let d = &self.deals[*id];
            match d.terms {
                Terms::Owned { of: o, parts } if o == of && parts > 0 => Some((*id, d.to, d.to_purse, parts)),
                _ => None,
            }
        }).collect()
    }
    /// Silver, copper and gold in a purse, without the notes that lie beside it.
    pub fn metal(&self, id: PurseId) -> Coin { self.purses.get(id).map_or(Coin::NONE, Purse::metal) }
    /// What a bank has put its name to. Nothing for one that never wrote a note.
    pub fn paper(&self, bank: BankId) -> Option<&Paper> { self.paper.get(bank) }
    pub fn is_shut(&self, bank: BankId) -> bool { self.paper.get(bank).is_some_and(|p| p.shut) }
    /// All paper that goes from hand to hand.
    pub fn all_paper(&self) -> Coin { self.paper.rows().iter().map(|p| p.out).sum() }
    /// What a purse can pay: its coin, and savings it can draw today.
    pub fn can_pay(&self, purse: PurseId) -> Coin { act::can_pay(self, purse) }

    /// Of the coin in a purse, what has not gone out for so many months of four weeks, beside the one that has begun ([`A_YEAR`] of them are a year).
    pub fn lay_still(&self, purse: PurseId, months: usize) -> Coin { self.still.lay(purse, months).min(self.coin(purse)) }

    /// What is to be done today so that somebody who is no more gets out of the books: one way for a merchant house that gave up, a firm, a works, a family that
    /// moved in with another and a building site. `late`: he has been gone for longer than [`A_YEAR_AND_A_DAY`]. To be asked again until nothing of him is left.
    pub fn winds_up(&self, who: Party, after: After, late: bool, day: Day) -> Vec<BookAct> { over::winds_up(self, who, after, late, day) }

    /// Once a month: closes the purses and stores away from home that nobody has used for a year.
    pub fn tidy(&mut self, day: Day) { places::tidy(self, day) }

    /// The only door. Never fails halfway.
    pub fn act(&mut self, act: BookAct, day: Day) -> BookDone { act::act(self, act, day) }
    /// One desk for each town, to be worked at the same time. A desk refuses purses and
    /// stores of other towns.
    pub fn desks(&mut self, towns: usize) -> Vec<Desk<'_>> { desk::desks(self, towns) }
    /// Pays what falls due today, all purses at once, each in the order of [`Rank`]. Within
    /// one rank everybody gets the same share of what they are owed. Every purse pays from
    /// what it had this morning, so what it is paid today it can spend today and not owe
    /// before. In the order of the purses that pay.
    pub fn fall_due(&mut self, day: Day) -> Vec<Kept> { due::fall_due(self, day) }
    /// A day's spoiling in every store, of all but what goes bad within days ([`FRESH`]).
    pub fn spoil(&mut self, all: &Catalogue) { stock::spoil(self, all) }
    /// What goes bad within days does so on the evening of its market, for the whole week. It is milked, landed and
    /// killed for each morning's stalls, and fetched from there each morning, and the books enter a week of that on one
    /// day. If it soured from day to day, a town could buy the milk of one morning in seven, and a dairymaid who sits
    /// down on Friday would find Monday's milk gone. So what somebody has had for longer than today loses a
    /// week's worth, and what he `bought` today is good until the next market. `met` says what met where today, and
    /// `bought` is in the order of buyers, towns and goods.
    pub fn sour(&mut self, all: &Catalogue, met: &(dyn Fn(TownId, GoodId) -> bool + Sync), bought: &[(Party, TownId, GoodId, Amount)]) { stock::sour(self, all, met, bought) }
    pub fn tally(&self) -> &Tally { &self.tally }
    /// Rows for purses, stores and promises, with those that are closed or have ended: what
    /// whoever goes through all of them goes through.
    pub fn rows(&self) -> [usize; 3] { [self.purses.len(), self.stores.len(), self.deals.len()] }
    /// Purse by purse and good by good. Anything found is a fault in the game, and the
    /// game stops there.
    pub fn check(&self, all: &Catalogue) -> Vec<Fault> { check::check(self, all) }
}

/// A name for good for anybody who acts, for asking their luck.
pub fn key_of_party(who: Party) -> Key {
    let (kind, at) = index::place(who);
    Key((kind as u64) << 40 | at as u64)
}

/// The part of the books that belongs to one town, for one thread of work.
pub struct Desk<'a> {
    pub town: TownId,
    /// In the order of their ids.
    pub(crate) purses: Vec<(PurseId, &'a mut Purse)>,
    pub(crate) stores: Vec<(StoreId, &'a mut Store)>,
    /// Where each purse and each store of the country stands in the list of its town.
    pub(crate) purse_at: std::sync::Arc<Vec<u32>>,
    pub(crate) store_at: std::sync::Arc<Vec<u32>>,
    /// Savings books at the bank of this town, by the purse of the saver.
    pub(crate) savings: Vec<(PurseId, &'a mut Deal)>,
    /// The notes of banks that have their till in this town, and the banks whose notes pass here.
    pub(crate) paper: Vec<(BankId, &'a mut Paper)>,
    pub(crate) passes: Vec<BankId>,
}

impl Desk<'_> {
    /// What a purse can pay here and now: its coin, and what it could draw from the bank
    /// of this town. Nothing for a purse of another town.
    pub fn coin(&self, id: PurseId) -> Coin { desk::coin(self, id) }
    pub fn has(&self, id: StoreId, good: GoodId) -> Amount { desk::has(self, id, good) }
    /// Pays as much of `most` as the purse can, drawing on savings when it runs out, and
    /// says how much that was.
    pub fn pay(&mut self, from: PurseId, to: PurseId, most: Coin) -> Coin { desk::pay(self, from, to, most) }
    pub fn shift(&mut self, from: StoreId, to: StoreId, good: GoodId, most: Amount) -> Amount { desk::shift(self, from, to, good, most) }
}

/// `what` is a key in the words files: "books.fault.below_nought".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fault { pub what: String, pub who: Option<Party>, pub good: Option<GoodId>, pub by: i64 }
