//! How a price comes about (design page 10). One rule for goods, hours of work, rooms,
//! ground and loans.
//!
//! Knows: who came to market today, what each asks and what each would give.
//! Does not know: goods, trades, towns or days. It could be tried with three made-up
//! bakers.
//! Promises: everybody who trades pays one price, the cost of the last source needed.
//! When there is not enough, the price climbs until those who would give least go
//! without; and [`told`] says of those who went home without how much more they would have
//! bought at what the thing costs to make, and what those would have given who needed it this week.
//!
//! # Why it should hold still
//!
//! Three things keep a market from lurching, and none of them is a cap.
//!
//! * **Few come at once.** A ware meets once a week in each town, on a day of its own,
//!   and a buyer comes only in some weeks. Nobody's plan is everybody's plan.
//! * **Sellers pace themselves.** An ask holds what should be sold before the next
//!   delivery, not the whole shelf ([`pace`]).
//! * **Shops leave their prices standing.** What is made is sold at the price on the door, and
//!   that is changed only when what its maker would now ask is a good way off ([`Habit::tag`]).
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
//! # Two ways to a price
//!
//! Design page 10 leaves open who sets a price. The first draft lined everything up as above, nails
//! and loans like corn. Now two kinds of ware go two ways, and here is why.
//!
//! * **What the sources saw.** Of the prices of raw goods 99 in 100 changed in a month, of those in
//!   shops 5 to 11, by a tenth or a sixth when they did (`comparison/reading/markets.md`). Corn and
//!   cattle are sold in a crowd, a different lot every week, and find a price of the day. A pot has a price
//!   because the potter has chalked it up.
//! * **What the line-up did to made goods.** It climbs to what the last buyer would give whenever all
//!   sources are used up. For corn that is a true thing to say: there will be no more before
//!   August. For nails it said that a box is worth what the most hurried builder in town would
//!   give, and once a last mark for timber stood at 310,484 pounds beside a usual 0.47. No smith
//!   ever saw such an offer: his nails were gone at the old price, and the builder had come late.
//! * **What it did to loans.** With one lender in a town and coin for half the plans, builders bid one
//!   another up to 165 in a hundred. A bank does not hold an auction. It says what it asks, and when
//!   its till runs low it asks more of the next. So loans have a posted price too.
//! * **What is lost.** A shortage is told by empty shelves ([`Told::unmet`]) before it is told by the price, and the price
//!   follows as fast as the maker walks. And a dear one that still stands there says nothing of those who would buy at what it
//!   costs to make: that has to be asked of them ([`Told::short`]). Founders and makers read it, so they hear of it as soon as before.
//!   In a famine that matters little: the corn itself is still sold in the first way.
//! * **What stays the same.** The cheapest source still sells first, and a dear one is still paid
//!   only when the cheap ones are used up. So prices still tend to the cost of the last source that is
//!   needed; that is page 10's check, and `iso-run market` lays the two side by side.
//!
//! The dear source no longer pays the cheap one a rent every week. A maker who sells out every week
//! puts his price up until he does not, and so he gets it all the same, some weeks later.
//!
//! | | Raw: what fields, herds, woods, waters and pits give, and what is picked up again | Made: all the rest, and loans |
//! |---|---|---|
//! | Price | one for all, of the day | each seller's own, paid as it stands |
//! | Moves | at every market | when it is about a tenth off |
//! | Goes by | the last price, the same week last year, the slow mean | cost, one's own last price, the slow mean |
//! | Too little of it | the price climbs until some go without | the most pressing wants come first, and the rest go without |
//!
//! # On trust
//!
//! In 1750 most of what one master sold to another was not paid for on the day ([`Trusted`]). The market knows as
//! much of that as it has to: how much each seller lets each buyer have, and what he adds for it. The price it
//! tells is what is paid for with coin. What is had on trust costs more, so whoever has coin lying idle pays with that first,
//! and whoever has better use for it says so ([`Bid::days`]).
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
mod vain;
pub use vain::{For, IN_EARNEST, Stall, Told, had, told};

use base::*;
use serde::{Deserialize, Serialize};

base::givens! { pub GIVENS:
    /// What a seller adds to cost when asking, on the middle.
    MARGIN = 0.08, "of cost", Chosen, "a guess at what a shopkeeper adds for the risk of not selling";
    /// How many times that somebody adds who has no rival in the town.
    ALONE_ADDS = 2.0, "times", ReadBefore, "comparison/reading/markets.md: a second doctor or druggist comes only where four times as many people buy as keep the first, so each of the two needs twice the customers that the first one needed alone (Bresnahan and Reiss 1991, table 5)";
    /// How far an ask moves at most in one step, on the middle.
    STEP = 0.05, "of the price", Chosen, "a guess; bakers and grocers change a price by a penny in the shilling or two";
    /// How far what a shop or a works would now ask has to be from the price on its door before that is
    /// changed.
    HOLDS = 0.1, "of the price", ReadBefore, "comparison/reading/markets.md: when shops changed a price it was by 16 in a hundred in 1889 to 1891 (Kackmeister 2005, table 5) and by 8.5 in 1998 to 2005 (Nakamura and Steinsson 2008, table VIII); the page takes 8 to 15";
    /// How much weight people give the last price of what is made, on the middle. The four weights
    /// are shares of their own sum.
    BY_LAST = 0.35, "weight", Chosen, "comparison/reading/markets.md: that makers put cost first is read (54 in 100 firms, Fabiani and others 2006, table 4), the shares are a choice";
    /// Weight of the mean of three years, for the same.
    BY_SLOW = 0.25, "weight", Chosen, "as the line above";
    /// Weight of the price in the same week a year ago, for the same.
    BY_SEASON = 0.0, "weight", Chosen, "as the line above: nails have no season";
    /// Weight of one's own cost, for the same.
    BY_COST = 0.4, "weight", Chosen, "as the line above; and Stella, 19 Dec 2026, 'mix them in different proportions'";
    /// The four for what comes from fields, herds, woods, waters and pits: the last price,
    RAW_BY_LAST = 0.5, "weight", Chosen, "comparison/reading/markets.md: the order is read (Hommes 2010 has 0.65 for the last price in the laboratory), the shares are a choice";
    /// the mean of three years,
    RAW_BY_SLOW = 0.2, "weight", Chosen, "as the line above";
    /// the same week a year ago,
    RAW_BY_SEASON = 0.3, "weight", Chosen, "as the line above";
    /// and one's own cost: what a harvest cost is spent, and nobody at the market asks for it.
    RAW_BY_COST = 0.0, "weight", Chosen, "as the line above";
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
    /// No less than the first and no more than the second to any one buyer. A lender writes no papers for five
    /// pounds, and spreads what he lends.
    pub each: Option<[Amount; 2]>,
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
    /// what a loan is for. For goods: whether he would have them on trust ([`NO_TRUST`], [`COIN_FIRST`], [`TRUST_FIRST`]);
    /// for how many days is for the seller to say.
    pub days: i32,
    pub pledge: Option<books::Pledge>,
}

/// Whoever buys goods pays for them on the day.
pub const NO_TRUST: i32 = 0;
/// He pays with coin as far as he brought any, since what is had on trust costs more, and has the rest on trust.
pub const COIN_FIRST: i32 = 1;
/// He has as much on trust as anybody lets him, and keeps his coin for what cannot wait: hands, rent, and those who trust nobody.
pub const TRUST_FIRST: i32 = 2;
/// Beside one of the three: what he comes for is to lie somewhere, against a week in which there is none or until somebody asks
/// for it, and nothing stands still and nobody goes hungry this week if he does not get it ([`Told::to_keep`]).
pub const TO_KEEP: i32 = 4;
/// And beside that: he has no use for it himself and means to sell it again, here or elsewhere. What he gives says what he believes that
/// others will give him, and nothing of what it is worth to anybody.
pub const TO_SELL: i32 = 8;
/// Or he puts it into the ground or breeds from it, and it comes back as more of the same. What seed is worth goes by what the corn of next year will
/// bring, and a ewe by her lambs, so it says no more than a merchant's bid about what corn or mutton is worth to anybody who eats it.
pub const TO_SOW: i32 = 16;
/// He needs it now, and once he has it he will not come again: the zinc for one roof. He asks for the same zinc at every market until he has it, and whoever counted him each time would build a works
/// for a customer who comes once. In a country of 1836 five sixths of all that founders laid out went into works for such orders, of a dozen times what the town used.
pub const ONCE: i32 = 32;
/// Somebody who keeps house as well buys it for the work that he does at home: he weaves it or bakes it and sells what comes of it. His family buys the same flour for its own bread at the same stall.
pub const TO_WORK_UP: i32 = 64;

impl Bid {
    /// Of goods alone, and so are the next: for all else `days` are days.
    pub fn is_to_keep(&self) -> bool { self.days & TO_KEEP != 0 }
    pub fn is_to_sell(&self) -> bool { self.days & TO_SELL != 0 }
    /// He eats it, burns it, wears it out or makes something else of it.
    pub fn is_to_use(&self) -> bool { self.days & (TO_SELL | TO_SOW) == 0 }
    /// What he has come for.
    pub fn comes_for(&self) -> For {
        if self.is_to_sell() { For::Sale } else if self.days & TO_SOW != 0 { For::Seed } else if self.is_to_keep() { For::HisStore } else if self.days & ONCE != 0 { For::OneOrder } else { For::TheWeek }
    }
    pub fn is_to_work_up(&self) -> bool { self.days & TO_WORK_UP != 0 }
    /// Which of the three it is.
    pub fn pays(&self) -> i32 { self.days & !(TO_KEEP | TO_SELL | TO_SOW | ONCE | TO_WORK_UP) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    pub ask: usize,
    pub bid: usize,
    pub amount: Amount,
    /// Where all pay one price, that price; where each seller has posted one, his. For what is had on trust
    /// the wait is in it.
    pub price: Price,
    /// Had on trust: goods today, and coin in some months.
    pub later: bool,
}

/// So much one seller would let one buyer have today and be paid for later.
///
/// Who trusts whom is not known here. Whoever holds the market finds it out beforehand, for each two who meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trusted {
    /// Their places in the two lists. The list of these is in the order of the buyers, then of the sellers.
    pub bid: usize,
    pub ask: usize,
    pub most: Coin,
    /// What he adds for each pound, for the wait and the risk.
    pub adds: Price,
    /// The place in this list of the first pair of the same two people. One who has come with two slips, one for the week and one for his store, is one buyer to
    /// whoever trusts him: what he had on the one is off what he may have on the other ([`same_two`]).
    pub with: usize,
}

/// Finds for each pair the first of the same two. `who` is to scribble on.
pub fn same_two(pairs: &mut [Trusted], bids: &[Bid], who: &mut Vec<(Party, usize, usize)>) {
    who.clear();
    who.extend(pairs.iter().enumerate().map(|(n, t)| (bids[t.bid].who, t.ask, n)));
    who.sort_unstable();
    for two in who.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) { for t in two { pairs[t.2].with = two[0].2; } }
}

/// Nobody writes a bill for less than this, some two pence. Whoever wants a farthing's worth of glue pays for it or goes without.
pub const LEAST_BILL: Coin = Coin(ONE / 100);

impl Trusted {
    /// What a measure costs somebody who pays later.
    fn price(&self, price: i64) -> i64 { ((price as i128 * (ONE + self.adds.0.max(0)) as i128 + ONE as i128 - 1) / ONE as i128).min(i64::MAX as i128 / 4) as i64 }
}

/// What can be had on trust at a market: by whom from whom, and how much each seller lets stand out in all, by his place in the list.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnTrust<'a> { pub pairs: &'a [Trusted], pub lets: &'a [Coin] }

/// What came of one market day in one ware.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meeting {
    /// None when nobody sold. Never a number for what cannot be had. Where sellers post their
    /// prices, what was paid on the mean: a last loaf at a fancy price is one loaf among many.
    pub price: Option<Price>,
    pub trades: Vec<Trade>,
    pub sold: Amount,
    /// Offered and not wanted.
    pub left: Amount,
    /// The cheapest source not needed: how far the price is from its next step.
    pub next: Option<Price>,
    /// What those who went home without are heard by ([`told`]): what the thing went for, if all of it is gone at that; what the last source that was needed asks; and the cheapest that is
    /// still to be had. Where each has written his price on the door it has gone for the dearest at which anybody bought, and only when every shelf is bare.
    pub paid: Option<Price>,
    pub asked: Option<Price>,
    pub still: Option<Price>,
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
///
/// For what is brought to market to be gone by evening, corn and cattle, and for hours, rooms and
/// ground. What stands on a shelf with a price on it is sold by [`posted`].
///
/// Whoever has not the coin for all he came for has the rest on trust, from those who trust him.
pub fn meet(asks: &[Ask], bids: &[Bid], trust: OnTrust, luck: Chance) -> Meeting { meet::meet(asks, bids, trust, luck) }

/// Sellers have written their price on the door, and nobody haggles. Buyers bring the same list as to [`meet`], and
/// go where it is cheapest and still to be had, and then to the next door, for as long as the price there is one they
/// would give. Those come first to whom it matters most, and among equals `luck` decides: whoever has no bread in the house
/// stands there at dawn, a maker whose works stands still for want of leather sends his boy before breakfast, and
/// whoever fills his larder comes in the afternoon. Whoever comes when the shelves are empty goes home with nothing; what that
/// comes to says [`told`], and the seller thinks about his price before the next market.
///
/// (Design page 10 recommends "whoever comes first, in an order that changes every market day". It was built so at first.
/// But then leather goes to whoever happens to be there, and a shoemaker stands idle beside people who have some to
/// spare. Among equals the order still changes every day.)
///
/// Somebody who is trusted at a door can have things there without paying today, if he would still have them at what the
/// wait is asked. Whether that or his coin goes first is for him to say; and where he is not trusted he goes on to the next door.
pub fn posted(asks: &[Ask], bids: &[Bid], trust: OnTrust, luck: Chance) -> Meeting { meet::posted(asks, bids, trust, luck) }

/// The same for loans, which a lender does not give to whoever is keenest: that is mostly somebody who will not pay. Those
/// come first whom he likes best, by `likes`, one number for each bid. Nobody may take more than `most`, by law; whoever would ask
/// more brings nothing.
///
/// `rooms` says of those who owe to a lender already how much more he lets them have, in the order of the bids and of the asks among them:
/// whoever has all that one house lends to one name goes on to the next door.
pub fn chosen(asks: &[Ask], bids: &[Bid], most: Price, likes: &[f64], rooms: &[Room], luck: Chance) -> Meeting { meet::chosen(asks, bids, most, likes, rooms, luck) }

/// What a lender still lets one borrower have. `bid` and `ask` are places in the two lists.
#[derive(Clone, Copy, Debug)]
pub struct Room { pub bid: usize, pub ask: usize, pub most: Amount }

/// How many times the usual margin somebody adds who sells so large a part of all that is sold of a thing in a
/// town, between nought and 1.
///
/// One seller of a thing is usual in a small town: people take it at his price or walk to the next market.
/// Where there are two they look at one another, and a third changes little more. That is why a post is
/// dear, and not only because it is far off.
pub fn adds_alone(givens: &Givens, part: f64) -> f64 {
    // Half of it is what one of two sells.
    maths::lerp(1.0, givens.get(&ALONE_ADDS).max(1.0), (2.0 * part - 1.0).clamp(0.0, 1.0))
}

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
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Habit {
    /// How they weigh what they see of something made, and of something raw.
    pub made: Weights,
    pub raw: Weights,
    /// What a year's waiting is asked, about 0.10, different for each (Stella, 22 Dec).
    pub patience: f64,
    /// What is added to cost when asking.
    pub margin: f64,
    /// How far an ask moves in one step when the shelf is too full or too empty.
    pub step: f64,
    /// How far off a price on the door has to be before it is changed.
    pub holds: f64,
}

/// Weights, together 1: the last price, the slow mean of three years, the same season last
/// year, one's own cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Weights {
    pub last: f64,
    pub slow: f64,
    pub season: f64,
    pub cost: f64,
}

/// What can be seen of a ware's price in one place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    pub last: Option<Price>,
    pub slow: Option<Price>,
    pub year_ago: Option<Price>,
    /// What it has cost for as long as people remember, in the money of today. Nobody goes by it for the next market; for a later year they do
    /// (`judging::Ahead`).
    pub long: Option<Price>,
    /// Is it raw: from a field, a herd, a wood, the water or a pit (`facts::Find::raw`)?
    pub raw: bool,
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
    /// What somebody asks today for a thing that has a price of the day: corn, cattle, coal. It begins from what
    /// the thing is worth here now, and answers the heap that lies there: a barn that would last twice as long as
    /// until the harvest has to go cheaper, or it will still be full when the new corn comes in. Nobody
    /// remembers what he asked last week.
    pub fn of_the_day(&self, worth: Price, floor: Price, weeks_in_stock: f64, weeks_wanted: f64) -> Price {
        habit::of_the_day(worth, floor, weeks_in_stock, weeks_wanted)
    }
    /// The same for somebody with a price on his door and others beside him who sell the same.
    /// `others` is what it goes for in the town, and `vain` what part of all who came for it went home
    /// without. A shelf that is empty because he was the cheapest is no shortage: whoever came too late
    /// went next door. So he puts his price up as far as theirs, and beyond that only in the measure
    /// in which people went without.
    pub fn next_among(&self, last: Price, floor: Price, weeks_in_stock: f64, weeks_wanted: f64, others: Option<Price>, vain: f64) -> Price {
        habit::next_among(self, last, floor, weeks_in_stock, weeks_wanted, others, vain)
    }
    /// The price on the door: the one that stands there, unless what would now be asked is too far
    /// from it, or it would not even bring back `floor`. Nought for a door with nothing on it yet.
    pub fn tag(&self, stands: Price, would: Price, floor: Price) -> Price { habit::tag(self, stands, would, floor) }
    /// What a change of one's own cost since the last time does to an ask: a part of it is passed
    /// on at once, as large as the weight one gives to cost. The rest comes with the shelf.
    pub fn passes_on(&self, ask: Price, cost_was: f64, cost_is: f64) -> Price { habit::passes_on(self, ask, cost_was, cost_is) }
}
