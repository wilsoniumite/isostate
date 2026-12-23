//! How a price comes about (design page 10). One rule for goods, hours of work, rooms,
//! ground and loans.
//!
//! Knows: who came to market today, what each asks and what each would give.
//! Does not know: goods, trades, towns or days. It could be tried with three made-up
//! bakers.
//! Promises: everybody who trades pays one price, the cost of the last source needed.
//! When there is not enough, the price climbs until those who would give least go
//! without, and the meeting says how much was wanted in vain.
//!
//! # Why it should hold still
//!
//! Three things keep a market from lurching, and none of them is a cap.
//!
//! * **Few come at once.** A ware meets once a week in each town, on a day of its own,
//!   and a buyer comes only in some weeks. Nobody's plan is everybody's plan.
//! * **Sellers pace themselves.** An ask holds what should be sold before the next
//!   delivery, not the whole shelf ([`pace`]).
//! * **Buyers bring a list, not an order.** Each says how much at which price, so when
//!   things have moved since they left home, what they buy moves too.
//!
//! This is the part most likely to be replaced (design page 21). Whatever takes its
//! place keeps [`meet`].
//!
//! # A study of this market
//!
//! Written before it was ever run. What follows is reasoning and not a result.
//!
//! **The rule.** Line the sources up from the cheapest, and let the buyers' lists be added
//! up for every price. Climb from source to source while more is wanted at the ask of a
//! source than all sources up to it have. Two things can end the climb.
//!
//! 1. A source is reached that is not used up. Its ask is the price. There is enough, and
//!    the price is what the last source needed asks: a cost.
//! 2. Everything so far is used up, and at the next source's ask nobody is left to want it.
//!    The price is then the highest at which everything on offer still finds a buyer, and at
//!    most what the next source asks. If three pumps are for sale and ten people want one,
//!    it is what the third of them would give: a scarcity.
//!
//! So one rule says "cost" while there is enough and "scarcity" when there is not, and
//! passes from one to the other without a step in the rule.
//!
//! **Why it should be steady.** While there is spare room at the last source, a little more
//! or less wanted changes the amount and leaves the price alone. When a source runs out,
//! the price moves only as far as the next source or the next buyer's wish. Nothing is
//! asked twice and nothing remembered: a meeting has no way of its own to swing. What it
//! hands on is one price, and those who read it mix it with the mean of three years, the
//! same week last year and their own cost ([`Habit`]), each in proportions of their own.
//! A lurch of one week therefore moves the next week's lists by a part of itself.
//!
//! **Where it can still swing.**
//!
//! * *Cliffs.* If all buyers changed their minds at the same price, a sack more or less
//!   would throw the price across the gap. [`steps`] sets no step at the price somebody
//!   expects, but on both sides of it, and people expect different prices. In a village
//!   with three buyers the cliff is real, and stays.
//! * *From cost to scarcity.* A trade that runs at nine tenths full has a price at cost, and
//!   at eleven tenths one well above. With makers who offer what they have for the week and
//!   buyers who hardly do without, a small shortfall is dear. That is how grain behaves in
//!   a bad year, and it should. For nails it should not, and what keeps it from doing so is
//!   stock: sellers who [`pace`] themselves and move their ask with their shelf
//!   ([`Habit::next_ask`]).
//! * *The long swing.* High price, everybody builds, low price, everybody closes. This lies
//!   outside the market and no rule for prices can take it away. What stands against it is
//!   that few decide on a day, that everybody sees what is already rising, and that founders
//!   reckon with the price after they have opened.
//! * *One coin bid twice.* A purse that bids for bread and for boots on the same day has the
//!   coin once. `spend` holds within a meeting only. Whoever calls [`meet`] lowers it to
//!   what the purse still has before each one.
//!
//! **How it could be gamed.** Asking honestly is the best a small seller can do: they are
//! paid the common price and not their ask, so asking more only risks selling nothing. The
//! same holds for a buyer. It does not hold for a seller who is most of the market. Such a
//! one gains by bringing less, and nothing here stops them; a rival does, or the law. Nor
//! can a crowd be fooled into a price: an ask that sells nothing never becomes the price.
//!
//! **One rule for five wares.** A market needs an amount, a least and a most. That is all it
//! is told.
//!
//! | Ware | The source | Its least | The last buyer |
//! |---|---|---|---|
//! | Goods | a works, a shelf, a kitchen table | cost of a run, or worth if kept | whoever would do without next |
//! | Hours | a household's hours of a day | what they bring at home or on free land | a works whose run just pays |
//! | Rooms | an empty house | its upkeep | a family that would rather share |
//! | Ground | a field at the edge | what it earns under corn | the shop that just pays the rent |
//! | Loans | a bank's coin | what savers ask, risk, clerks | the plan that just pays |
//!
//! What differs lies in the promise that follows. Bread is gone in a week, and its price is
//! made anew by everybody every week. A job, a lease or a loan stands for months or years,
//! so only a few in a hundred come to market at a time. Their price is that of the last few,
//! and the wage a town pays on the whole moves after it slowly. A wage can then fall for
//! newcomers while the old hands keep theirs, which is how wages were always seen to fall.
//!
//! **What to measure first,** before any number in here is changed, over a few histories:
//!
//! 1. In which share of meetings the price was a scarcity, by ware and by decade. If it is
//!    most of them for goods that anybody can make, makers offer too little.
//! 2. The change of a price from week to week, the middle one and the worst in twenty, for
//!    meetings with few and with many buyers. The second should be calmer. If it is not,
//!    people are too much alike.
//! 3. Whether prices of one ware return after two to ten years: the long swing.
//! 4. How often a buyer's `spend` decided, for food above all. That is hunger, and it should
//!    show after bad harvests and in few other years.
//! 5. `short` beside what was sold, for a good whose makers are at full stretch or that nobody
//!    makes yet: how long it takes until somebody builds.

mod habit;
mod meet;

use base::*;
use serde::{Deserialize, Serialize};

base::givens! { pub GIVENS:
    /// What a seller adds to cost when asking, on the middle.
    MARGIN = 0.08, "of cost", Chosen, "a guess at what a shopkeeper adds for the risk of not selling";
    /// How far an ask moves at most in one step, on the middle.
    STEP = 0.05, "of the price", Chosen, "a guess; bakers and grocers change a price by a penny in the shilling or two";
    /// How much weight people give the last price, on the middle. The four weights are
    /// shares of their own sum.
    BY_LAST = 0.4, "weight", Chosen, "a guess: what happened last counts most";
    /// Weight of the mean of three years.
    BY_SLOW = 0.25, "weight", Chosen, "a guess";
    /// Weight of the price in the same week a year ago.
    BY_SEASON = 0.15, "weight", Chosen, "a guess";
    /// Weight of one's own cost.
    BY_COST = 0.2, "weight", Chosen, "a guess: Stella, 19 Dec 2026, 'mix them in different proportions'";
}

/// Somebody who would sell, and for how little.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ask {
    pub who: Party,
    pub purse: PurseId,
    /// Where the goods lie. None for hours, rooms, ground and loans.
    pub store: Option<StoreId>,
    pub amount: Amount,
    pub least: Price,
    /// What is being let, lent or hired out, for those wares.
    pub what: Option<books::Leased>,
}

/// How much somebody would take at each price, from the dearest step down.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bid {
    pub who: Party,
    pub purse: PurseId,
    pub store: Option<StoreId>,
    /// Up to this price, this much more. Unused steps are nought.
    pub steps: [(Price, Amount); 4],
    /// Never more coin than this, whatever the price.
    pub spend: Coin,
    /// For work, rooms, ground and loans: how many days the agreement should last, and
    /// what a loan is for.
    pub days: i32,
    pub pledge: Option<books::Pledge>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    pub ask: usize,
    pub bid: usize,
    pub amount: Amount,
}

/// What came of one market day in one ware.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meeting {
    /// None when nobody sold. Never a number for what cannot be had.
    pub price: Option<Price>,
    pub trades: Vec<Trade>,
    pub sold: Amount,
    /// Wanted at the price or above it, and not to be had.
    pub unmet: Amount,
    /// Offered and not wanted.
    pub left: Amount,
    /// The cheapest source not needed: how far the price is from its next step.
    pub next: Option<Price>,
    /// What those would have given who went without: a tenth of all they wanted was wanted at
    /// this price or more.
    pub turned_away: Option<Price>,
    /// How much another maker could have sold. When everything was sold, that is what more
    /// would have been bought at the ask of the last source, before the price climbed:
    /// `unmet` is small in a shortage, because the climb sends people home. Where nobody sold
    /// anything, it is all that was wanted.
    pub short: Amount,
}

/// Sources from the cheapest up, buyers from the keenest down, until they meet.
///
/// Among equals `luck` decides, afresh each time. The price is the ask of the last
/// source needed; where every source is sold out it is what the last buyer served would
/// give, and at least what the first buyer turned away offered.
///
/// Exactly: the price is the lowest ask of a source that is needed and not used up, or, when
/// all that are needed are used up, the highest price at which everything they have still
/// finds buyers, and no more than the next source asks. Nobody's trades together cost more
/// than their `spend` at that price, with every trade rounded up to a whole coin.
pub fn meet(asks: &[Ask], bids: &[Bid], luck: Chance) -> Meeting { meet::meet(asks, bids, luck) }

/// How much of a shelf to offer on one market day, so that it lasts until more comes.
/// `days_left` until the next delivery or harvest, one market each `every` days.
pub fn pace(shelf: Amount, days_left: f64, every: f64) -> Amount { habit::pace(shelf, days_left, every) }

/// A falling list of four steps from a want: `amount` at `worth`, more when cheaper and
/// less when dearer. `bends` says how much: 1 keeps the spending even.
///
/// Below 1 for what people can hardly do without, above it for what they easily replace. The
/// dearest step may stand far above `worth`; what keeps it honest is the bid's `spend`.
pub fn steps(worth: Price, amount: Amount, bends: f64) -> [(Price, Amount); 4] { habit::steps(worth, amount, bends) }

/// What somebody expects a price to be, mixed from the few things they can see. Each
/// keeps a mixture of its own for life, so they never all move together.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Habit {
    /// Weights: the last price, the slow mean of three years, the same season last
    /// year, one's own cost.
    pub last: f64,
    pub slow: f64,
    pub season: f64,
    pub cost: f64,
    /// What a year's waiting is asked, about 0.10, different for each (Stella, 22 Dec).
    pub patience: f64,
    /// What is added to cost when asking.
    pub margin: f64,
    /// How far an ask moves in one step when the shelf is too full or too empty.
    pub step: f64,
}

/// What can be seen of a ware's price in one place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    pub last: Option<Price>,
    pub slow: Option<Price>,
    pub year_ago: Option<Price>,
}

impl Habit {
    /// Drawn once, when somebody sets up.
    /// `patience` is the middle one, and `spread` says how unlike people are, in all of it.
    ///
    /// The middle of the rest is what [`GIVENS`] says in this game. If a player changes it,
    /// whoever sets up from then on is drawn round the new middle, and the others keep the
    /// habits they have.
    pub fn draw(givens: &Givens, luck: Chance, patience: f64, spread: f64) -> Habit { habit::draw(givens, luck, patience, spread) }
    /// None when there is nothing to go by: no price ever, and no cost.
    pub fn expects(&self, seen: &Seen, cost: Option<Price>) -> Option<Price> { habit::expects(self, seen, cost) }
    /// The next ask, from the last one: up when the shelf runs short, down when it piles
    /// up, and never for less than `floor`.
    pub fn next_ask(&self, last: Price, floor: Price, weeks_in_stock: f64, weeks_wanted: f64) -> Price {
        habit::next_ask(self, last, floor, weeks_in_stock, weeks_wanted)
    }
}
