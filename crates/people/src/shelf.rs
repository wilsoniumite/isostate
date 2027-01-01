//! The town's shops as its households see them: what each good costs for a unit of the
//! want it serves, how surely it can be had, and what a further unit of each want costs.
//!
//! Many goods serve one want, and each is bought on a market day of its own. So that every
//! market can be asked by itself, the town adds up once what all its groups would
//! otherwise add up again and again:
//!
//! * a good **pulls** by its price for one unit of the want, `unit ^ -swaps`. Its share of
//!   the units is its pull beside the pull of everything else on sale. Units add up as
//!   they are, so nobody grows fat on variety;
//! * the least a body needs is looked for in its cheapest form, so there the pull counts
//!   three times over (its cube);
//! * what is not for sale pulls nothing. The coin goes to what can be had, or stays;
//! * what is scarce fills only as much of a want as can be had of it ([`fill`]). Nobody asks
//!   for more of it than all they need, and what does not come of it they look for in the
//!   next cheapest. Otherwise people would wait for cheap potatoes, of which there is one
//!   sack for twenty, and starve beside the flour.
//!
//! * some things can give only a part of a want, however cheap they are: shoes are no coat, and
//!   nobody dines on sugar (`at_most` in the facts). What is only spread, fried or stirred in goes with
//!   something: of all that somebody eats no more than a part can come of it ([`most_of`]);
//! * much of what is bought serves another want along the way. Bacon is bought because it is
//!   liked, and it fills as well, so there is less bread to buy ([`Shelf::along`]).
//!
//! What a single group adds is only how much of the want it can afford ([`crate::purse`])
//! and which of the goods it has no stove or wire for.
//!
//! # A thing and what it runs on
//!
//! A lamp is nothing without current, nor current without a lamp. To a home the two are one
//! whole, with one worth: what the same light would cost another way. From that follow the two
//! things that make halves find each other:
//!
//! * **before there are any**, the town says what its homes would give for the whole and how many
//!   of them ([`Shelf::wish`]). It stands on the board, and whoever thinks of making one half
//!   reads there what is left for it when the other half is paid;
//! * **once they are there**, nobody pays more for what a thing runs on than the thing is worth
//!   ([`Shelf::bears`]): a home gives up its telephone when the line costs more than the news.

use crate::given::*;
use crate::group::{Group, WantNow};
use crate::kit::{Gate, HomeGood, Kit};
use crate::purse::units;
use crate::town::Ctx;
use base::*;
use board::{Look, WISH_STEPS, WishLine, WishStep};
use facts::Ware;
use serde::{Deserialize, Serialize};

/// A household comes for something once in so many weeks that takes so large a part of its purse.
pub(crate) fn every(givens: &Givens, part: f64) -> f64 {
    let trips = givens.get(&TRIPS);
    if part * trips * SELDOM > 1.0 { (1.0 / (trips * part)).round().max(1.0) } else { SELDOM }
}

/// Below this part of what a home spends until the next trip nobody asks what one piece of something costs.
const SMALL_CHANGE: f64 = 0.005;
/// Prices for which a buyer works out what it would take, beside the last price seen. Each
/// stands to the next as the root of two, about.
pub(crate) const RUNGS: [f64; 4] = [1.97, 1.39, 0.98, 0.69];
/// A bid is a stair, and a want is a slope. The amount worked out for a rung holds from half
/// way to the rung below up to half way to the one above, so it is written down at that
/// price: the rung times the fourth root of two.
pub(crate) const UP_TO: f64 = 1.19;
/// The same for what is needed ([`HomeGood::needed`]) where more go without it than get it. Whoever has asked
/// in vain says how far he would go, and what he can give is known better than what it will cost: each of
/// these stands to the next as two.
const IN_VAIN: [f64; 4] = [8.0, 4.0, 2.0, 1.0];

/// One good on the town's shelves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Offer {
    /// Pounds a measure when it was last for sale. Nought: never. Of what is needed for something they have, or
    /// for a child ([`HomeGood::needed`]), and what nobody sells: what it would cost here.
    pub price: f64,
    /// What a measure of it costs beside that to have it brought to a village, as often as it
    /// has to come from town; and the same over everybody who buys here.
    pub far: f64,
    pub haul: f64,
    /// Pounds for a unit of its main want, with what it uses up and what it wears.
    pub unit: f64,
    pub pull: f64,
    /// The share of those who asked for it that got it. Nought: not for sale.
    pub sure: f64,
    /// Pounds a year that a usual home here would save on fuel or light if it had this.
    pub gain: f64,
    pub since: Option<Day>,
    pub last: Option<Day>,
    /// The part of its want for which it is asked, where it is wanted as people like it.
    pub asked: f64,
    /// A household comes for it once in so many weeks.
    pub every: u8,
    /// Which of the wants it serves it is bought for here, by place in `HomeGood::serves`.
    pub main: u8,
    /// How strongly it pulls at somebody who asks of it only that it fills him, whatever it is bought for
    /// otherwise: the cube of its pull, as for the cheapest form of a want. Nought for what is no food.
    pub fills: f64,
}

/// Of what is bought for one want, how many units of another each unit of it brings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Along { pub with: u8, pub of: u8, pub liked: f32, pub plain: f32 }

/// How a want is filled from all that is for sale.
#[derive(Clone, Copy, Debug, Default)]
struct Filled {
    /// The part of the want that is left when everything scarce has been asked for whole, and
    /// the pull of the rest among which it is shared.
    left: f64,
    pool: f64,
    /// Units that come for each unit wanted, and what they cost.
    units: f64,
    cost: f64,
}

/// One good among those that fill a want: its pull, the share of those who ask for it that get it,
/// pounds for a unit, and the most of the want that can come of it.
type One = (f64, f64, f64, f64);

/// Fills one unit of a want from a list of goods. Whatever pulls so strongly that one would ask for
/// more of it than can come of it is asked for as far as that goes, and gives as much as comes.
fn fill(list: &mut [One]) -> Filled {
    let strong = |g: &One| g.0 / g.3.max(1e-9);
    list.sort_by(|a, b| strong(b).total_cmp(&strong(a)).then(a.2.total_cmp(&b.2)));
    let mut out = Filled { left: 1.0, pool: list.iter().map(|g| g.0 * g.1).sum(), ..Filled::default() };
    let mut whole = 0;
    for (pull, sure, unit, most) in list.iter() {
        if out.left <= 0.0 || out.left * pull <= out.pool * most { break; }
        let comes = (sure * most).min(out.left);
        out.left -= comes;
        out.units += comes;
        out.cost += comes * unit;
        whole += 1;
        // Added up afresh: what is left may be smaller by far than what was taken off.
        out.pool = list[whole..].iter().map(|g| g.0 * g.1).sum();
    }
    if out.pool > 0.0 && out.left > 0.0 {
        for (pull, sure, unit, _) in &list[whole..] {
            let comes = out.left * pull * sure / out.pool;
            out.units += comes;
            out.cost += comes * unit;
        }
    }
    out
}

/// Which part of a want each of some goods gives, where all of them can be had: by its pull and the
/// most that can come of it. Whoever writes a bill again and again asks it with the same pulls each time.
#[derive(Clone, Debug)]
pub(crate) struct Shares {
    pulls: Vec<f64>,
    /// Those of them that pull at all, the one first that is asked for beyond what can come of it before the others are. As they stood when it was asked last, so there is hardly
    /// anything to put in order.
    order: Vec<(f64, usize)>,
    pools: Vec<f64>,
    parts: Vec<f64>,
}

impl Shares {
    pub fn of(pulls: Vec<f64>) -> Shares {
        let order = (0..pulls.len()).filter(|n| pulls[*n] > 0.0).map(|n| (0.0, n)).collect();
        Shares { order, pools: Vec::new(), parts: vec![0.0; pulls.len()], pulls }
    }

    pub fn parts(&self) -> &[f64] { &self.parts }

    /// With so much at the most of each.
    pub fn share(&mut self, mosts: &[f64]) {
        let (pulls, order, pools) = (&self.pulls, &mut self.order, &mut self.pools);
        for o in order.iter_mut() { o.0 = pulls[o.1] / mosts[o.1].max(1e-9); }
        order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        // How strongly each pulls with all that stand behind it. Each of these sums is added up by itself, the first of them first.
        pools.clear();
        for o in order.iter() {
            pools.push(0.0);
            for pool in pools.iter_mut() { *pool += pulls[o.1]; }
        }
        self.parts.fill(0.0);
        let mut left = 1.0f64;
        for (&(_, n), pool) in order.iter().zip(pools) {
            if left <= 0.0 { break; }
            self.parts[n] = (left * pulls[n] / pool.max(f64::MIN_POSITIVE)).min(mosts[n]);
            left = (left - self.parts[n]).max(0.0);
        }
    }
}

/// The most of a want that can come of each of some goods, given by their place and how strongly each pulls. `eats` are units of
/// food that are eaten in all, whatever they come from, for each unit of this want.
///
/// Oil and sugar cost no more than bread that fills as well, as they did in England about 1900, and are liked beside. Held only
/// against the rest of a good table each could be a quarter or a third of that, and all that a country ate was half
/// oil and sugar. But oil goes into a pan with something in it.
pub(crate) fn most_of(kit: &Kit, w: usize, goods: &[(usize, f64)], eats: f64) -> Vec<f64> {
    // Units of food in a unit of this want.
    let fills = |h: usize| { let of = |want: Option<usize>| kit.goods[h].serves.iter().find(|s| Some(s.0) == want).map_or(0.0, |s| s.1); of(kit.food) / of(Some(w)).max(1e-9) };
    let alike = |kind: u8| goods.iter().filter(|g| kit.goods[g.0].stirred.is_some_and(|s| s.0 == kind)).map(|g| g.1 * fills(g.0)).sum::<f64>();
    let one = |&(h, pull): &(usize, f64)| {
        let k = &kit.goods[h];
        match k.stirred { Some((kind, most)) if pull > 0.0 => k.at_most.min(most * eats * pull / alike(kind).max(1e-12)), _ => k.at_most }
    };
    goods.iter().map(one).collect()
}

/// What comes off the fields is there at the harvest, and whoever wants it later has to have kept it. For
/// each month of the year, how many of what was laid in it takes to have one left: 1 in the month in which
/// it is reaped, next to nothing more for corn all the year, and eight for an apple in January. As much
/// dearer it is by then, or nobody would keep any (`half_spoiled_days` in the facts).
pub(crate) type Keeps = Option<[f64; 12]>;

/// For every good of a home, how it keeps from one harvest to the next in a climate. None for what is made
/// or milked all the year.
pub(crate) fn keeps(ctx: &Ctx, warmth: &[f32; 12]) -> Vec<Keeps> {
    let facts = ctx.look.facts;
    let cold = warmth.iter().copied().fold(f32::MAX, f32::min) as f64;
    let warm = warmth.iter().copied().fold(f32::MIN, f32::max) as f64;
    let grows = |c: &facts::Crop| {
        let ([a, b], [x, y]) = (c.limits.coldest_month_c, c.limits.warmest_month_c);
        c.knows.iter().all(|i| ctx.look.board.knows(TownId(0), *i)) && (a..=b).contains(&cold) && (x..=y).contains(&warm)
    };
    let one = |k: &HomeGood| {
        let of_it = facts.crops.rows().iter().filter(|c| c.gives.first().is_some_and(|g| g.0 == k.good));
        let reaped: Vec<i32> = of_it.filter(|c| grows(c)).map(|c| c.reaped.0 as i32).collect();
        if reaped.is_empty() || k.lasts > 0.0 { return None; }
        let a_day = 1.0 / (1.0 - k.spoils).max(0.01);
        // From the middle of the month of the harvest to the middle of this one.
        Some(std::array::from_fn(|m| {
            let months = reaped.iter().map(|r| (m as i32 + 1 - r).rem_euclid(12)).min().unwrap_or(0);
            maths::pow(a_day, months as f64 * rate::MONTH)
        }))
    };
    ctx.kit.goods.iter().map(one).collect()
}

/// How much less strongly something pulls over the year than at its harvest, and how much more a unit of it costs
/// on the mean of all that is had of it.
pub(crate) fn over_the_year(keeps: &[f64; 12], swaps: f64) -> (f64, f64) {
    let pulls: f64 = keeps.iter().map(|k| maths::pow(*k, -swaps)).sum();
    let costs: f64 = keeps.iter().map(|k| maths::pow(*k, 1.0 - swaps)).sum();
    (pulls / 12.0, costs / pulls)
}

/// The same for a good and the want for which it is bought, worked out once for all who ask: how many of it
/// were laid in for one that is left, month by month, how strongly it pulls then, and over the whole year.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wanes { pub takes: [f64; 12], pub pulls: [f64; 12], pub year: f64 }

/// For every good of a home on a town's shelf.
pub(crate) fn wanes(kit: &Kit, shelf: &Shelf, keeps: &[Keeps]) -> Vec<Option<Wanes>> {
    let one = |(h, k): (usize, &Keeps)| {
        let (takes, swaps) = ((*k)?, kit.wants[shelf.main(kit, h)?.0].swaps);
        Some(Wanes { takes, pulls: takes.map(|k| maths::pow(k, -swaps)), year: over_the_year(&takes, swaps).0 })
    };
    keeps.iter().enumerate().map(one).collect()
}

/// Everything that serves one want.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Aisle {
    pub pull: f64,
    pub pull_least: f64,
    /// Units that come of all that is on sale for each unit wanted, and pounds for them.
    pub units: f64,
    cost: f64,
    /// Pounds for one more unit, bought as people like it, and in its cheapest form.
    pub more: f64,
    pub least: f64,
    pub ln_more: f64,
    /// How the cold of this town and of this week changes the want, beside a cool country
    /// and beside the mean of the year.
    pub cold: f64,
    pub season: f64,
    /// Its share of what the town's households spend.
    pub part: f64,
    /// Of a want for hours: the hours in one unit of it, by what is on sale and as people take it.
    pub hours: f64,
}

impl Aisle {
    pub fn open(&self) -> bool {
        self.more > 0.0
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Shelf {
    pub offers: Vec<Offer>,
    pub aisles: Vec<Aisle>,
    /// What comes along with what is bought for one want, of another: units for a unit, where it is bought
    /// as people like it, and in its cheapest form.
    pub along: Vec<Along>,
    /// On which day of the week each ware meets here, by [`WareId`].
    pub weekday: Vec<u8>,
    /// The goods of a home that meet on each day, the most needed first.
    pub meets: [Vec<u16>; 7],
    /// Pounds for a room for a month, over all in which somebody lives; and in the streets of the town and in the lanes of its villages.
    pub rent: ByMonth<f64>,
    pub rents: [ByMonth<f64>; 2],
    /// What an hour at home is reckoned at, for corn that has to be ground there.
    pub hour: f64,
    /// Pounds a year for the least a grown person can live on here, room and all.
    pub bare: f64,
    /// What a pound is worth to somebody who has only just enough to eat: a unit of food at the
    /// least a body can live on, by its price. Nought where there is no food for sale.
    pub edge: f64,
    /// Kilometres in an hour that somebody comes who buys a seat here.
    pub seat_kmh: f64,
    /// What villagers bought of each good in about a quarter, and how much of it came out from
    /// the town. The rest was grown or made among them.
    fetched: Vec<[f32; 2]>,
    /// How much people here like each good beside others that serve the same want, by what they
    /// know of it: tobacco less, once somebody has counted its dead.
    pub liked: Vec<f32>,
    /// By place in the goods of a home: the most of its want that can come of it here ([`most_of`]). Empty until somebody has
    /// counted what people here eat.
    pub most: Vec<f32>,
}

/// One good among all that serves a want, at one price: how strongly it pulls beside the rest,
/// and what a unit of the want costs when it is there.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Among {
    pull: f64,
    /// What is left of the want beside what is scarce, and all that pulls at it.
    left: f64,
    all: f64,
    left_least: f64,
    all_least: f64,
    /// The most of the want that can come of it.
    most: f64,
    /// Pounds for a unit in the cheapest form, and the logarithm of a unit as people like it.
    pub least: f64,
    pub ln_more: f64,
}

impl Among {
    /// The share of the units of its want that this good gives, to a group for which it is `open`
    /// and which cannot use so much of the rest.
    fn share(&self, open: f64, miss: f64) -> f64 {
        let own = open * self.pull;
        if own > 0.0 { (self.left * own / (self.all * (1.0 - miss)).max(own)).min(self.most) } else { 0.0 }
    }
    fn share_least(&self, open: f64, miss: f64) -> f64 {
        let own = open * cube(self.pull);
        if own > 0.0 { (self.left_least * own / (self.all_least * (1.0 - miss)).max(own)).min(self.most) } else { 0.0 }
    }
}

/// What a household would take of one good at each of four prices. Worked out once for the
/// whole town on the good's market day.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Steps {
    pub price: [f64; 4],
    /// Pounds a year for having one measure.
    pub yearly: [f64; 4],
    pub at: [Among; 4],
    /// Whether it does anything for its want today: a lamp without current does not.
    pub serves: bool,
    /// How many still ask for something that has not been here for a while.
    pub memory: f64,
}

/// What an hour at home is reckoned at before a town has added up a week of its own. Without it corn was ground for nothing in the plan of the first day.
fn first_hour(ctx: &Ctx, town: TownId) -> f64 { crate::working::hour_as_told(ctx, town) * ctx.given(&HOME_HOUR) }

pub(crate) fn cube(x: f64) -> f64 {
    x * x * x
}

impl Shelf {
    /// Reads the prices that were made yesterday, and adds everything up again.
    pub fn refresh(&mut self, ctx: &Ctx, town: TownId, warmth: &[f32; 12]) {
        self.seat_kmh = ctx.look.board.carters.get(town).map_or(0.0, |c| c.seat_kmh as f64);
        if self.offers.len() != ctx.kit.goods.len() || self.weekday.len() != ctx.look.facts.wares.len() {
            self.begin(ctx, town);
            for h in 0..self.offers.len() {
                self.read(ctx, town, h);
            }
        } else {
            let yesterday = (ctx.day - 1).of_week() as usize;
            for n in 0..self.meets[yesterday].len() {
                let h = self.meets[yesterday][n] as usize;
                self.read(ctx, town, h);
            }
        }
        self.weather(ctx, warmth);
        self.add_up(ctx, town);
    }

    /// The shops of an old town before any market has met: whatever stands on the board can be
    /// had, and a room for a month is `rent`. `year` says how what was reaped keeps ([`keeps`]).
    pub fn at_first(&mut self, ctx: &Ctx, town: TownId, warmth: &[f32; 12], rent: ByMonth<f64>, year: &[Keeps]) {
        let kit = ctx.kit;
        self.offers = kit.goods.iter().map(|g| Offer { every: 4, main: g.first, ..Offer::default() }).collect();
        self.hour = first_hour(ctx, town);
        self.fetched = vec![[0.0; 2]; kit.goods.len()];
        self.aisles = vec![Aisle { cold: 1.0, season: 1.0, ..Aisle::default() }; kit.wants.len()];
        (self.rent, self.rents) = (rent, [rent; 2]);
        // What runs on something is judged when it is known what that costs, and what serves two
        // wants when it is known what each is worth.
        let read = |me: &mut Shelf| {
            for h in 0..me.offers.len() {
                me.read(ctx, town, h);
                // What is there in autumn only is worth so much less to whoever thinks of the whole year.
                let (Some(Some(k)), Some((w, _))) = (year.get(h), me.main(kit, h)) else { continue };
                let (less, dearer) = over_the_year(k, kit.wants[w].swaps);
                let o = &mut me.offers[h];
                (o.pull, o.unit) = (o.pull * less, o.unit * dearer);
            }
        };
        for _ in 0..4 {
            read(self);
            self.weather(ctx, warmth);
            self.add_up(ctx, town);
            for h in 0..self.offers.len() { self.bought_for(ctx, h); }
        }
        read(self);
        self.add_up(ctx, town);
    }

    fn begin(&mut self, ctx: &Ctx, town: TownId) {
        let (kit, wares) = (ctx.kit, ctx.look.facts.wares.len());
        self.offers = kit.goods.iter().map(|g| Offer { every: 4, main: g.first, ..Offer::default() }).collect();
        let part = 1.0 / kit.wants.len().max(1) as f64;
        self.hour = first_hour(ctx, town);
        self.fetched = vec![[0.0; 2]; kit.goods.len()];
        self.aisles = vec![Aisle { cold: 1.0, season: 1.0, part, ..Aisle::default() }; kit.wants.len()];
        // The market day of a ware in a town never changes, so it is looked up once.
        self.weekday = vec![0; wares];
        for ware in (0..wares).map(WareId::new) {
            for ahead in 0..7 {
                let look = Look { day: ctx.day + ahead, ..ctx.look };
                if look.meets(town, ware) {
                    self.weekday[ware.index()] = look.day.of_week() as u8;
                    break;
                }
            }
        }
        self.meets = Default::default();
        for (h, g) in kit.goods.iter().enumerate() {
            self.meets[self.weekday[g.ware.index()] as usize].push(h as u16);
        }
        let order = |h: &u16| (kit.goods[*h as usize].serves.iter().map(|(w, _)| kit.wants[*w].order).min().unwrap_or(u32::MAX), *h);
        for day in &mut self.meets {
            day.sort_by_key(order);
        }
    }

    pub fn meets_today(&self, ctx: &Ctx, ware: WareId) -> bool {
        self.weekday.get(ware.index()).is_some_and(|d| *d as i32 == ctx.day.of_week())
    }

    /// So much was bought by villagers, and so much of that has to be brought from town.
    pub fn bought(&mut self, h: usize, all: f64, from_town: f64) {
        if let Some(f) = self.fetched.get_mut(h) { *f = [f[0] + all as f32, f[1] + from_town as f32]; }
    }

    fn read(&mut self, ctx: &Ctx, town: TownId, h: usize) {
        // Whatever comes out from the town costs the carriage there, and what grows round the
        // village does not.
        let board = ctx.look.board;
        let [all, from_town] = self.fetched[h];
        let share = if all > 0.0 { (from_town / all).min(1.0) as f64 } else { 0.0 };
        let villagers = board.towns.get(town).map_or(0.0, |t| t.country as f64 / t.everybody().max(1) as f64);
        self.offers[h].far = ctx.kit.goods[h].tonnes * share * board.carters.get(town).map_or(0.0, |c| c.tonne as f64);
        self.offers[h].haul = self.offers[h].far * villagers;
        self.fetched[h] = self.fetched[h].map(|x| x * (1.0 - 7.0 / 91.0));
        let line = &ctx.look.board.wares[(town, ctx.kit.goods[h].ware)];
        // A source that nobody needed last week is as good as a price: somebody can buy there.
        let seen = line.price.or(line.next).filter(|p| p.0 > 0);
        let o = &mut self.offers[h];
        match seen {
            Some(p) => {
                o.price = p.to_f64();
                o.since = o.since.or(Some(ctx.day));
                o.last = Some(ctx.day);
                o.sure = if line.sold.is_some() { cost::part_had(line) } else { 1.0 };
            }
            None => {
                o.sure = 0.0;
                if ctx.kit.goods[h].needed && let Some(p) = would_cost(ctx, town, ctx.kit.goods[h].good) { o.price = p; }
            }
        }
        if ctx.kit.goods[h].seat && self.further(ctx.given(&cost::WALKS_KMH)) <= 0.0 { self.offers[h].sure = 0.0; }
        self.judge(ctx, h);
    }

    /// What a unit of its want costs from this good, and how strongly it pulls by that.
    fn judge(&mut self, ctx: &Ctx, h: usize) {
        let mut o = self.offers[h];
        if o.price > 0.0
            && let Some((w, _)) = self.main(ctx.kit, h)
        {
            match self.unit(ctx, h, o.price + o.haul) {
                Some(unit) => {
                    o.unit = unit;
                    o.pull = self.pull(ctx, w, unit) * self.liking(ctx, &o, ctx.kit.goods[h].novelty) * self.liked.get(h).map_or(1.0, |n| *n as f64);
                }
                // What it runs on cannot be had here, so it is only a thing to look at.
                None => o.sure = 0.0,
            }
            o.fills = self.fills(ctx, h, o.price + o.haul).map_or(0.0, |f| f.1);
        }
        self.offers[h] = o;
    }

    /// The most of its want that can come of a good here.
    fn most(&self, kit: &Kit, h: usize) -> f64 { self.most.get(h).map_or(kit.goods[h].at_most, |m| f64::from(*m)) }

    /// The want a good is bought for here, and how many units one measure gives of it.
    pub fn main(&self, kit: &Kit, h: usize) -> Option<(usize, f64)> {
        kit.goods[h].serves.get(self.offers[h].main as usize).map(|(w, n)| (*w, n * self.beyond_walking(kit, h)))
    }

    /// Of each kilometre in a seat, how much further it leads than one's feet would have in the same time.
    fn further(&self, walks: f64) -> f64 { if self.seat_kmh > 0.0 { (1.0 - walks / self.seat_kmh).max(0.0) } else { 0.0 } }

    /// By how much what a measure of a good gives is less than what stands in the facts. A seat bought
    /// here is as good as it is fast; for all else that is reckoned already.
    pub fn beyond_walking(&self, kit: &Kit, h: usize) -> f64 { if kit.goods[h].seat { self.further(kit.walks) } else { 1.0 } }

    fn pull(&self, ctx: &Ctx, want: usize, unit: f64) -> f64 {
        maths::pow(unit.max(1e-9), -ctx.kit.wants[want].swaps)
    }

    /// Pounds for a unit of food in this good, if it were bought to fill somebody and for nothing else, and how
    /// strongly it pulls by that ([`Offer::fills`]).
    fn fills(&self, ctx: &Ctx, h: usize, price: f64) -> Option<(f64, f64)> {
        let (food, k) = (ctx.kit.food?, &ctx.kit.goods[h]);
        let much = k.serves.iter().find(|s| s.0 == food).filter(|_| k.lasts <= 0.0)?.1;
        let unit = self.yearly(ctx, h, price)? / much;
        Some((unit, cube(self.pull(ctx, food, unit))))
    }

    /// Measures a year of a good that is bought for something else, at a price, for somebody who has less
    /// than keeps him alive and lacks so many units of food a year. He does not ask what a thing is
    /// liked for. Of all that is for sale he takes what fills him for the least coin, for as much as he has for it.
    pub fn to_fill(&self, ctx: &Ctx, h: usize, price: f64, lacks: f64, coin: Option<f64>) -> f64 {
        let Some((unit, pull)) = self.fills(ctx, h, price) else { return 0.0 };
        if Some(self.offers[h].main) == ctx.kit.goods[h].serves.iter().position(|s| Some(s.0) == ctx.kit.food).map(|n| n as u8) { return 0.0; }
        let others: f64 = self.offers.iter().enumerate().filter(|o| o.0 != h).map(|(_, o)| o.fills * o.sure).sum();
        let part = (pull / (pull + others).max(f64::MIN_POSITIVE)).min(ctx.kit.goods[h].at_most);
        let units = coin.map_or(lacks, |c| lacks.min(c / unit.max(1e-12))) * part;
        units * unit / self.yearly(ctx, h, price).unwrap_or(f64::INFINITY).max(1e-12)
    }

    /// A small liking for finished things while they are new in a town (design page 9).
    fn liking(&self, ctx: &Ctx, o: &Offer, novelty: bool) -> f64 {
        match o.since {
            Some(since) if novelty => {
                let left = 1.0 - ctx.day.years_since(since) / ctx.given(&NEW_YEARS);
                1.0 + ctx.given(&NEW_LIKING) * left.max(0.0)
            }
            _ => 1.0,
        }
    }

    /// Pounds a year for having one measure: its wear and the wait for what was paid, or
    /// its price if it is used up, and everything it uses. None where something it uses is
    /// not for sale.
    fn yearly(&self, ctx: &Ctx, h: usize, price: f64) -> Option<f64> {
        let g = &ctx.kit.goods[h];
        let mut sum = if g.lasts > 0.0 { price * (1.0 / g.lasts + ctx.given(&cost::WAITING)) } else { price + g.by_hand * self.hour };
        for &(slot, much) in &g.uses {
            let o = &self.offers[ctx.kit.slots[slot as usize] as usize];
            if o.sure <= 0.0 {
                return None;
            }
            sum += (o.price + o.haul) * much;
        }
        Some(sum)
    }

    /// Pounds for one unit of the main want. What gives several things at once (a radio:
    /// news and music) bears its cost for each by what each is worth here.
    fn unit(&self, ctx: &Ctx, h: usize, price: f64) -> Option<f64> {
        let (w, much) = self.main(ctx.kit, h)?;
        let yearly = self.yearly(ctx, h, price)?;
        let own = self.aisles[w].more;
        if own <= 0.0 {
            return Some(yearly / much);
        }
        let all: f64 = ctx.kit.goods[h].serves.iter().filter(|s| Some(s.0) != ctx.kit.room).map(|&(b, n)| n * self.aisles[b].more).sum::<f64>() * self.beyond_walking(ctx.kit, h);
        // Where bacon fills for less than bread does, its taste is had for next to nothing, and not for
        // nothing: people would eat it alone.
        (all > 0.0).then(|| yearly * (own / all).max(ctx.given(&NEXT_TO_NOTHING) / much))
    }

    /// The cold of this week in this town, beside a cool country's year.
    fn weather(&mut self, ctx: &Ctx, warmth: &[f32; 12]) {
        let (below, usual) = (ctx.given(&WARM_FROM), ctx.given(&USUAL_COLD));
        let cold = |m: usize| (below - warmth[m] as f64).max(0.0) / usual;
        let year = (0..12).map(cold).sum::<f64>() / 12.0;
        let (m, t) = ctx.month;
        let now = maths::lerp(cold(m), cold((m + 1) % 12), t);
        for (aisle, want) in self.aisles.iter_mut().zip(&ctx.kit.wants).filter(|(_, want)| want.hours <= 0.0) {
            let b = want.by_cold;
            aisle.cold = (1.0 - b) + b * year;
            aisle.season = if aisle.cold > 0.0 { ((1.0 - b) + b * now) / aisle.cold } else { 1.0 };
        }
    }

    /// Is a good for sale here, and bought for this want?
    fn on_sale(&self, kit: &Kit, h: usize, want: usize) -> bool {
        let o = &self.offers[h];
        o.sure > 0.0 && o.pull > 0.0 && self.main(kit, h).is_some_and(|m| m.0 == want)
    }

    fn add_up(&mut self, ctx: &Ctx, town: TownId) {
        let kit = ctx.kit;
        let (board, facts, asked) = (ctx.look.board, ctx.look.facts, crate::near::asked);
        if let Some((rent, rents)) = board.rent(facts, town, asked).zip(board.rents(facts, town, asked)) { (self.rent, self.rents) = (rent, rents); }
        self.along.clear();
        for (w, want) in kit.wants.iter().enumerate() {
            let mut sum = Aisle::default();
            let (mut liked, mut plain) = (Vec::with_capacity(want.goods.len()), Vec::with_capacity(want.goods.len()));
            for &h in &want.goods {
                let o = &self.offers[h as usize];
                if !self.on_sale(kit, h as usize, w) { continue; }
                sum.pull += o.pull * o.sure;
                sum.pull_least += cube(o.pull) * o.sure;
                let most = self.most(kit, h as usize);
                liked.push((o.pull, o.sure, o.unit, most));
                plain.push((cube(o.pull), o.sure, o.unit, most));
            }
            let (liked, plain) = (fill(&mut liked), fill(&mut plain));
            let mut along = vec![[0.0f64; 2]; kit.wants.len()];
            let mut hours = 0.0;
            for &h in &want.goods {
                if !self.on_sale(kit, h as usize, w) { continue; }
                let kmh = if kit.goods[h as usize].seat { self.seat_kmh } else { kit.goods[h as usize].kmh };
                let most = self.most(kit, h as usize);
                let o = &mut self.offers[h as usize];
                let k = &kit.goods[h as usize];
                o.asked = if liked.pool > 0.0 { (liked.left * o.pull / liked.pool).min(most) } else { most };
                let simply = if plain.pool > 0.0 { (plain.left * cube(o.pull) / plain.pool).min(most) } else { most };
                let much = k.serves[o.main as usize].1;
                for (n, &(b, gives)) in k.serves.iter().enumerate() {
                    if n != o.main as usize { along[b] = [along[b][0] + o.asked * o.sure * gives / much, along[b][1] + simply * o.sure * gives / much]; }
                }
                sum.units += o.asked * o.sure;
                sum.cost += o.asked * o.sure * o.unit;
                // A thousand kilometres beyond what one would have walked meanwhile take so long.
                if want.hours > 0.0 { hours += o.asked * o.sure * 1000.0 / (kmh - kit.walks).max(0.1); }
            }
            for (b, [likes, simply]) in along.into_iter().enumerate().filter(|a| a.1[0] > 0.0 || a.1[1] > 0.0) {
                self.along.push(Along { with: w as u8, of: b as u8, liked: (likes / sum.units.max(1e-9)) as f32, plain: (simply / plain.units.max(1e-9)) as f32 });
            }
            let a = &mut self.aisles[w];
            if want.hours > 0.0 && sum.units > 0.0 {
                // More than all of their hours nobody can give to it. How much that comes to is up to how
                // fast the things go that are to be had.
                a.hours = hours / sum.units;
                a.cold = want.hours / a.hours.max(1e-9) / want.enough;
            }
            (a.pull, a.units, a.cost, a.pull_least) = (sum.pull, sum.units, sum.cost, sum.pull_least);
            (a.more, a.least) = if Some(w) == kit.room {
                (self.rent.a_year().0, self.rent.a_year().0)
            } else if liked.units > 0.0 && plain.units > 0.0 {
                (liked.cost / liked.units, plain.cost / plain.units)
            } else {
                (0.0, 0.0)
            };
            a.ln_more = if a.more > 0.0 { maths::ln(a.more) } else { 0.0 };
        }
        self.edge = kit.food.map_or(0.0, |w| if self.aisles[w].least > 0.0 { kit.wants[w].at_least / self.aisles[w].least } else { 0.0 });
        self.bare = (0..kit.wants.len()).map(|w| self.least_costs(kit, w)).sum();
    }

    /// Would somebody with only just enough to eat still give so much for a unit of this? Nobody
    /// goes without bread for a coat, whatever a coat costs: above that price the least of a
    /// want is no need any more, and people do without, as far as they do not have plenty.
    pub fn needs(&self, kit: &Kit, want: usize, unit: f64) -> bool {
        Some(want) == kit.food || unit * self.edge <= kit.wants[want].at_least
    }

    /// Pounds a year for the least of one want for a grown person here. Of what is dearer than
    /// anybody hungry would pay, only what they would pay is counted.
    pub fn least_costs(&self, kit: &Kit, want: usize) -> f64 {
        let (a, w) = (&self.aisles[want], &kit.wants[want]);
        let unit = if self.needs(kit, want, a.least) { a.least } else { w.at_least / self.edge };
        w.least * a.cold * unit
    }

    /// The goods for which coin goes that is spent on a want here, and which part of it each takes.
    pub fn goes_on(&self, ctx: &Ctx, want: usize) -> Vec<(usize, f64)> {
        let mut out: Vec<(usize, f64)> = ctx.kit.wants[want]
            .goods
            .iter()
            .map(|h| *h as usize)
            .filter(|h| self.on_sale(ctx.kit, *h, want))
            .filter_map(|h| {
                let o = &self.offers[h];
                Some((h, o.asked * o.sure * self.yearly(ctx, h, o.price + o.haul)? / self.main(ctx.kit, h)?.1))
            })
            .collect();
        let all: f64 = out.iter().map(|x| x.1).sum();
        out.iter_mut().for_each(|x| x.1 /= all.max(1e-12));
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out
    }

    /// Lamp oil gives light and heat. It is bought for whichever would cost more to have another way,
    /// and the habit changes only when that is plain.
    ///
    /// Never for the room in it: a night at an inn is no home, and whoever is away pays his rent all the
    /// same. Where rooms were dear the inn's bed was once what people went there for, so every room that
    /// anybody rented was thought to come with a dinner, and a country meant to eat a fifth of what a
    /// body needs.
    fn bought_for(&mut self, ctx: &Ctx, h: usize) {
        let g = &ctx.kit.goods[h];
        if g.always { return; }
        // A want for which nothing is bought yet is worth what it would cost by the cheapest thing that
        // serves it, if it were bought for that alone.
        let alone = |w: usize| {
            let goods = ctx.kit.wants[w].goods.iter().map(|b| *b as usize).filter(|b| self.offers[*b].sure > 0.0);
            let each = goods.filter_map(|b| Some(self.yearly(ctx, b, self.offers[b].price + self.offers[b].haul)? / ctx.kit.goods[b].serves.iter().find(|s| s.0 == w)?.1));
            each.fold(f64::INFINITY, f64::min)
        };
        let unit = |w: usize| if self.aisles[w].open() || Some(w) == ctx.kit.room { self.aisles[w].more } else { Some(alone(w)).filter(|x| x.is_finite()).unwrap_or(0.0) };
        let worth = |n: usize| g.serves.get(n).map_or(0.0, |&(w, much)| much * unit(w));
        let now = self.offers[h].main as usize;
        if let Some(best) = (0..g.serves.len()).filter(|n| Some(g.serves[*n].0) != ctx.kit.room).max_by(|a, b| worth(*a).total_cmp(&worth(*b)).then(b.cmp(a)))
            && worth(best) > 1.5 * worth(now)
        {
            self.offers[h].main = best as u8;
            self.judge(ctx, h);
        }
    }

    /// Once a week: how often each good is worth a trip, and what a stove would save.
    /// `each_home` holds the units of every want that a usual home here has in a year.
    pub fn weekly(&mut self, ctx: &Ctx, each_home: &[f64]) {
        let kit = ctx.kit;
        self.most = kit.goods.iter().map(|k| k.at_most as f32).collect();
        for (w, want) in kit.wants.iter().enumerate() {
            let goods: Vec<(usize, f64)> = want.goods.iter().map(|h| *h as usize).filter(|h| kit.goods[*h].stirred.is_some() && self.on_sale(kit, *h, w)).map(|h| (h, self.offers[h].pull * self.offers[h].sure)).collect();
            if goods.is_empty() || each_home[w] <= 0.0 { continue; }
            for ((h, _), most) in goods.iter().zip(most_of(kit, w, &goods, kit.food.map_or(0.0, |f| each_home[f]) / each_home[w])) { self.most[*h] = most as f32; }
        }
        for h in 0..self.offers.len() {
            let g = &kit.goods[h];
            self.bought_for(ctx, h);
            let mut every = SELDOM;
            if let Some((w, _)) = self.main(kit, h) {
                let (a, o) = (&self.aisles[w], &self.offers[h]);
                // What is not to be had today is looked for as if it were.
                let own = if o.sure > 0.0 { o.asked } else if a.pull > 0.0 { (o.pull / (a.pull + o.pull)).min(1.0) } else { 1.0 } * o.unit;
                let all = a.cost.max(own * o.sure);
                let part = if all > 0.0 { a.part * (own / all).min(1.0) } else { a.part };
                every = crate::shelf::every(ctx.look.givens, part);
            }
            // What runs a lamp or a horse, and a school, is paid for by the month.
            if g.slot.is_some() || kit.level(h).is_some() {
                every = every.min(4.0);
            }
            // The students of a town are one group or two. If they came once a month, the lectures
            // of the other weeks would be read to empty benches.
            if kit.level(h) == Some(crate::kit::STUDY) {
                every = 1.0;
            }
            if g.cure.is_some() {
                every = every.min(QUARTER);
            }
            // Food is fetched by the week, however small a part of the purse goes for it. A house that came for its milk once in
            // half a year bought it for all those weeks, drank it for one, and stood at no stall when the bread was gone.
            if g.eaten {
                every = 1.0;
            }
            self.offers[h].every = every as u8;
            self.offers[h].gain = 0.0;
        }
        for (w, want) in kit.wants.iter().enumerate() {
            let all = self.aisles[w].pull;
            if all <= 0.0 {
                continue;
            }
            let index = |pull: f64| maths::pow(pull, -1.0 / want.swaps);
            let with = index(all);
            for &h in &want.gated {
                let o = self.offers[h as usize];
                let own = o.pull * o.sure;
                if own <= 0.0 || self.main(kit, h as usize).is_none_or(|m| m.0 != w) {
                    continue;
                }
                // With nothing else to turn to, the want would cost twice as much: a guess
                // at what people give up when a want has a single source.
                let without = if all - own > all * 1e-6 { index(all - own) } else { with * 2.0 };
                for &gate in &kit.goods[h as usize].gates {
                    if let Gate::Own(opener) = kit.gates[gate as usize] {
                        self.offers[opener as usize].gain += (without - with) * each_home[w];
                    }
                }
            }
        }
    }

    /// What anybody would take of a good at four prices, before it is known who asks. None
    /// for what has never been here or has been forgotten.
    pub fn steps(&self, ctx: &Ctx, town: TownId, h: usize) -> Option<Steps> {
        let o = self.offers[h];
        if o.price <= 0.0 {
            return None;
        }
        // Nobody asks for what is made nowhere in reach. What was here a month ago is still
        // asked for, by fewer each week, so that whoever could bring it hears of it. Whoever needs it for
        // something he has, or for his child, does not forget it: he asks each time.
        let memory = match o.last { _ if o.sure > 0.0 => 1.0, Some(last) => maths::exp(-((ctx.day - last) as f64) / ctx.given(&FORGETS_DAYS)), None => 0.0 };
        if memory < 0.05 && !ctx.kit.goods[h].needed {
            return None;
        }
        let in_vain = ctx.kit.goods[h].needed && ctx.look.board.wares.row(town).get(ctx.kit.goods[h].ware.index()).is_some_and(|l| l.in_vain() > 0.5);
        Some(Steps { memory, ..self.steps_at(ctx, h, o.price + o.haul, if in_vain { IN_VAIN } else { RUNGS }) })
    }

    /// Pounds a year for having one measure that costs so much. None where what it runs on is not for sale.
    pub fn a_year_of(&self, ctx: &Ctx, h: usize, price: f64) -> Option<f64> { self.yearly(ctx, h, price) }

    /// The same round a price that is asked somewhere else, with the way in it, at so many times that price.
    pub fn steps_at(&self, ctx: &Ctx, h: usize, price: f64, rungs: [f64; 4]) -> Steps {
        let o = self.offers[h];
        let mut s = Steps { price: [0.0; 4], yearly: [0.0; 4], at: [Among::default(); 4], serves: false, memory: 1.0 };
        let main = self.main(ctx.kit, h);
        let liking = self.liking(ctx, &o, ctx.kit.goods[h].novelty);
        let others = main.map_or(Vec::new(), |(w, _)| self.beside(ctx.kit, h, w));
        for (n, rung) in rungs.into_iter().enumerate() {
            let price = price * rung;
            s.price[n] = price;
            let Some((w, _)) = main else { continue };
            let (Some(unit), Some(yearly)) = (self.unit(ctx, h, price), self.yearly(ctx, h, price)) else { continue };
            s.serves = true;
            s.yearly[n] = yearly;
            s.at[n] = self.among(ctx, w, unit, (liking, self.most(ctx.kit, h)), &others);
        }
        s
    }

    /// Everything else that is on sale for the same want.
    fn beside(&self, kit: &Kit, h: usize, w: usize) -> Vec<One> {
        let beside = kit.wants[w].goods.iter().map(|b| *b as usize).filter(|b| *b != h && self.on_sale(kit, *b, w));
        beside.map(|b| (self.offers[b].pull, self.offers[b].sure, self.offers[b].unit, self.most(kit, b))).collect()
    }

    /// A good for which a unit of its want costs so much, among the others that are on sale. `its`: how
    /// it is liked as a new thing, and the most of the want that can come of it.
    fn among(&self, ctx: &Ctx, w: usize, unit: f64, its: (f64, f64), others: &[One]) -> Among {
        let (liking, most) = its;
        let pull = self.pull(ctx, w, unit) * liking;
        // Whoever asks for it reckons with getting it.
        let filled = |by: fn(f64) -> f64| {
            let mut list: Vec<One> = others.iter().map(|g| (by(g.0), g.1, g.2, g.3)).chain(std::iter::once((by(pull), 1.0, unit, most))).collect();
            fill(&mut list)
        };
        let (liked, plain) = (filled(|p| p), filled(cube));
        // Where it is asked for whole itself nothing is left for the rest.
        let of = |f: &Filled, own: f64| if f.pool > 0.0 && f.left > 0.0 && f.left * own <= f.pool * most { (f.left, f.pool) } else { (1.0, own) };
        let ((left, all), (left_least, all_least)) = (of(&liked, pull), of(&plain, cube(pull)));
        Among {
            pull,
            left,
            all,
            left_least,
            all_least,
            most,
            least: plain.cost / plain.units.max(f64::MIN_POSITIVE),
            ln_more: maths::ln((liked.cost / liked.units.max(f64::MIN_POSITIVE)).max(1e-12)),
        }
    }

    /// Measures a year of one good that a group takes for its want where the good stands so among
    /// the others, and which share of the want that is. `open`: in how many of its homes there is
    /// the stove or the wire for it. `ln_dear` is what [`WantNow::ln_dear`] says of its want: whoever asks at four prices asks that once.
    pub fn a_year(&self, kit: &Kit, g: &Group, main: (usize, f64), among: &Among, open: f64, ln_dear: f64) -> (f64, f64) {
        let (w, gives) = main;
        let now: &WantNow = &g.sums.wants[w];
        let needed = self.needs(kit, w, among.least);
        let (least, more) = units(&kit.wants[w], now, g.habits.ln_worth, g.habits.poor, needed, among.least * now.dear.max(1.0) as f64, among.ln_more + ln_dear);
        let of_it = least * among.share_least(open, now.miss_least as f64) + more * among.share(open, now.miss as f64);
        let all = least + more;
        (of_it / gives, if all > 0.0 { (of_it / all).min(1.0) } else { 0.0 })
    }

    /// The part of a group's homes that take a thing at a price of which nobody can have less than one piece until the next trip in `every` years.
    ///
    /// By their shares alone a street of three hundred families wants forty grams of the last cabbage at ten thousand pounds a tonne, and forty
    /// grams of cabbage made the price of the town. Nobody weighs out forty grams, and nobody gives for one dish what he has for the whole table of
    /// that week. Homes differ in that, so they give it up one after another.
    pub fn takes_whole(&self, ctx: &Ctx, g: &Group, h: usize, w: usize, (price, among, ln_dear): (f64, &Among, f64), every: f64) -> f64 {
        let (kit, now) = (ctx.kit, &g.sums.wants[w]);
        let a_piece = price * kit.goods[h].piece;
        let homes = g.hearths().max(1e-6);
        // Of what costs a small part of the week's money a home takes as little or as much as it likes.
        if a_piece * homes <= f64::from(g.sums.spends) * every * SMALL_CHANGE { return 1.0; }
        let (least, more) = units(&kit.wants[w], now, g.habits.ln_worth, g.habits.poor, self.needs(kit, w, among.least), among.least * now.dear.max(1.0) as f64, among.ln_more + ln_dear);
        let on_it = (least * among.least + more * maths::exp(among.ln_more)) * every / homes;
        if a_piece > on_it { cube(on_it / a_piece) } else { 1.0 }
    }

    /// What the homes here would give for something that serves them and is not to be had, or is of
    /// no use to them here, with everything it needs: at each of a row of prices how many would
    /// have it. None for what they can have, and where nobody has a purse to think of it.
    ///
    /// It is the same sum as on a market day, for a price that nobody has asked yet. What stands
    /// for the price is the whole: the thing, its wear, and all it runs on.
    pub fn wish(&self, ctx: &Ctx, groups: &[Group], h: usize) -> Option<WishLine> {
        let kit = ctx.kit;
        let k = &kit.goods[h];
        if self.offers[h].sure > 0.0 || k.serves.is_empty() || k.seat { return None; }
        let homes: f64 = groups.iter().filter(|g| g.habits.ln_worth != 0.0).map(|g| g.hearths()).sum();
        if homes <= 0.0 { return None; }
        // What a coin is worth to a home in the middle: that sets a worth on a want for which
        // nothing is sold here at all. It is what they would give for one unit more who had half
        // of what is enough.
        let coin = groups.iter().filter(|g| g.habits.ln_worth != 0.0).map(|g| g.habits.ln_worth * g.hearths()).sum::<f64>() / homes;
        let worth = |&(w, much): &(usize, f64)| much * if self.aisles[w].open() { self.aisles[w].more } else { maths::exp(-coin - kit.wants[w].scale) };
        let all: f64 = k.serves.iter().map(worth).sum();
        let main = k.serves.iter().copied().max_by(|a, b| worth(a).total_cmp(&worth(b)).then(b.0.cmp(&a.0)))?;
        let own = worth(&main) / all.max(1e-12);
        if !(all > 0.0 && own > 0.0) { return None; }
        let liking = if k.novelty { 1.0 + ctx.given(&NEW_LIKING) } else { 1.0 };
        let others = self.beside(kit, h, main.0);
        let mut line = WishLine { good: k.good, want: WantId::new(main.0), steps: [WishStep::default(); WISH_STEPS] };
        let mut pounds = all * 4.0;
        // What of each group is the same at every price.
        let who: Vec<(&Group, f64, f64, f64)> = groups.iter().filter(|g| g.habits.ln_worth != 0.0).map(|g| (g, g.hearths(), would_open(kit, g, k), g.sums.wants[main.0].ln_dear())).collect();
        for step in &mut line.steps {
            let among = self.among(ctx, main.0, pounds * own / main.1, (liking, self.most(kit, h)), &others);
            let (mut many, mut homes) = (0.0, 0.0);
            for &(g, their, open, ln_dear) in &who {
                let (measures, share) = self.a_year(kit, g, main, &among, open, ln_dear);
                many += measures;
                homes += their * share;
            }
            *step = WishStep { pounds: pounds as f32, many: many as f32, homes: homes as f32 };
            pounds /= 2.0;
        }
        (line.steps[WISH_STEPS - 1].many > 0.0).then_some(line)
    }

    /// What a measure of something is worth to a home for the sake of a thing that runs on it: what
    /// the thing gives would cost so much another way, and everything else that it uses has to be
    /// paid out of the same. And no more than the group gives for a unit of that want at all.
    ///
    /// Another way is one that does not run on the same. By the mean of everything that serves the want a horse was worth what a coach costs, which
    /// is mostly what its horses cost: so a town that sold a hundredth of a horse in a week gave three thousand pounds for it, and thirty thousand after that.
    pub fn bears(&self, ctx: &Ctx, g: &Group, h: usize, slot: u16) -> f64 {
        let k = &ctx.kit.goods[h];
        let Some(much) = k.uses.iter().find(|u| u.0 == slot).map(|u| u.1).filter(|m| *m > 0.0) else { return 0.0 };
        let another = |w: usize| {
            let others = ctx.kit.wants[w].goods.iter().map(|b| *b as usize).filter(|b| *b != h && self.on_sale(ctx.kit, *b, w) && ctx.kit.goods[*b].uses.iter().all(|u| u.0 != slot));
            let (pull, cost) = others.map(|b| &self.offers[b]).fold((0.0, 0.0), |s, o| (s.0 + o.pull * o.sure, s.1 + o.pull * o.sure * o.unit));
            if pull > 0.0 { cost / pull } else { f64::INFINITY }
        };
        // What somebody gives for one unit more who has half of what is enough.
        let worth = |w: usize| if g.habits.ln_worth == 0.0 { f64::INFINITY } else { maths::exp(-g.habits.ln_worth - ctx.kit.wants[w].scale) };
        let gives: f64 = k.serves.iter().map(|&(w, n)| n * another(w).min(worth(w))).sum();
        let rest: f64 = k.uses.iter().filter(|u| u.0 != slot).map(|&(s, n)| n * self.offers[ctx.kit.slots[s as usize] as usize].price).sum();
        ((gives - rest) / much).max(0.0)
    }

    /// Pounds for a month of a level of school here, or what it would cost if somebody taught. None where nobody
    /// could.
    pub fn school(&self, kit: &Kit, level: usize) -> Option<f64> { kit.schools[level].and_then(|h| self.offers.get(h as usize)).map(|o| o.price).filter(|p| *p > 0.0) }

    /// The price of a good here, or None while nobody sells it.
    pub fn price(&self, h: usize) -> Option<f64> {
        let o = self.offers.get(h)?;
        (o.sure > 0.0 && o.price > 0.0).then_some(o.price)
    }
}

/// In how many homes of a group there would be a pipe or a wire if one could be had: it is led to
/// the better off first. A stove or a lamp is bought like anything else, and whoever makes the
/// fuel has its cost to count (`works::demand`).
fn would_open(kit: &Kit, g: &Group, k: &HomeGood) -> f64 {
    k.gates.iter().fold(1.0, |open, n| match kit.gates[*n as usize] {
        Gate::Joined(_) => f64::min(open, g.wealthy().max(g.habits.gates[*n as usize] as f64)),
        Gate::Own(_) => open,
    })
}

/// Half a year between two trips for what is bought least often: a round for the reckoning,
/// longer than any season of a want.
const SELDOM: f64 = 26.0;
/// And between two at the apothecary's.
const QUARTER: f64 = 13.0;

/// Pounds for a measure of something that nobody sells here now: what it has cost here, or what the work and
/// the stuff in it come to if that is more by now. None where it has never been sold and nobody could make it.
pub(crate) fn would_cost(ctx: &Ctx, town: TownId, good: GoodId) -> Option<f64> {
    let board = ctx.look.board;
    let was = board.wares[(town, ctx.look.facts.ware(Ware::Good(good)))].slow.map(Price::to_f64);
    let makes = (town.index() < board.costs.rows()).then(|| board.costs[(town, good)].cost).flatten().map(Price::to_f64);
    was.into_iter().chain(makes).filter(|p| *p > 0.0).reduce(f64::max)
}

/// The price of any good in a town, whether a home has a use for it or not. None while
/// nobody sells it.
pub(crate) fn price_of(ctx: &Ctx, town: TownId, good: GoodId) -> Option<f64> { price_on(&ctx.look, town, good) }
pub(crate) fn price_on(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let line = &look.board.wares[(town, look.facts.ware(Ware::Good(good)))];
    line.price.or(line.next).filter(|p| p.0 > 0).map(|p| p.to_f64())
}

/// The same, and where nobody had any at the last market what it has cost here at other times. A thing that is not to
/// be had today is not to be had for nothing.
pub(crate) fn costs_here(ctx: &Ctx, town: TownId, good: GoodId) -> Option<f64> {
    price_of(ctx, town, good).or_else(|| ctx.look.board.wares[(town, ctx.look.facts.ware(Ware::Good(good)))].slow.filter(|p| p.0 > 0).map(Price::to_f64))
}

/// What a group cannot use yet of what is on sale: for each want the share of the pull
/// that is lost to it, and how much dearer the rest is than for a home that has everything.
pub(crate) fn closed_to(kit: &Kit, shelf: &Shelf, open: impl Fn(&[u16]) -> f64, want: usize) -> (f64, f64, f64) {
    let a = &shelf.aisles[want];
    if a.pull <= 0.0 || kit.wants[want].gated.is_empty() {
        return (0.0, 0.0, 1.0);
    }
    let (mut lost, mut lost_least, mut lost_units, mut lost_cost) = (0.0, 0.0, 0.0, 0.0);
    for &h in &kit.wants[want].gated {
        let o = &shelf.offers[h as usize];
        if o.sure <= 0.0 || shelf.main(kit, h as usize).is_none_or(|m| m.0 != want) {
            continue;
        }
        let shut = 1.0 - open(&kit.goods[h as usize].gates);
        lost += shut * o.pull * o.sure;
        lost_least += shut * cube(o.pull) * o.sure;
        lost_units += shut * o.asked * o.sure;
        lost_cost += shut * o.asked * o.sure * o.unit;
    }
    let left = a.units - lost_units;
    let dear = if left > a.units * 1e-9 && a.more > 0.0 { ((a.cost - lost_cost).max(0.0) / left / a.more).max(1e-6) } else { 1.0 };
    ((lost / a.pull).min(1.0), (lost_least / a.pull_least).min(1.0), dear)
}
