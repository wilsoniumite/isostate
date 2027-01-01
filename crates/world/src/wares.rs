//! The most read page of the board: every ware in every town.
//!
//! Each line is written once a week, on the evening of the day on which the ware meets in
//! that town. What was made, used, brought and sent away since the last time waits beside
//! the line until then. So a day touches a seventh of the lines, and no figure moves
//! between one market and the next.
//!
//! # What the figures are
//!
//! * **By the month.** A month ([`rate::MONTH`]) is four markets and a good third. Each market lets go of
//!   a week of what stood and puts its own in. The same trade every week then stands at
//!   exactly a month of it, and never hops between four weeks and five. What did not
//!   happen at all for longer than a month is nought.
//! * **The slow price** is the mean of the markets of the last three years, each weighed by
//!   what was sold there, so that a crumb at a mad price hardly moves what everybody
//!   remembers (`TREATIES.md`, 32); of as many as there were, while there are fewer. It
//!   outlasts weeks without a sale. After three years without one there is nothing left to be
//!   the mean of, and it is gone.
//! * **The going price** is the mean of the markets of the last month, each weighed by what
//!   was sold there. Where less was sold in them than is usual, or than one whole thing (one horse, a sack of corn), what is missing counts at the slow
//!   price. The last mark alone would do for whoever buys a loaf today; whoever adds up what a mill will cost
//!   goes by this one.
//! * **What it has always cost** is remembered beside what everything else cost at the time (`TREATIES.md`, *A price remembered
//!   is told in today's money*). Whoever says that wheat used to be two pounds says in the same breath that a pair of shoes was half a
//!   crown. So the line tells it in the money of today: by as much as all prices together have risen since, for as long as they are
//!   remembered. Where they stand still it is the plain mean of the years.
//! * **A new town** goes by the prices of the town that most of its land came from, the last
//!   ones and the remembered ones, until its own markets have met (`TREATIES.md`, 35).
//! * **A year ago** is what the *coming* market told fifty-two markets ago, because the line
//!   is read by those who are on their way there. What it told and not the bare price: the last crumbs of last year's cabbages went for
//!   thousands of times what they cost, and the farmers would lay out fields by that.
//! * **In store** is counted in the stores themselves once a week, for each town on a day of
//!   its own, and carried along in between by what comes in and goes out.

use crate::given::{MATTERS, RAN};
use crate::kept::Weeks;
use base::*;
use board::{Happening, Thing, WareLine, What};
use books::{Books, Why};
use facts::{Catalogue, Ware};
use first_day::{Remembers, Week};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// Markets in a year, and in three.
const YEAR: usize = 52;
const THREE_YEARS: u8 = 156;
/// Markets for which a guess of the first day is believed where nobody ever sells.
const GUESS_HOLDS: u8 = 26;
/// The prices that an old country begins with weigh in its memory like so many markets. They were
/// reckoned and never paid by anybody: with the weight of three years behind them a wrong one would be
/// held to for as long, and whoever builds would refuse clay at what it costs.
const PLANNED: u8 = 13;
/// Markets in a row without any after which a figure by the month is nought: the fifth is
/// more than a month from the last one that counted.
const QUIET: u8 = 5;
/// Figures by the month on one line.
const MONTHLY: usize = 13;

/// What came of one market in one ware, for its line.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Met {
    pub price: Option<Price>,
    /// Of that, what was asked for the wire or the pipe.
    pub toll: Price,
    pub sold: Amount,
    /// Of what was sold, what was only to lie somewhere, and what went to merchants or was sent for from another town.
    pub kept: Amount,
    pub carried: Amount,
    pub offered: Amount,
    pub next: Option<Price>,
    /// What those are told of who went without.
    pub vain: market::Told,
    /// Of what was sold, what went to those who use it themselves; and the sum of what each paid for a measure, as a logarithm, times the measures.
    pub to_use: Amount,
    pub use_ln: f64,
}

impl Met {
    /// So much goes to one who bought it at a price.
    pub fn goes(&mut self, much: Amount, price: Price, to: &market::Bid) {
        if to.is_to_keep() { self.kept += much; }
        if to.is_to_sell() { self.carried += much; }
        if to.is_to_use() { self.to_use += much; self.use_ln += much.to_f64() * maths::ln(price.to_f64().max(1e-9)); }
    }
    /// So much went to somebody in another town who had sent for it (`orders`). It leaves this one as what a merchant carries off does.
    pub fn sent(&mut self, much: Amount, price: Price) { (self.sold, self.carried, self.price) = (self.sold + much, self.carried + much, self.price.or(Some(price))); }
    /// The whole market went to people who use it at one price, as on the first day and for all that nobody can sell again.
    pub fn all_used(self) -> Met { Met { to_use: self.sold, use_ln: self.price.map_or(0.0, |p| self.sold.to_f64() * maths::ln(p.to_f64().max(1e-9))), ..self } }
}

/// What happened to goods outside the market. What was laid in or taken out by hand lies there from then on or no longer, and nobody has made or used it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flow { Made, Used, Came, Went, LaidIn, TakenOut }

impl Flow {
    /// What a run is to the goods that it takes, and to those that it gives.
    pub fn of_run(why: Why) -> [Flow; 2] { if why == Why::ByHand { [Flow::TakenOut, Flow::LaidIn] } else { [Flow::Used, Flow::Made] } }
}

/// Made, used, came and went since the ware last met, and what all of it did to the stores.
type Since = [i64; 5];

/// What is remembered of one ware in one town beside its line.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Cell {
    /// Pounds.
    slow: f32,
    /// How much was sold at the usual one of the markets that the slow price is made of. That
    /// times their number is what the memory weighs. Nought where nobody can say yet: the
    /// price was guessed, or it was brought along from another town.
    usual: f32,
    /// Markets that the slow price is made of, and markets since there last was a price.
    markets: u8,
    silent: u8,
    /// The price of all the years that anybody remembers, as its logarithm less what all prices were at the time ([`OfTown::level`]), and
    /// how many of them that is by now: each year fades.
    long: f32,
    years: f32,
    /// Pounds that were paid for it by the month, gliding like the figures on the line.
    month: f32,
    /// What those bought who use it themselves in the last month and in the last year, gliding both, and the logarithm of what they paid for it, times that.
    uses: [[f32; 2]; 2],
    /// Its price has run up and was told of, and has not come down again.
    ran: bool,
    /// Markets since each figure by the month last had something new.
    quiet: [u8; MONTHLY],
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct OfTown {
    cells: Vec<Cell>,
    since: Vec<Since>,
    /// Where in `prices` the last year of a ware stands, counted from 1; nought for one that
    /// never had a price here, which is most of them.
    year: Vec<u16>,
    prices: Weeks,
    /// Pounds that all goods sold here in a month came to, at the last count; and those that all who use goods themselves paid for them in a year.
    trade: f64,
    used: f64,
    /// How far all prices together have risen since anybody here has counted, as a logarithm: week by week as much as what each good cost its
    /// users on the mean of a year has risen, by its part of all that they spent. Nought is where it began, and only the difference between two days says anything.
    level: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Figures { towns: Vec<OfTown> }

impl Cell {
    /// One more week, or a whole life of them, at a price. Every market counts alike here, however little was sold at it: a year in which
    /// next to nothing was to be had is remembered longest of all.
    ///
    /// But where less than a whole one of it was sold (`weighs` below 1) it counts by that part: nobody tells his children what a hundredth of a horse fetched.
    ///
    /// `level` is that of all prices. A farmer in an inflation held the pounds of ten years against the wages of the week once, and gave up half of his fields
    /// while bread was at its dearest.
    fn lived(&mut self, price: Price, level: f64, years: f64, remembers: f64, weighs: f64) {
        let left = maths::exp(-years / remembers.max(0.1)) as f32;
        let (had, new) = (self.years * left, (years * weighs.min(1.0)) as f32);
        self.long = (self.long * had + (maths::ln(price.to_f64().max(1e-9)) - level) as f32 * new) / (had + new).max(1e-9);
        self.years = had + new;
    }
    /// The same in the money of today.
    fn long(&self, level: f64) -> Option<Price> { (self.years > 0.0).then(|| Price::from_f64(maths::exp(self.long as f64 + level)).max(Price(1))) }

    /// Takes one more market into the slow price. It counts for as much as was sold there, and beside a usual market of at least `least`: where
    /// nothing but crumbs is ever sold they would else be the usual, and each say all there is to say.
    fn weigh(&mut self, price: Price, m: &Met, least: f32) {
        let sold = m.sold.to_f64() as f32;
        if self.markets == 0 { self.slow = price.to_f64() as f32; }
        if self.markets > 0 && self.usual <= 0.0 {
            // What is remembered here was never sold here. It counts as if each of its
            // markets had been as large as what came to this first one, wanted or offered.
            self.usual = m.offered.max(m.sold + m.vain.short).to_f64() as f32;
        }
        self.markets = self.markets.saturating_add(1).min(THREE_YEARS);
        let markets = self.markets as f32;
        self.usual += (sold - self.usual) / markets;
        // All that has been sold, this market's part among it: never less than that part.
        let all = self.usual.max(least) * markets;
        if all > 0.0 {
            self.slow += (price.to_f64() as f32 - self.slow) * (sold / all);
        }
    }
}


impl Cell {
    /// One more market: what those pay who use it, by this market, by the month where they bought less at it than they are used to, and by the
    /// year where that was so in all of the month.
    fn used(&mut self, had: f64, ln: f64) -> Option<Price> {
        const STAYS: [f64; 2] = [1.0 - rate::WEEK / rate::MONTH, 1.0 - 1.0 / rate::WEEKS_IN_YEAR];
        for (sum, stays) in self.uses.iter_mut().zip(STAYS) {
            *sum = [sum[0] * stays as f32 + had as f32, sum[1] * stays as f32 + ln as f32];
        }
        // After three years in which nobody has bought any to use there is nothing left to be the mean of, as with the slow price. How long ago the last one came tells
        // the month beside the year: at every market without him the one lets go of so much more than the other.
        if had <= 0.0 && self.uses[0][0] as f64 <= self.uses[1][0] as f64 * maths::pow(STAYS[0] / STAYS[1], THREE_YEARS as f64) { self.uses = Default::default(); }
        let [month, year] = self.uses.map(|u| u.map(|x| x as f64));
        if year[0] <= 1e-9 { return None; }
        let a_week = year[0] / rate::WEEKS_IN_YEAR;
        let fill = |sum: [f64; 2], usual: f64, else_ln: f64| { let missing = (usual - sum[0]).max(0.0); (sum[1] + else_ln * missing) / (sum[0] + missing).max(1e-12) };
        let by_month = fill(month, a_week * rate::MONTH / rate::WEEK, year[1] / year[0]);
        Some(Price::from_f64(maths::exp(fill([had, ln], a_week, by_month))).max(Price(1)))
    }
    /// What those who use it paid for a measure on the mean of the last year, as a logarithm, and pounds that they spent on it.
    fn of_the_year(&self) -> Option<(f64, f64)> {
        let [had, ln] = self.uses[1].map(|x| x as f64);
        (had > 1e-9).then(|| (ln / had, had * maths::exp(ln / had)))
    }
    /// What those who use it buy, on the mean of the last year.
    fn usually_used(&self) -> ByMonth<Amount> { (ByYear::of(self.uses[1][0] as f64).a_month()).kept() }
    /// On the first day: so much has been bought in every week for years, at one price.
    fn has_used(&mut self, a_week: f64, price: Price) {
        let ln = maths::ln(price.to_f64().max(1e-9));
        self.uses = [rate::WEEKS_IN_MONTH, rate::WEEKS_IN_YEAR].map(|weeks| [(a_week * weeks) as f32, (a_week * weeks * ln) as f32]);
    }
}

/// A figure by the month after one more market.
fn glide(stood: &mut ByMonth<Amount>, new: i64, quiet: &mut u8) {
    let (stood, [week, month]) = (&mut stood.0, rate::WEEK_OF_MONTH);
    *quiet = if new > 0 { 0 } else { quiet.saturating_add(1) };
    // More than can be counted counts as the most that can: a merchant who values his shelf at
    // famine prices wishes for a loan of more pounds than there are numbers for.
    stood.0 = if *quiet >= QUIET { 0 } else { (stood.0 - (stood.0 as i128 * week as i128 / month as i128) as i64).saturating_add(new.max(0)) };
}

/// A price in two bytes: the power of two below it, and ten bits of what is over. Right to a
/// thousandth, and the same on every machine because nothing is rounded but by cutting off.
fn packed(price: Price) -> u16 {
    let p = price.0.max(1) as u64;
    let high = 63 - p.leading_zeros();
    let over = if high >= 10 { p >> (high - 10) } else { p << (10 - high) };
    ((high as u16 + 1) << 10) | (over & 1023) as u16
}

fn unpacked(code: u16) -> Option<Price> {
    let high = (code >> 10).checked_sub(1)? as u32;
    let whole = 1024 + (code & 1023) as u64;
    let price = if high >= 10 { whole << (high - 10) } else { whole >> (10 - high) };
    Some(Price(price as i64))
}

/// What the first day writes into this memory before any market has met.
impl Remembers for Figures {
    /// The price that everybody goes by before there was any market. It counts for as much as
    /// one market does, and is forgotten after half a year where nobody sells the thing.
    fn guess(&mut self, town: TownId, ware: WareId, price: Price) {
        let of_town = &mut self.towns[town.index()];
        let cell = &mut of_town.cells[ware.index()];
        cell.slow = price.to_f64() as f32;
        cell.markets = 1;
        (cell.long, cell.years) = ((maths::ln(price.to_f64().max(1e-9)) - of_town.level) as f32, 7.0 / calendar::DAYS_IN_YEAR as f32);
        cell.silent = THREE_YEARS - GUESS_HOLDS;
    }

    /// On the first day: what a month has looked like at this stall for as long as anybody remembers,
    /// when every market of it was like `m`. The price is remembered from a quarter of a year of them, but for whoever
    /// thinks of years: people have lived all of those that they `remember` at it.
    fn stands(&mut self, line: &mut WareLine, town: TownId, ware: WareId, m: &Week, day: Day, remember: f64) {
        let a_month = |x: Amount| ByMonth::of(Amount((x.0 as i128 * rate::WEEK_OF_MONTH[1] as i128 / rate::WEEK_OF_MONTH[0] as i128) as i64));
        (line.sold, line.unmet, line.short, line.offered) = (a_month(m.sold), a_month(m.unmet), a_month(m.short), a_month(m.offered));
        (line.price, line.slow, line.short_at, line.met) = (m.price, m.price, m.price, day);
        let Some(price) = m.price else { return };
        self.guess(town, ware, price);
        let cell = &mut self.towns[town.index()].cells[ware.index()];
        (cell.markets, cell.silent, cell.usual, cell.years) = (PLANNED, 0, m.sold.to_f64() as f32, remember as f32);
        line.long = Some(price);
        line.lately = Amount::from_f64(cell.usual as f64 * cell.markets as f64);
        cell.month = (line.sold.to_f64() * price.to_f64()).0 as f32;
        (line.going, line.told) = (line.sold.is_some().then_some(price), Some(price));
    }

    /// The same for a good: what is sold of it in a usual week, and made, used, brought and sent away.
    fn stands_good(&mut self, line: &mut WareLine, town: TownId, ware: WareId, sold: f64, [made, used, came, went]: [f64; 4], day: Day, remember: f64) {
        let Some(price) = line.price else { return };
        let a_month = |a_week: f64| ByWeek::of(a_week).a_month().kept();
        (line.sold, line.offered) = (a_month(sold), a_month(sold.max(made + came - went)));
        (line.made, line.used, line.came, line.went) = (a_month(made), a_month(used), a_month(came), a_month(went));
        line.met = day;
        self.guess(town, ware, price);
        let cell = &mut self.towns[town.index()].cells[ware.index()];
        (cell.markets, cell.silent, cell.usual, cell.years) = (PLANNED, 0, sold as f32, remember as f32);
        line.long = Some(price);
        line.lately = Amount::from_f64(cell.usual as f64 * cell.markets as f64);
        cell.month = (line.sold.to_f64() * price.to_f64()).0 as f32;
        cell.has_used(sold.min(used), price);
        (line.to_use, line.use_usual) = (a_month(sold.min(used)), a_month(sold.min(used)));
        line.use_paid = line.to_use.is_some().then_some(price);
        (line.going, line.told) = (line.sold.is_some().then_some(price), Some(price));
        // On the evening of the next market every figure lets go of a week of it.
        cell.quiet = [0; MONTHLY];
    }

    /// Nobody goes by any price for it after all: it is not to be had here.
    fn forget(&mut self, town: TownId, ware: WareId) { self.towns[town.index()].cells[ware.index()] = Default::default(); }
}

impl Figures {
    /// Rows for so many towns.
    pub fn make_room(&mut self, towns: usize, all: &Catalogue) {
        let (wares, goods) = (all.wares.len(), all.goods.len());
        self.towns.resize_with(towns.max(self.towns.len()), || OfTown {
            cells: vec![Cell::default(); wares],
            since: vec![Since::default(); goods],
            year: vec![0; wares],
            ..OfTown::default()
        });
    }

    /// A town that has just begun goes by what was paid in the one its land came from, for
    /// goods, work, rooms and ground alike, and its people remember what they paid there.
    /// What was sold, made and carried stays with the old one. Both have to have their rows.
    pub fn go_by(&mut self, lines: &mut Cross<TownId, WareId, WareLine>, new: TownId, old: TownId) {
        let row: Vec<WareLine> = lines.row(old).iter().map(|l| WareLine { price: l.price, going: l.going, told: l.told, slow: l.slow, long: l.long, year_ago: l.year_ago, met: l.met, raw: l.raw, ..WareLine::default() }).collect();
        lines.row_mut(new).copy_from_slice(&row);
        let theirs = &self.towns[old.index()];
        let ours = OfTown {
            // How large a market is here has yet to be seen.
            cells: theirs.cells.iter().map(|c| Cell { usual: 0.0, month: 0.0, uses: Default::default(), quiet: [0; MONTHLY], ..*c }).collect(),
            since: vec![Since::default(); theirs.since.len()],
            year: theirs.year.clone(),
            prices: theirs.prices.clone(),
            trade: 0.0,
            used: 0.0,
            level: theirs.level,
        };
        self.towns[new.index()] = ours;
    }

    /// Goods were made or used in a town, or came or went.
    pub fn flow(&mut self, town: TownId, good: GoodId, what: Flow, amount: i64) {
        // A town founded today has its rows from tonight.
        let Some(since) = self.towns.get_mut(town.index()).and_then(|t| t.since.get_mut(good.index())) else { return };
        let amount = amount.max(0);
        if !matches!(what, Flow::LaidIn | Flow::TakenOut) { since[what as usize] += amount; }
        since[4] += if matches!(what, Flow::Made | Flow::Came | Flow::LaidIn) { amount } else { -amount };
    }

    /// Writes the lines of the wares that met today. `met` holds them, town by town. `hand` is the least of a trade that says what it is paid (`cost::a_whole_hand`).
    #[allow(clippy::too_many_arguments)]
    pub fn evening<'m>(
        &mut self,
        lines: &mut Cross<TownId, WareId, WareLine>,
        met: &[&'m [(WareId, Met)]],
        day: Day,
        all: &Catalogue,
        givens: &Givens,
        hand: f64,
        news: &mut Vec<Happening>,
    ) {
        let (ran, matters, remember) = (givens.get(&RAN).max(1.0), givens.get(&MATTERS), givens.get(&judging::REMEMBERS));
        let rows: Vec<&mut [WareLine]> = lines.rows_apart().collect();
        let told: Vec<Vec<Happening>> = rows
            .into_par_iter()
            .zip(self.towns.par_iter_mut())
            .zip(met.par_iter())
            .enumerate()
            .map(|(town, ((row, memory), met))| {
                let mut told = Vec::new();
                for (ware, m) in met.iter() {
                    let good = match all.wares[*ware] {
                        Ware::Good(good) => Some(good),
                        _ => None,
                    };
                    let line = &mut row[ware.index()];
                    let raw = good.is_some_and(|g| all.find.raw[g]);
                    let whole = match all.wares[*ware] {
                        Ware::Good(g) => cost::a_whole_one(all, givens, g),
                        Ware::Hours(_) => hand,
                        Ware::Room(_) | Ware::Ground(_) | Ware::Loan(_) => 0.0,
                    };
                    let slow_was = memory.write(line, *ware, good, raw, m, day, remember, whole);
                    let Some(good) = good else { continue };
                    if memory.runs(line, *ware, slow_was, ran, matters) {
                        told.push(price_ran(TownId::new(town), good, line, slow_was, day));
                    }
                }
                told
            })
            .collect();
        news.extend(told.into_iter().flatten());
    }

    /// Counts what lies in the stores of some towns, and what they trade in a month.
    pub fn count(&mut self, lines: &mut Cross<TownId, WareId, WareLine>, books: &Books, today: &[bool], all: &Catalogue) {
        let mut lists: Vec<Vec<StoreId>> = vec![Vec::new(); self.towns.len()];
        for (id, store) in books.stores() {
            if !store.goods.is_empty() && today.get(store.town.index()).copied().unwrap_or(false) {
                lists[store.town.index()].push(id);
            }
        }
        let rows: Vec<&mut [WareLine]> = lines.rows_apart().collect();
        rows.into_par_iter()
            .zip(self.towns.par_iter_mut())
            .zip(lists.par_iter())
            .enumerate()
            .filter(|(town, _)| today.get(*town).copied().unwrap_or(false))
            .for_each(|(_, ((row, memory), stores))| {
                let mut there = vec![0i64; all.goods.len()];
                for id in stores {
                    for (good, amount) in &books.store(*id).goods {
                        if let Some(sum) = there.get_mut(good.index()) { *sum += amount.0; }
                    }
                }
                (memory.trade, memory.used) = (0.0, 0.0);
                for (good, amount) in there.into_iter().enumerate() {
                    let line = &mut row[all.find.good_ware[GoodId::new(good)].index()];
                    line.stored = Amount(amount);
                    memory.since[good][4] = 0;
                    memory.trade += line.sold.to_f64().0 * line.went_for().map_or(0.0, Price::to_f64);
                    memory.used += memory.cells[all.find.good_ware[GoodId::new(good)].index()].of_the_year().map_or(0.0, |y| y.1);
                }
            });
    }
}

impl OfTown {
    /// One line, on the evening of its market. `whole` is the least of it that anybody sends for (`cost::a_whole_one`, `cost::a_whole_hand`), and a usual month is taken to have
    /// sold no less. Gives back the slow price as it was before.
    #[allow(clippy::too_many_arguments)]
    fn write(&mut self, line: &mut WareLine, ware: WareId, good: Option<GoodId>, raw: bool, m: &Met, day: Day, remember: f64, whole: f64) -> Option<Price> {
        let cell = &mut self.cells[ware.index()];
        line.raw = raw;
        // Of one in a month, what is sold at each market.
        let least = whole * rate::WEEK / rate::MONTH;
        let since = good.map(|g| std::mem::take(&mut self.since[g.index()])).unwrap_or_default();
        let slow_was = line.slow;
        line.met = day;
        (line.price, line.toll) = (m.price, m.toll);
        line.next = m.next;
        (line.turned_away, line.or_sown, line.short_at) = (m.vain.offered, m.vain.or_sown, m.vain.at);
        line.stored = Amount(line.stored.0 + since[4]).at_least_none();

        let new = [m.sold.0, m.vain.unmet.0, m.vain.short.0, m.offered.0, since[0], since[1], since[2], since[3], m.kept.0, m.vain.to_keep.0, m.carried.0, m.vain.to_carry.0, m.vain.bare.0];
        let WareLine { sold, unmet, short, offered, made, used, came, went, kept, to_keep, carried, to_carry, bare, .. } = line;
        for (n, stood) in [sold, unmet, short, offered, made, used, came, went, kept, to_keep, carried, to_carry, bare].into_iter().enumerate() {
            glide(stood, new[n], &mut cell.quiet[n]);
        }

        // A price at which nobody could pay in the end is nothing to remember.
        match m.price.filter(|_| m.sold.is_some()) {
            Some(price) => {
                cell.silent = 0;
                cell.weigh(price, m, least as f32);
                cell.lived(price, self.level, rate::WEEK_IN_YEARS, remember, if least > 0.0 { m.sold.to_f64() / least } else { 1.0 });
            }
            None => {
                cell.silent = cell.silent.saturating_add(1).min(THREE_YEARS);
                if cell.silent == THREE_YEARS {
                    (cell.slow, cell.usual, cell.markets, cell.long, cell.years) = (0.0, 0.0, 0, 0.0, 0.0);
                }
            }
        }
        line.slow = (cell.markets > 0).then(|| Price::from_f64(cell.slow as f64).max(Price(1)));
        line.lately = Amount::from_f64(cell.usual as f64 * cell.markets as f64);

        // The coin of the month glides as the amounts do, and is gone when they are.
        let (sold, now) = (line.sold.to_f64().0, m.price.map_or(0.0, |p| p.to_f64() * m.sold.to_f64()));
        cell.month = if line.sold.is_some() { cell.month * (1.0 - rate::WEEK / rate::MONTH) as f32 + now as f32 } else { 0.0 };
        let was = cell.of_the_year();
        line.use_paid = if good.is_some() { cell.used(m.to_use.to_f64(), m.use_ln) } else { None };
        if let (Some(was), Some(now)) = (was, cell.of_the_year()) && self.used > 0.0 { self.level += (now.0 - was.0) * (now.1 / self.used).min(1.0); }
        line.long = cell.long(self.level);
        line.to_use = if good.is_some() { ByMonth::of(cell.uses[0][0]).kept() } else { ByMonth::NONE };
        line.use_usual = if good.is_some() { cell.usually_used() } else { ByMonth::NONE };
        line.going = line.sold.is_some().then(|| {
            let slow = line.slow.map_or(0.0, Price::to_f64);
            // Of this market's own size there was nothing to compare with the first time.
            let missing = if slow > 0.0 { (ByWeek::of((cell.usual as f64).max(least)).a_month().0 - sold).max(0.0) } else { 0.0 };
            Price::from_f64((cell.month as f64 + slow * missing) / (sold + missing)).max(Price(1))
        });
        line.told = m.price.map(|p| {
            let (now, sold) = (p.to_f64(), m.sold.to_f64());
            let missing = line.going.map_or(0.0, |_| ((cell.usual as f64).max(least) - sold).max(0.0));
            if sold + missing > 0.0 { Price::from_f64((now * sold + line.going.map_or(now, Price::to_f64) * missing) / (sold + missing)).max(Price(1)) } else { p }
        });

        let at = &mut self.year[ware.index()];
        if *at == 0 && m.price.is_some() {
            self.prices.0.resize(self.prices.0.len() + YEAR, 0);
            *at = (self.prices.0.len() / YEAR) as u16;
        }
        line.year_ago = (*at > 0).then_some((*at as usize).saturating_sub(1) * YEAR).and_then(|from| {
            let year = &mut self.prices.0[from..from + YEAR];
            let week = day.0.div_euclid(7).rem_euclid(YEAR as i32) as usize;
            year[week] = line.told.map_or(0, packed);
            unpacked(year[(week + 1) % YEAR])
        });
        slow_was
    }

    /// Has a price run away from what people are used to, for a thing that matters here? True
    /// once, and again only after it has come most of the way back.
    fn runs(&mut self, line: &WareLine, ware: WareId, slow_was: Option<Price>, ran: f64, matters: f64) -> bool {
        let cell = &mut self.cells[ware.index()];
        // Whoever has known a price for less than a year is used to nothing yet, and nothing
        // matters to a town that has not traded yet.
        let (Some(now), Some(usual)) = (line.price, slow_was.filter(|_| cell.markets as usize > YEAR && self.trade > 0.0)) else { return false };
        let times = now.to_f64() / usual.to_f64();
        if cell.ran {
            cell.ran = times > 1.0 + (ran - 1.0) / 4.0;
            return false;
        }
        cell.ran = times >= ran && line.sold.to_f64().0 * usual.to_f64() >= matters * self.trade;
        cell.ran
    }
}

fn price_ran(town: TownId, good: GoodId, line: &WareLine, usual: Option<Price>, day: Day) -> Happening {
    let (now, usual) = (line.price.unwrap_or_default(), usual.unwrap_or_default());
    let said = Said::new("world.price_ran").with(Arg::Good(good)).with(Arg::Town(town)).with(Arg::Price(now)).with(Arg::Price(usual));
    // How much was lacking is known here. Why it was lacking is for others to tell.
    // Dealers who would carry it off ask for much more of it than anybody there goes without.
    let (users, all) = (line.users_lack(), line.all_lack());
    let because = if users.is_some() { Some(Said::new("world.because.short").with(Arg::Amount(good, users.0))) } else { all.is_some().then(|| Said::new("world.because.dealers").with(Arg::Amount(good, all.0))) };
    Happening {
        day,
        what: What::PriceRan,
        of: vec![Thing::Good(good), Thing::Town(town)],
        at: None,
        said,
        because,
        // Twice the usual price is ordinary news of its kind, and four times twice that.
        weight: (now.to_f64() / usual.to_f64().max(1e-6) / 2.0) as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last tanner has given up. For three years people remember what hides were worth to him, and then nobody does; one who buys a press in every other year is remembered.
    #[test]
    fn what_nobody_uses_any_more_is_worth_nothing_to_users() {
        let mut cell = Cell::default();
        cell.has_used(20.0, Price::from_f64(3.0));
        let weeks = (0..400).take_while(|_| cell.used(0.0, 0.0).is_some()).count();
        assert!((140..=156).contains(&weeks), "{weeks}");
        assert!(cell.of_the_year().is_none() && cell.usually_used().is_none());
        let mut cell = Cell::default();
        for week in 0..500 { assert!(cell.used(if week % 104 == 0 { 1.0 } else { 0.0 }, 0.0).is_some()); }
    }

    /// What is laid into a store on the evening before the first day lies there, and nobody has made it in the week after.
    #[test]
    fn what_is_laid_in_by_hand_was_not_made() {
        let mut figures = Figures { towns: vec![OfTown { since: vec![Since::default()], ..OfTown::default() }] };
        let [_, gives] = Flow::of_run(Why::ByHand);
        figures.flow(TownId(0), GoodId(0), gives, 7);
        figures.flow(TownId(0), GoodId(0), Flow::of_run(Why::Made)[1], 2);
        assert_eq!(figures.towns[0].since[0], [2, 0, 0, 0, 9]);
    }

    /// A town that has always sold four horses a month at ten pounds, and then for two years a hundredth of one in a week at four thousand.
    #[test]
    fn a_hundredth_of_a_horse_is_no_price() {
        let mut town = OfTown { cells: vec![Cell::default()], since: vec![Since::default()], year: vec![0], ..OfTown::default() };
        let mut line = WareLine::default();
        let mut sells = |line: &mut WareLine, week: i32, sold: f64, pounds: f64| {
            let m = Met { price: Some(Price::from_f64(pounds)), sold: Amount::from_f64(sold), offered: Amount::from_f64(sold), ..Met::default() };
            town.write(line, WareId(0), None, true, &m, Day(week * 7), 15.0, 1.0);
        };
        for week in 0..52 { sells(&mut line, week, 1.0, 10.0); }
        for week in 52..156 { sells(&mut line, week, 0.01, 4000.0); }
        let all = [line.going, line.told, line.slow, line.long, line.year_ago].map(|p| p.map_or(0.0, Price::to_f64));
        assert!(all.iter().all(|p| *p > 9.0 && *p < 400.0), "after two years of crumbs people go by {all:?}");
        // And where only crumbs were ever sold, the first of them says no more than the next.
        let mut line = WareLine::default();
        let mut town = OfTown { cells: vec![Cell::default()], since: vec![Since::default()], year: vec![0], ..OfTown::default() };
        let m = |pounds: f64| Met { price: Some(Price::from_f64(pounds)), sold: Amount::from_f64(0.001), offered: Amount::from_f64(0.001), ..Met::default() };
        town.write(&mut line, WareId(0), None, true, &m(10.0), Day(0), 15.0, 1.0);
        for week in 1..26 { town.write(&mut line, WareId(0), None, true, &m(4000.0), Day(week * 7), 15.0, 1.0); }
        assert!(line.slow.is_some_and(|p| p.to_f64() < 400.0), "{:?}", line.slow);
    }
}
