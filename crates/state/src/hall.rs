//! A public purse with everything it keeps: the government's own, and that of each town.
//!
//! "One more purse" (design page 12). It hires in the same markets as everybody, buys fuel
//! and paper there, and when it cannot pay it goes without.
//!
//! What it does is a list of [`Chore`]s. Each says which hands it takes, what it uses up in
//! a month and what comes of it, and is done as far as hands and goods reach.

use crate::{given::*, sums::MONTH};
use base::*;
use board::{Look, Tray};
use cost::roll::{Goes, Roll};
use books::{BookAct, Books, Terms, Why};
use facts::Task;
use market::Bid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Hall {
    pub who: Party,
    pub key: Key,
    /// Where its purse is. The government's is at its seat.
    pub town: Option<TownId>,
    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,
    /// When a purse was asked for.
    pub asked: Option<Day>,
    pub places: Vec<Place>,
    pub chores: Vec<Chore>,
    pub hands: Vec<HandWant>,
    pub goods: Vec<GoodWant>,
    pub posts: Roll,
    pub wish: Option<Wish>,
    pub rising: Option<(Wish, Day)>,
    /// Pounds in the chest that are laid by for what it wishes for or has rising; and of the government, for
    /// the houses that the law has ordered of the towns ([`crate::council::Council::claim`]). Nobody is hired
    /// with them, they lower no rate and no tax, and no loan is paid back with them.
    pub laid_by: f64,
    /// What a town would have for itself while it waits for a house that the law has ordered, and pounds that are laid by for that out of
    /// its own rate. A school that everybody pays for is no reason to do without a quay for ten years: until this stood beside
    /// it, the law's houses came first year after year and no town ever came to its own.
    pub own: Option<Wish>,
    pub own_laid: f64,
    /// Hours of others that it has bought and that no shelf keeps, an advocate's in court: what of them has not been
    /// counted for its work yet.
    pub had: Vec<(GoodId, f64)>,
    /// Pounds in the chest that others have paid for something that it has done for them, and that is not done yet
    /// ([`crate::deeds`]).
    pub held: f64,
    /// What it sold in the last month, gliding.
    pub sold: Vec<(GoodId, f64)>,
    /// What was paid into its purse and out of it, by whom and why as the world noted it.
    pub took: Ledger,
    pub spent: Ledger,
    /// Pounds of taxes or rates that it asked for in the last year, gliding like those two. What is asked for is not what
    /// comes in: a purse may be empty, a door shut, a farm behind with its wages.
    pub asks: f64,
    /// Pounds a year that all chores cost, and how much of it the law asks for.
    pub need: f64,
    pub of_law: f64,
    /// How many children are to be taught in the church until there are desks for them, in sizes of a school.
    pub in_church: f64,
    /// How much of a court sits without a house of its own, in sizes of one.
    pub in_an_inn: f64,
    /// Chores left out for want of money, at the last reckoning.
    pub cut: u16,
    /// Pounds a year that it gives back to its people, to each head alike: what it has to raise in a year came out below nothing ([`Hall::gives_back`]).
    pub back: f64,
}

/// A public building.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Place {
    /// A line of [`crate::services::SERVICES`].
    pub service: u8,
    pub build: BuildId,
    pub site: SiteId,
    pub size: f64,
    pub built: i16,
    pub cost: f64,
    /// Pounds a year that the menders ask to keep it up. They come to the owner of a hall
    /// by themselves (`building`), and pull down one that nobody pays for.
    pub upkeep: f64,
    /// By which recipe it does what it is for.
    pub recipe: Option<RecipeId>,
    /// What it has gone to market for since the last yearly look and has nothing of. It is worked without.
    pub without: Vec<GoodId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Doing {
    Clerks, Watch, Roads, Place(SiteId),
    /// Lessons in the nave of the church on weekdays, for children whom the law sends to school before one stands.
    Lessons,
    /// Judges who sit in an inn or in the market hall, where the region has no court house.
    Assizes,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Chore {
    pub what: Doing,
    /// Hours a day, by trade; measures a month, by good.
    pub hands: Vec<(TradeId, f64)>,
    /// Those among them without whom nothing of it is done: teachers in a school, nurses in a
    /// hospital. The rest mind the house.
    pub needs: Vec<TradeId>,
    pub goods: Vec<(GoodId, f64)>,
    /// What it makes in a month that is sold, and for how little.
    pub gives: Option<(GoodId, f64, f64)>,
    pub cost: f64,
    /// Share of the cost that the law has everybody pay.
    pub paid: f64,
    /// The weekday it is done on.
    pub on: i32,
    /// How much of it is really done, gliding over some weeks.
    pub share: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct HandWant { pub trade: TradeId, pub hours: f64, pub on: i32, pub vain: f32 }
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct GoodWant { pub good: GoodId, pub month: f64, pub on: i32 }

/// Something it means to have built, and is saving for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Wish { pub what: Wished, pub cost: f64, pub paid: f64, pub since: Day }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Wished {
    House { service: u8, build: BuildId, size: f64 },
    Net { service: u8, build: BuildId, metres: f64 },
    /// Something that whoever builds has drawn up for the whole town: a quay, rails in the streets, a road round it.
    Work { what: board::TownWorkWhat },
    /// A lake in the hills for a water works whose river has too little in summer, and the pipe from there.
    Lake { service: u8, build: BuildId, reach: ReachId, along_m: f64, high_m: f64, main_m: f64, has: f64 },
}

/// Pounds by reason over the last year, gliding, so that no January empties it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Ledger(pub Vec<(Why, f64)>);

/// Of what stands in a ledger for the last year, what is left of it a day later.
pub(crate) const STAYS: f64 = 1.0 - 1.0 / rate::YEAR;

impl Ledger {
    pub fn add(&mut self, why: Why, pounds: f64) {
        match self.0.binary_search_by(|l| l.0.cmp(&why)) {
            Ok(i) => self.0[i].1 += pounds,
            Err(i) => self.0.insert(i, (why, pounds)),
        }
    }
    pub fn fade(&mut self) {
        self.0.iter_mut().for_each(|l| l.1 *= STAYS);
        // What has shrunk to nothing is taken off the list.
        self.0.retain(|l| l.1 >= 0.01);
    }
    pub fn of(&self, why: Why) -> f64 { self.0.iter().find(|l| l.0 == why).map_or(0.0, |l| l.1) }
    pub fn sum(&self) -> f64 { self.0.iter().map(|l| l.1).sum() }
    /// For the board.
    pub fn a_month(&self) -> Vec<(Why, ByMonth<Coin>)> { self.0.iter().map(|l| (l.0, ByYear::of(l.1).a_month().kept())).collect() }
}


/// The weekday on which a ware meets its buyers in a town.
pub(crate) fn market_day(look: &Look, town: TownId, ware: WareId) -> i32 {
    (0..7).find(|d| Look { day: Day(*d), ..*look }.meets(town, ware)).unwrap_or(0)
}

/// What a year of somebody's work costs in a town, for whoever usually does a task.
pub(crate) fn a_year_of(look: &Look, town: TownId, task: Task) -> Option<f64> {
    crate::services::usual(look.facts, task).map(|who| usual_wage(look, town, who) * cost::year_hours(look, town).0)
}

/// What a hall reckons with for an hour of somebody, a year's work or one post: what hands of the trade come for here ([`cost::hiring::comes_for`]), and not what
/// the last market made of it. Of clerks and teachers a hall is often most of the market, and the last price
/// was its own last bid. When it went by that and offered a little more each week in which nobody came,
/// an hour of a clerk cost a hundred times the usual within the year.
pub(crate) fn usual_wage(look: &Look, town: TownId, trade: TradeId) -> f64 { cost::hiring::comes_for(look, town, trade) }

/// What a measure of a good costs in a town, bought or made: what it goes for these weeks ([`board::WareLine::going`]), and not what one
/// crumb of it was sold for on the last market day. A hall reckons a whole year with it.
pub(crate) fn price(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let w = crate::ware(look, town, look.facts.find.good_ware[good])?;
    let cost = || (town.index() < look.board.costs.rows()).then(|| look.board.costs[(town, good)].cost).flatten();
    w.going.or(w.price).or(w.slow).or_else(cost).map(Price::to_f64)
}

/// How high a rate or a tax is really set. Where half and more of what is asked for does not come in, those who owe the rest have
/// nothing in their purses, and a higher one asks only them: so nobody asks for more than twice what came in last year. One council,
/// short of coin, had raised its rate forty times over in two years and had no more for it. `laid` is what it is laid on, all of it.
pub(crate) fn bearable(look: &Look, hall: &Hall, laid: &[crate::sums::Laid], wants: f64) -> f64 {
    if hall.comes_in() < 0.5 { wants.min(crate::sums::level(look, laid, 2.0 * hall.took.of(Why::Tax))) } else { wants }
}

/// What a public purse has to raise in a year, and how a council and the government both reckon it: what it lays out and lays by, so much more in the chest that this lasts
/// for the months which it keeps in hand, less what lies there and what it has without asking anybody. It can come out below nothing. Then nobody is asked for a tax,
/// and what is over goes back ([`Hall::gives_back`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Raises { pub lays_out: f64, pub itself: f64, pub fills: f64 }

impl Raises {
    pub fn new(look: &Look, hall: &Hall, lays_out: f64, keeps_for: f64, lies: f64) -> Raises { Raises { lays_out, itself: hall.brings_itself(look.books), fills: keeps_for / 12.0 * look.given(&IN_HAND) - lies } }
    pub fn all(&self) -> f64 { self.lays_out + self.fills - self.itself }
}

impl Hall {
    /// Pounds that come in within a year without a tax: rent of its woods and houses, its part of what its firms earn, what is paid for the use of its trams and for
    /// its river walls, and interest on what it has at a bank or has lent.
    pub fn brings_itself(&self, books: &Books) -> f64 {
        // A town that pays on its loan pays interest and a part of the loan under one name, and that part is no income. So the interest is read from the
        // promise, as `people` read theirs; of whoever is behind none comes.
        let lends = |d: &books::Deal| match d.terms { Terms::Loan { owed, rate, .. } if d.ended.is_none() && d.behind.is_none() => owed.to_f64() * rate.to_f64(), _ => 0.0 };
        let lent: f64 = books.is_owed(self.who).into_iter().map(|d| lends(books.deal(d))).sum();
        lent + [Why::Rent, Why::Share, Why::Interest, Why::Toll].iter().map(|w| self.took.of(*w)).sum::<f64>()
    }

    /// Half of the way (`moves`) to giving back in a year what lies there beyond all that a year asks of it. What it owes is paid back before anybody is given
    /// anything, and `waits` is what somebody else is to have of it first.
    ///
    /// A rate cannot fall below nothing, and until this stood here what was over then lay there for good: in new lands the woods brought the government more than it
    /// needed, and after some forty years it had a third of all coin and in one land three quarters.
    pub fn gives_back(&mut self, look: &Look, raises: &Raises, waits: f64, moves: f64) {
        let over = (-raises.all() - self.owes(look.books) - waits).max(0.0);
        self.back += (over - self.back) * moves;
    }

    /// Pays the oldest of its loans back, as far as `most` goes. One at a time.
    pub fn pays_back(&self, look: &Look, tray: &mut Tray, most: f64) {
        let Some(d) = self.loans(look.books).first().copied() else { return };
        let Terms::Loan { owed, .. } = look.books.deal(d).terms else { return };
        let back = Coin::from_f64(most).at_least_none().min(owed);
        if back.is_some() { tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Settle { deal: d, coin: back }); }
    }

    /// What somebody has of that on his day of the month, if so many of all heads are his.
    pub fn hands_back(&self, heads: f64, of_all: f64) -> f64 { if of_all > 0.0 { self.back * MONTH as f64 / rate::YEAR * (heads / of_all).min(1.0) } else { 0.0 } }

    pub fn new(who: Party, key: Key, town: TownId) -> Hall { Hall { who, key, town: Some(town), ..Hall::default() } }

    /// Asks for a purse and a store in its town, once.
    pub fn ask_for_purse(&mut self, look: &Look, tray: &mut Tray) {
        let Some(town) = self.town else { return };
        /// Days after which it asks again.
        const PATIENT: i32 = 30;
        if self.purse.is_some() || self.asked.is_some_and(|d| look.day - d < PATIENT) { return; }
        self.asked = Some(look.day);
        tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Open { owner: self.who, town });
    }

    pub fn coin(&self, look: &Look) -> f64 { self.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()) }
    /// What of it is there for the needs of the day.
    pub fn at_hand(&self, look: &Look) -> f64 { (self.coin(look) - self.laid_by - self.own_laid - self.held).max(0.0) }
    /// What of that is there for others, when those who sit at its desks have their pay for the next weeks. The government pays
    /// pensions, relief and what towns have of it out of this and no more. It goes as far as its clerks do: once it had paid
    /// them last, and within half a year a country of a million had nobody who asked for a tax, and no pensions either.
    pub fn for_others(&self, books: &Books, givens: &Givens) -> f64 {
        let coin = self.purse.map_or(0.0, |p| books.can_pay(p).to_f64());
        (coin - self.laid_by - self.held - self.need / 12.0 * givens.get(&IN_HAND) / 2.0).max(0.0)
    }
    /// Its debts, the oldest first: what it borrowed itself, and what came to it with a house
    /// that was built on credit.
    pub fn loans(&self, books: &Books) -> Vec<DealId> {
        let mut all = books.owes(self.who);
        all.retain(|d| matches!(books.deal(*d).terms, Terms::Loan { .. }));
        all.sort_by_key(|d| (books.deal(*d).since, *d));
        all
    }
    /// Pounds that it still owes on all of them.
    pub fn owes(&self, books: &Books) -> f64 { self.loans(books).into_iter().map(|d| if let Terms::Loan { owed, .. } = books.deal(d).terms { owed.to_f64() } else { 0.0 }).sum() }
    /// Pounds a year that it pays on them, as they were agreed.
    pub fn debts(&self, books: &Books) -> f64 { self.loans(books).into_iter().map(|d| books.deal(d).a_year().0).sum() }

    /// Of a pound that is asked for in taxes or rates, the part that has come in lately. Whoever sets a rate counts on that,
    /// or he sets it for years as if everybody paid and has an empty chest.
    pub fn comes_in(&self) -> f64 {
        /// Before a few pounds have been asked for nobody can tell.
        const FROM: f64 = 1.0;
        if self.asks < FROM { return 1.0; }
        (self.took.of(Why::Tax) / self.asks).clamp(0.05, 1.0)
    }

    pub fn hired(&self, trade: TradeId) -> f64 { self.posts.hours_of(trade) }
    /// How much of the hours it wants of a trade it has.
    pub fn filled(&self, trade: TradeId) -> f64 {
        let wants = self.hands.iter().find(|h| h.trade == trade).map_or(0.0, |h| h.hours);
        if wants > 0.0 { (self.hired(trade) / wants).min(1.0) } else { 1.0 }
    }

    /// Adds up what the chores take, and finds out on which day each is to be had.
    pub fn reckon_wants(&mut self, look: &Look) {
        let Some(town) = self.town else { return };
        let (old, had) = (std::mem::take(&mut self.hands), std::mem::take(&mut self.goods));
        for c in &self.chores {
            for (trade, hours) in &c.hands {
                match self.hands.iter_mut().find(|h| h.trade == *trade) {
                    Some(h) => h.hours += hours,
                    None => {
                        let before = old.iter().find(|h| h.trade == *trade);
                        let on = before.map_or_else(|| market_day(look, town, look.facts.find.trade_ware[*trade]), |h| h.on);
                        self.hands.push(HandWant { trade: *trade, hours: *hours, on, vain: before.map_or(0.0, |h| h.vain) });
                    }
                }
            }
            for (good, month) in &c.goods {
                match self.goods.iter_mut().find(|g| g.good == *good) {
                    Some(g) => g.month += month,
                    None => {
                        let before = had.iter().find(|g| g.good == *good);
                        let on = before.map_or_else(|| market_day(look, town, look.facts.find.good_ware[*good]), |g| g.on);
                        self.goods.push(GoodWant { good: *good, month: *month, on });
                    }
                }
            }
        }
        // A trade it wants no more of still has its people: they are let go in `hire`.
        for p in self.posts.iter() {
            if self.hands.iter().all(|h| h.trade != p.trade) {
                let on = market_day(look, town, look.facts.find.trade_ware[p.trade]);
                self.hands.push(HandWant { trade: p.trade, hours: 0.0, on, vain: 0.0 });
            }
        }
    }

    /// What came in for something it owns in another town goes into the chest at home.
    fn send_home(&self, look: &Look, tray: &mut Tray, home: PurseId) {
        for from in look.books.purses_of(self.who).into_iter().filter(|p| *p != home) {
            let most = look.books.can_pay(from);
            if most.is_some() { tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Pay { from, to: home, most, why: Why::Moved }); }
        }
    }

    /// As it stands when an old country is laid out: coin for the months that it keeps in hand, paper
    /// and fuel for two weeks, a year of wages and bills behind it, and its people at their posts.
    /// Tells how much coin that is.
    pub fn as_ever(&mut self, look: &Look, tray: &mut Tray) -> f64 {
        let (Some(town), Some(purse)) = (self.town, self.purse) else { return 0.0 };
        // Its people have been at their work for years. From here on it goes by who is really there.
        self.chores.iter_mut().for_each(|c| c.share = 1.0);
        self.reckon_wants(look);
        let chest = (self.need + self.mending(look)) / 12.0 * look.given(&IN_HAND);
        tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Coin { purse, coin: Coin::from_f64(chest) });
        let gives: Vec<(GoodId, Amount)> = self.goods.iter().map(|g| (g.good, Amount::from_f64(g.month / rate::WEEKS_IN_MONTH * 2.0))).filter(|g| g.1.is_some()).collect();
        if let (Some(store), false) = (self.store, gives.is_empty()) { tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Run { store, takes: Vec::new(), gives, why: Why::ByHand, rest: books::Rest::Usual }); }
        let mut wages = 0.0;
        for want in &self.hands {
            let hours = want.hours - self.hired(want.trade);
            if !Amount::from_f64(hours).is_some() { continue; }
            wages += want.hours * cost::wage(look, town, want.trade) * cost::WORK_DAYS;
            cost::hiring::as_ever(look, tray, (self.who, purse, town), want.trade, hours, look.given(&POST_DAYS));
        }
        self.spent.add(Why::Wages, wages);
        for g in &self.goods { if let Some(p) = price(look, town, g.good) { self.spent.add(Why::Bought(look.facts.find.good_ware[g.good]), g.month * 12.0 * p); } }
        chest
    }

    /// Goes to the markets that meet today, for hands and for goods. `known` is what is known of who lives by which trade.
    pub fn to_market(&mut self, look: &Look, tray: &mut Tray, known: &crate::sums::Sums) {
        let (Some(town), Some(purse)) = (self.town, self.purse) else { return };
        let today = look.day.of_week();
        if look.turn(self.key, 30, "what came in elsewhere") { self.send_home(look, tray, purse); }
        // Whoever took a post in those trades that meet today may have left since, and then others are to be hired.
        self.posts.still_here(look.books, self.who, |trade| self.hands.iter().any(|h| h.trade == trade && h.on == today));
        // Nobody is promised a wage that is not in the chest for the next weeks.
        let coin = self.at_hand(look);
        let weeks_of_wages = cost::WORK_DAYS / 12.0 * look.given(&IN_HAND) / 2.0;
        let a_day = coin / weeks_of_wages;
        // The trades stand in the order of the chores: clerks, the watch, what the law asks for, and then what
        // the town likes to have. Whoever is hired for the more pressing work is not turned away
        // because the gardeners of the park are paid already, or a poor town would have a park and no
        // teacher.
        let mut spoken_for = 0.0;
        for i in 0..self.hands.len() {
            let want = self.hands[i];
            spoken_for += self.posts.a_day_of(want.trade);
            let free_a_day = (a_day - spoken_for).max(0.0);
            if want.on != today { continue; }
            let has = self.hired(want.trade);
            self.let_go(look, tray, want, has);
            let gap = want.hours - has;
            // Less than an hour a week is not worth asking for.
            if gap < 1.0 / 6.0 { continue; }
            // The most that an hour is worth to a hall is what lies there for it, when those who serve already have theirs: for all that it lacks, or for the first who comes.
            let day = cost::usual_day(look.givens, look.board);
            let lacks = cost::hiring::Lacks { trade: want.trade, hours: gap, worth: free_a_day / gap.min(day) };
            let (worth, usual) = cost::hiring::names(look, town, &lacks, cost::hiring::Names::OnePrice { vain: want.vain as f64 });
            // A hall says what it pays for a post, and pays nobody more. Where it is the only one who asks
            // for teachers a list of what it would give for the first of them would be the price of them all:
            // it bid against itself, four times its own last wage and four times that.
            let steps = [(Price::from_f64(worth), Amount::from_f64(gap)), (Price::default(), Amount::NONE), (Price::default(), Amount::NONE), (Price::default(), Amount::NONE)];
            let days = look.luck(self.key, "how long a post").who(look.facts.trades[want.trade].key).around(look.given(&POST_DAYS), 0.3);
            tray.bid(town, look.facts.find.trade_ware[want.trade], Bid {
                who: self.who,
                purse,
                store: None,
                steps,
                spend: Coin::from_f64(free_a_day),
                days: days as i32,
                pledge: None,
            });
            // Whether it was taken shows in what is hired next week. If nobody came because there was no coin
            // to pay him with, more of what is not there will bring nobody either. Nor does it where everybody who
            // knows the work here serves already: a school act once asked for three hundred teachers in a town
            // that had nine, and within a year a teacher was paid like a lord, the taxes were ten times what they had been, and
            // there were nine teachers.
            let there = known.living_by(town, want.trade) * day;
            self.hands[i].vain = cost::hiring::in_vain(want.vain as f64, false, free_a_day >= usual && there > has * 1.05) as f32;
            spoken_for += gap * worth;
        }
        let Some(store) = self.store else { return };
        let mut spend = coin / 4.0;
        for want in self.goods.iter().filter(|g| g.on == today && g.month > 0.0) {
            // Two weeks' use on the shelf, bought back every week.
            let gap = want.month / rate::WEEKS_IN_MONTH * 2.0 - look.books.has(store, want.good).to_f64() - self.had.iter().find(|h| h.0 == want.good).map_or(0.0, |h| h.1);
            if gap <= 0.0 { continue; }
            let Some(p) = price(look, town, want.good) else { continue };
            tray.bid(town, look.facts.find.good_ware[want.good], Bid {
                who: self.who,
                purse,
                store: Some(store),
                steps: market::steps(Price::from_f64(p), Amount::from_f64(gap), 1.0),
                spend: Coin::from_f64(spend),
                days: 0,
                pledge: None,
            });
            spend = (spend - gap * p).max(0.0);
        }
    }

    /// Ends posts nobody needs, and those it cannot pay: the last come go first.
    fn let_go(&mut self, look: &Look, tray: &mut Tray, want: HandWant, has: f64) {
        // A tenth too many are kept: they will be wanted when the next post lapses.
        self.posts.fewer(want.trade, has - want.hours * 1.1, Goes::Whole { beside: want.hours * 0.1 }, |p| look.books.deal(p.deal).missed > 2, |act| tray.book(self.who, crate::slips::NO_ANSWER, act));
    }

    /// Hours were bought at the market. They are used on the spot, and count in the week's work.
    pub fn served(&mut self, look: &Look, good: GoodId, much: Amount, tray: &mut Tray) {
        const A_DAY: f64 = 0.5;
        if look.facts.goods[good].spoils_a_day < A_DAY { return; }
        match self.had.iter_mut().find(|h| h.0 == good) { Some(h) => h.1 += much.to_f64(), None => self.had.push((good, much.to_f64())) }
        if let Some(store) = self.store { tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Run { store, takes: vec![(good, much)], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual }); }
    }

    /// Somebody took a post.
    pub fn took_on(&mut self, look: &Look, t: &board::TradeDone) {
        let Some(new) = self.posts.took_on(look, t) else { return };
        if let Some(h) = self.hands.iter_mut().find(|h| h.trade == new.trade) { h.vain = cost::hiring::in_vain(h.vain as f64, true, true) as f32; }
    }

    /// Does the week's part of every chore whose day it is.
    pub fn work(&mut self, look: &Look, tray: &mut Tray, roads: &[(LinkId, f64)]) {
        let (Some(town), today) = (self.town, look.day.of_week()) else { return };
        for i in 0..self.chores.len() {
            if self.chores[i].on != today { continue; }
            let c = &self.chores[i];
            // Without teachers there is no school. Without anybody to sweep it there is half of one.
            let does = c.needs.iter().map(|t| self.filled(*t)).fold(1.0, f64::min);
            let minding = c.hands.iter().filter(|h| !c.needs.contains(&h.0)).fold((0.0, 0.0), |(all, filled), (t, h)| (all + h, filled + h * self.filled(*t)));
            let hands = does * if minding.0 > 0.0 { 0.5 + 0.5 * minding.1 / minding.0 } else { 1.0 };
            let week = |month: f64| month / rate::WEEKS_IN_MONTH * hands;
            let lies = |g: GoodId| self.store.map_or(0.0, |s| look.books.has(s, g).to_f64()) + self.had.iter().find(|h| h.0 == g).map_or(0.0, |h| h.1);
            // What only does the work of hands over a line, a program for whoever writes the lists, is done by hands where there is none.
            let recipe = self.places.iter().find(|p| c.what == Doing::Place(p.site)).and_then(|p| p.recipe);
            let helps = |g: GoodId| recipe.is_some_and(|r| cost::helps(look.facts, r, g));
            let missing: f64 = c.goods.iter().filter(|g| helps(g.0) && hands > 0.0).map(|(g, m)| cost::stands_in_for(look, town, *g, (week(*m) - lies(*g)).max(0.0))).sum();
            let there: f64 = c.hands.iter().map(|h| h.1).sum::<f64>() * hands * cost::WORK_DAYS / 12.0 / rate::WEEKS_IN_MONTH;
            let hands = if missing > 0.0 { hands * there / (there + missing) } else { hands };
            // Nor does anybody wait for what only wears out: a pump that wants a new pipe goes on lifting for a while.
            let waits = |g: GoodId| recipe.is_none_or(|r| cost::needed(look.facts, r, g));
            let fed = c.goods.iter().filter(|g| g.1 > 0.0 && hands > 0.0 && !helps(g.0) && waits(g.0)).map(|(g, m)| (lies(*g) / week(*m)).min(1.0)).fold(1.0, f64::min);
            // What is handed over as a thing is never more than what went into it. A school without
            // paper still teaches, half as well, and a nurse without linen still sits by the bed.
            let is_thing = c.gives.is_some_and(|g| look.facts.goods[g.0].travels != facts::Travels::Never);
            let share = hands * if is_thing { fed } else { 0.5 + 0.5 * fed };
            if let Some(store) = self.store {
                let takes: Vec<(GoodId, Amount)> =
                    c.goods.iter().map(|(g, m)| (*g, Amount::from_f64(week(*m).min(look.books.has(store, *g).to_f64())))).filter(|t| t.1.is_some()).collect();
                for (g, m) in &c.goods { if let Some(h) = self.had.iter_mut().find(|h| h.0 == *g) { h.1 = (h.1 - week(*m)).max(0.0); } }
                let made = c.gives.map(|(g, m, least)| (g, Amount::from_f64(m / rate::WEEKS_IN_MONTH * share), least)).filter(|m| m.1.is_some());
                let gives: Vec<(GoodId, Amount)> = made.iter().map(|m| (m.0, m.1)).collect();
                if !takes.is_empty() || !gives.is_empty() {
                    let why = if gives.is_empty() { Why::UsedUp } else { Why::Made };
                    tray.book(self.who, crate::slips::NO_ANSWER, BookAct::Run { store, takes, gives, why, rest: books::Rest::Usual });
                }
                if let (Some((good, amount, least)), Some(purse)) = (made, self.purse) {
                    let ask = market::Ask { who: self.who, purse, store: Some(store), amount, least: Price::from_f64(least).max(Price(1)), each: None, what: None };
                    tray.ask(town, look.facts.find.good_ware[good], ask);
                }
            }
            if c.what == Doing::Roads {
                for (link, by) in roads { tray.way(self.who, crate::slips::NO_ANSWER, ways::WayAct::Mend { link: *link, by: (by / rate::WEEKS_IN_MONTH * share) as f32 }); }
            }
            let c = &mut self.chores[i];
            // Some four weeks until a change has fully worked through.
            c.share += (share as f32 - c.share) * 0.25;
        }
    }

    /// Pounds a year that everybody owes for what the law asks for: the wages that were agreed with those who are at their desks for
    /// it, what was really paid for paper and coal in the last year, and beside that the wages of a tenth of all posts, as long as there
    /// are posts free, so that there is coin for the next who can be hired. Whoever paid a town for three hundred teachers when it
    /// had nine would find it rich and himself without a penny.
    ///
    /// It is what was paid and no estimate. The estimate of one February, when a price had jumped for a month, came to 115 million
    /// pounds a year for the lessons of a town of 6,600 people; a twelfth of that was owed to it for good, four times all the
    /// coin there was, and the taxes of a whole country were raised for it.
    pub fn done_for_law(&self, look: &Look) -> f64 {
        const MORE: f64 = 0.1;
        let Some(town) = self.town else { return 0.0 };
        // Of the whole bill of a chore the part that all pay, whatever is sold of what it makes.
        let part = |c: &Chore| if c.paid > 0.0 { (c.cost * c.paid / crate::chores::price_of(look, town, c).max(1e-9)).clamp(0.0, 1.0) } else { 0.0 };
        let parts: Vec<f64> = self.chores.iter().map(part).collect();
        // So much of something goes to the law's chores, of all that is wanted of it.
        let of = |each: &dyn Fn(&Chore) -> f64| {
            let (all, law) = self.chores.iter().zip(&parts).fold((0.0, 0.0), |(all, law), (c, part)| { let n = each(c); (all + n, law + n * part) });
            if all > 0.0 { law / all } else { 0.0 }
        };
        let mut owes = 0.0;
        for h in &self.hands {
            let law = of(&|c| c.hands.iter().filter(|x| x.0 == h.trade).map(|x| x.1).sum());
            if law <= 0.0 { continue; }
            let paid = self.posts.a_day_of(h.trade);
            let free = (h.hours - self.hired(h.trade)).clamp(0.0, h.hours * MORE) * usual_wage(look, town, h.trade);
            owes += (paid + free) * law * cost::WORK_DAYS;
        }
        for g in &self.goods {
            let law = of(&|c| c.goods.iter().filter(|x| x.0 == g.good).map(|x| x.1).sum());
            if law > 0.0 { owes += self.spent.of(Why::Bought(look.facts.find.good_ware[g.good])) * law; }
        }
        owes
    }
    pub fn share_of(&self, what: Doing) -> f64 { self.chores.iter().find(|c| c.what == what).map_or(0.0, |c| c.share as f64) }

    /// How much of a service stands, in sizes of its build, and how much of that is at work.
    pub fn has(&self, service: usize) -> f64 { self.places.iter().filter(|p| p.service as usize == service).map(|p| p.size).sum() }
    pub fn at_work(&self, service: usize) -> f64 {
        self.places.iter().filter(|p| p.service as usize == service).map(|p| p.size * self.share_of(Doing::Place(p.site))).sum()
    }

    /// Pounds a year that go to the menders for what it owns: by the bill of each house, or
    /// by what they really took, if that is more.
    pub fn mending(&self, look: &Look) -> f64 {
        let by_bill: f64 = self.places.iter().map(|p| p.upkeep).sum();
        let took = look.facts.good(crate::services::REPAIR).map_or(0.0, |g| self.spent.of(Why::Bought(look.facts.find.good_ware[g])));
        by_bill.max(took)
    }

    /// The part of that which is for houses that the law asked for: whoever ordered a school pays for its roof as well as for its
    /// teacher. A town that had to find it had eight schools, menders at the door and nothing left for whoever taught there.
    pub fn mending_of_law(&self, look: &Look, force: &crate::laws::InForce) -> f64 {
        let by_bill: f64 = self.places.iter().map(|p| p.upkeep).sum();
        let of_law: f64 = self.places.iter().map(|p| p.upkeep * crate::services::SERVICES[p.service as usize].paid(force)).sum();
        if by_bill > 0.0 { self.mending(look) * of_law / by_bill } else { 0.0 }
    }

    /// Houses that were pulled down, by the player or because they were never mended.
    pub fn forget_ruins(&mut self, look: &Look) { self.places.retain(|p| look.land.sites.get(p.site).is_some_and(|s| s.gone.is_none())); }

    /// A project of which nobody has heard for two months, and that is on no list any more,
    /// is not waited for.
    pub fn forget_lost(&mut self, look: &Look) {
        let Some((_, since)) = &self.rising else { return };
        if look.day - *since < 60 { return; }
        if !look.board.projects_alive().any(|(_, p)| p.for_whom == self.who) { self.rising = None; }
    }

    pub fn fade(&mut self) {
        self.took.fade();
        self.spent.fade();
        self.asks *= 1.0 - 1.0 / rate::YEAR;
        // The last month, gliding.
        self.sold.iter_mut().for_each(|s| s.1 *= 1.0 - 12.0 / rate::YEAR);
    }
}
