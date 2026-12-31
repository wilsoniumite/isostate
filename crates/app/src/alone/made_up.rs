//! A made-up country in which coal, ore and a furnace pay only together, and nothing else in the world: no planet, no
//! facts. For `iso-run together`, which asks how many years go by until all three stand.
//!
//! Coal and ore are dug in the villages, a little of each and dear. Iron comes from far away. A pit that sells to those who buy coal
//! today does not pay, nor does one of ore, and a furnace that buys at such prices does not pay either: each by itself falls short by the same
//! part of its price. With all three the iron is cheaper than what comes from afar.
//!
//! Whoever founds something here reckons as in the game, with the same rules: who would buy and what a price would be
//! afterwards ([`works::Buyers`]), what a plan is worth to whoever is so patient (`cost::Hope`), how much of the coin others join with
//! ([`joins`]), what somebody hopes and has lost (`judging`). Only who they are is made up, and that a year is lived in one step. What the
//! market makes of it is reckoned too: a pit too large for its custom sells cheaply, ruins whoever founded it and goes
//! on under somebody else for as long as a run pays.

use base::*;
use judging::{Heard, Lived, On, Outcome, Temper, Tells};
use world::works::{self, Buyers, Outlet, joins};

pub(crate) const NAMES: [&str; 3] = ["coal", "ore", "iron"];
const COAL: usize = 0;
const ORE: usize = 1;
const IRON: usize = 2;
/// Tonnes of coal and of ore in a tonne of iron, and pounds to bring a tonne of each to the furnace.
const TAKES: [f64; 2] = [8.0, 3.0];
const WAY: [f64; 2] = [0.0, 0.15];
/// What a tonne costs today: from the villages, and from far away. Bar iron went for 16 to 18 pounds in 1750, and coal for some
/// shillings at the pit and ten where it was carried.
const SOLD_AT: [f64; 3] = [0.9, 1.2, 16.0];
/// Tonnes a year of the smallest plant that anybody would build, what it costs, and what a run in it costs for a tonne. What a
/// furnace costs beside coal and ore follows from how far it falls short.
const LEAST: [f64; 3] = [300.0, 100.0, 30.0];
const BILL: [f64; 3] = [200.0, 100.0, 900.0];
const RUN: [f64; 2] = [0.3, 0.5];
/// Tonnes of iron bought in a year.
const IRON_USED: f64 = 60.0;
/// The part of a plant that is borrowed, at what, and over how many years it is paid back.
const LOAN: (f64, f64, f64) = (0.5, 0.06, 10.0);
/// The part of its coin that a family puts into one thing (`INTO_ONE` in people).
const INTO_ONE: f64 = 0.3;
/// Years until a plant stands.
const BUILT_IN: usize = 1;
/// A family lives for so many years before its children take over.
const LIVES: f64 = 30.0;

/// What of the rules is at work, and what the country is like.
#[derive(Clone, Debug)]
pub(crate) struct Trial {
    /// Things that a founder thinks of making for himself, and how often one sees far.
    pub itself: usize,
    pub far: f64,
    /// Everybody is wrong by the same at the same time, for years on end, beside what each is wrong by alone: the spread of it.
    pub mood: f64,
    /// Of all that somebody hears, the part that is said here by those who have works of what came of them ([`judging::Outcome`]). Nought: nobody
    /// tells anybody.
    pub hears: f64,
    /// How far each of the three falls short of paying by itself, as a part of its price.
    pub short: f64,
    /// Pounds that the families have put by, all together, and how many families there are.
    pub coin: f64,
    pub families: usize,
    /// How often in a year somebody thinks of each of the three.
    pub looks: f64,
    pub years: usize,
}

impl Default for Trial {
    fn default() -> Trial { Trial { itself: 0, far: 0.0, mood: 0.0, hears: 0.0, short: 0.25, coin: 10_000.0, families: 60, looks: 1.0, years: 100 } }
}

/// What came of one life of the country.
#[derive(Clone, Debug, Default)]
pub(crate) struct Came {
    /// The first year in which one of each stood, and in which all three stood together.
    pub each: [Option<usize>; 3],
    pub all: Option<usize>,
    /// Until then or until the end: how many were founded, how many of them against the sums, how many ruined their
    /// owners, and the coin those lost.
    pub founded: u32,
    pub against: u32,
    pub ruined: u32,
    pub lost: f64,
    /// Whether all three still stand at the end, and by what people hope then, by their tempers and by what they have heard.
    pub at_the_end: bool,
    pub hopes: f64,
    /// In all the years: how many were founded and what coin was lost, the most of one kind that were founded within three years, the most and the
    /// least that anybody was brought to hope by what he heard, and how often that went from above the sums to below them or back.
    pub ever: [u32; 3],
    pub lost_ever: f64,
    pub rush: u32,
    pub heard: [f64; 2],
    pub turns: u32,
}

/// Of a plant: the coin in it, and what its founder's sums said that it would keep in a year and take, without what he hoped himself.
#[derive(Clone, Copy, Debug, Default)]
struct Promise { outlay: f64, earns: f64, takes: f64 }

struct Family { key: Key, coin: f64, temper: Temper, lived: Lived }
struct Plant { of: usize, could: f64, run: f64, opens: usize, owners: Vec<(usize, f64)>, put_in: f64, owes: f64, purse: f64, worked: f64, poor: u32, promise: Promise, from: f64 }
struct Plan { of: usize, size: f64, own: Vec<(usize, f64)>, worth: f64, back: f64, bill: f64, stock: f64, plain: f64, run: f64, makes: f64, left: f64, hopes: f64, waits: f64 }

/// The kind of thing, as the game's goods have it.
fn kind(g: usize) -> Key { key_of(["fuel", "ore", "metal"][g]) }
fn earns_of(price: f64, run: f64, sold: f64) -> f64 { (price - run) * sold }

/// What a plant costs a year for each pound of its bill: so much waiting, and wear over the years anybody reckons with.
fn a_year(givens: &Givens) -> f64 { 1.0 / maths::annuity(givens.get(&cost::WAITING), givens.get(&works::HORIZON)) }

struct Country<'c> { givens: &'c Givens, trial: &'c Trial, luck: Chance, families: Vec<Family>, plants: Vec<Plant>, price: [f64; 3], used: [f64; 3], from_afar: [f64; 3], spends: [f64; 2], beside: f64, mood: f64, year: usize, told: Vec<(Key, Outcome)>, worth: f64, heard: [f64; 3] }

pub(crate) fn live(givens: &Givens, trial: &Trial, luck: Chance) -> Came {
    let use_ = givens.get(&works::USE);
    let a_year = a_year(givens);
    // So much is spent on coal and on ore by whoever buys them today that a pit would pay if they spent so much more.
    let spends = [COAL, ORE].map(|g| (RUN[g] * LEAST[g] * use_ + BILL[g] * a_year) / (1.0 + trial.short));
    let inputs: f64 = [COAL, ORE].iter().map(|g| TAKES[*g] * (SOLD_AT[*g] + WAY[*g])).sum();
    let beside = (SOLD_AT[IRON] * (1.0 + trial.short) - inputs - BILL[IRON] * a_year / (LEAST[IRON] * use_)).max(0.0);
    let who = |n: usize| key_of("family").and(n as u64);
    let families = (0..trial.families).map(|n| {
        let own = luck.who(who(n));
        Family { key: who(n), coin: own.why("coin").around(1.0, 0.8), temper: Temper::draw(givens, own, givens.get(&cost::WAITING)), lived: Lived::default() }
    });
    let mut c = Country { givens, trial, luck, families: families.collect(), plants: Vec::new(), price: SOLD_AT, used: [spends[0] / SOLD_AT[0], spends[1] / SOLD_AT[1], IRON_USED], from_afar: [spends[0] / SOLD_AT[0], spends[1] / SOLD_AT[1], IRON_USED], spends, beside, mood: 0.0, year: 0, told: Vec::new(), worth: 0.0, heard: [0.0; 3] };
    let all: f64 = c.families.iter().map(|f| f.coin).sum();
    c.families.iter_mut().for_each(|f| f.coin *= trial.coin / all);
    let mut came = Came::default();
    let mut founded: [Vec<u32>; 3] = Default::default();
    let mut above = false;
    for year in 0..trial.years {
        c.year = year;
        c.market();
        c.earn(&mut came);
        let stands = [COAL, ORE, IRON].map(|g| c.plants.iter().any(|p| p.of == g && p.opens <= year));
        for (g, s) in stands.iter().enumerate() { if *s { came.each[g].get_or_insert(year); } }
        if stands.iter().all(|s| *s) { came.all.get_or_insert(year); }
        came.at_the_end = stands.iter().all(|s| *s);
        c.mood = 0.8 * c.mood + 0.6 * trial.mood * c.luck.why("mood").nth(year as i64).bell();
        c.listen();
        let ever = came.ever;
        c.look_about(&mut came);
        for g in 0..3 { founded[g].push(came.ever[g] - ever[g]); }
        for h in &c.heard { came.heard = [came.heard[0].max(*h), came.heard[1].min(*h)]; }
        let most = c.heard.iter().copied().fold(0.0, |a: f64, h| if h.abs() > a.abs() { h } else { a });
        if most.abs() > 0.005 && above != (most > 0.0) { above = most > 0.0; came.turns += 1; }
        c.pass_on();
    }
    came.rush = founded.iter().flat_map(|f| f.windows(3.min(f.len())).map(|w| w.iter().sum::<u32>())).max().unwrap_or(0);
    let coin: f64 = c.families.iter().map(|f| f.coin).sum();
    came.hopes = maths::exp(c.families.iter().map(|f| f.coin * maths::ln(f.temper.hopes.max(1e-9))).sum::<f64>() / coin.max(1e-9));
    came
}

impl Country<'_> {
    fn day(&self) -> Day { Day(self.year as i32 * calendar::DAYS_IN_YEAR) }
    /// What a furnace could give for a tonne of coal, or of ore, and still pay its run, with the other at its price.
    fn bears(&self, g: usize) -> f64 {
        let other = 1 - g;
        (self.price[IRON] - self.beside - TAKES[other] * (self.price[other] + WAY[other])) / TAKES[g] - WAY[g]
    }

    /// The prices at which everything is sold: each what the last source asks that is needed.
    fn market(&mut self) {
        for _ in 0..12 {
            for g in [IRON, COAL, ORE] {
                let makers: Vec<(f64, f64)> = self.plants.iter().filter(|p| p.of == g && p.opens <= self.year).map(|p| (self.asks(p), p.could)).collect();
                let furnaces: f64 = self.plants.iter().filter(|p| p.of == IRON && p.opens <= self.year).map(|p| p.could).sum();
                let wanted = |price: f64| if g == IRON { IRON_USED * SOLD_AT[IRON] / price } else { self.spends[g] / price + furnaces * TAKES[g] * (1.0 - maths::ease(0.97, 1.03, price / self.bears(g).max(1e-6))) };
                let afar = |price: f64| self.sent(g, price);
                let made = |price: f64| makers.iter().map(|(asks, most)| most * maths::ease(asks * 0.97, asks * 1.03, price)).sum::<f64>();
                let (mut lo, mut hi) = (0.01, SOLD_AT[g] * 20.0);
                for _ in 0..50 {
                    let mid = maths::sqrt(lo * hi);
                    if made(mid) + afar(mid) >= wanted(mid) { hi = mid } else { lo = mid }
                }
                // Half of the way each time, since a furnace asks what coal costs and coal who has a furnace.
                let (used, sent) = (wanted(hi), afar(hi));
                self.price[g] = maths::sqrt(self.price[g] * hi);
                (self.used[g], self.from_afar[g]) = (used, sent.min(used));
            }
        }
    }
    /// What comes from the villages, the more the dearer it is, and from far away, as much as anybody likes at its price.
    fn sent(&self, g: usize, price: f64) -> f64 {
        if g == IRON { 1.0e6 * maths::ease(SOLD_AT[IRON] * 0.99, SOLD_AT[IRON] * 1.01, price) } else { self.spends[g] / SOLD_AT[g] * maths::pow(price / SOLD_AT[g], self.givens.get(&works::OTHERS_BEND)) }
    }
    fn run_of(&self, p: &Plant) -> f64 { if p.of == IRON { self.beside + TAKES.iter().enumerate().map(|(g, n)| n * (self.price[g] + WAY[g])).sum::<f64>() } else { p.run } }
    fn asks(&self, p: &Plant) -> f64 { self.run_of(p) * 1.05 }

    /// Everybody sells what he can and pays what he owes. Who cannot has lost what he put in, and the plant goes on under
    /// somebody else; one whose runs do not pay for two years is given up.
    fn earn(&mut self, came: &mut Came) {
        let day = self.day();
        for g in [COAL, ORE, IRON] {
            // The cheapest sell first.
            let mut left = self.used[g] - self.from_afar[g];
            let mut order: Vec<usize> = (0..self.plants.len()).filter(|n| self.plants[*n].of == g && self.plants[*n].opens <= self.year).collect();
            order.sort_by(|a, b| self.run_of(&self.plants[*a]).total_cmp(&self.run_of(&self.plants[*b])).then(a.cmp(b)));
            for n in order {
                let sold = self.plants[n].could.min(left.max(0.0));
                left -= sold;
                let run = self.run_of(&self.plants[n]);
                let p = &mut self.plants[n];
                let earns = (self.price[g] - run) * sold;
                p.worked = sold / p.could.max(1e-9);
                // Its sum promised something from the day on which its buyers have come round.
                if self.year as f64 >= p.from && p.promise.takes > 0.0 {
                    let what = Outcome::of(day, p.promise.outlay, p.promise.outlay * (earns_of(self.price[g], run, sold) - p.promise.earns) / p.promise.takes);
                    let mut t = Tells::default();
                    t.began(self.givens, &self.told, 1.0);
                    t.began(self.givens, &[(kind(g), what)], 1.0);
                    self.told = t.sums();
                }
                p.poor = if earns <= 0.0 { p.poor + 1 } else { 0 };
                let due = (p.owes * LOAN.1 + p.owes / LOAN.2).min(p.owes * (1.0 + LOAN.1));
                p.purse += earns - due;
                p.owes = (p.owes - (due - p.owes * LOAN.1)).max(0.0);
                if p.purse < 0.0 {
                    came.ruined += came.all.is_none() as u32;
                    for (who, part) in std::mem::take(&mut p.owners) {
                        let lost = p.put_in * part;
                        came.lost += if came.all.is_none() { lost } else { 0.0 };
                        came.lost_ever += lost;
                        let f = &mut self.families[who];
                        f.lived.risks(self.givens, day, On::Share, 0.0, lost);
                    }
                    // The lender lets go of what it cannot bear and names somebody who goes on with it.
                    let coins: Vec<f64> = self.families.iter().map(|f| f.coin).collect();
                    p.owners = self.luck.why("who takes over").nth((self.year * 1000 + n) as i64).pick(&coins).map(|f| (f, 1.0)).into_iter().collect();
                    (p.owes, p.purse, p.put_in) = (0.0, 0.0, 0.0);
                    continue;
                }
                let out = (p.purse - run * p.could / 6.0).max(0.0);
                p.purse -= out;
                for (who, part) in &p.owners {
                    let f = &mut self.families[*who];
                    f.coin += out * part;
                    f.lived.risks(self.givens, day, On::Share, p.put_in * part, 0.0);
                }
            }
        }
        for p in self.plants.iter().filter(|p| p.poor >= 2) {
            for (who, part) in &p.owners {
                let f = &mut self.families[*who];
                f.coin += p.purse * part;
                f.lived.risks(self.givens, day, On::Share, 0.0, (p.put_in - p.purse).max(0.0) * part);
            }
            if came.all.is_none() { came.lost += (p.put_in - p.purse).max(0.0); }
            came.lost_ever += (p.put_in - p.purse).max(0.0);
        }
        self.plants.retain(|p| p.poor < 2);
    }

    /// Buyers of a thing as a founder sees them.
    fn buyers(&self, g: usize) -> Buyers {
        let made: f64 = self.used[g] - self.from_afar[g];
        let makers = self.plants.iter().filter(|p| p.of == g).map(|p| (if p.opens <= self.year { self.run_of(p) } else { 0.0 }, ByYear::of(p.could).a_month())).collect();
        Buyers::of(self.givens, vec![Outlet { town: TownId(0), price: self.price[g], way: 0.0, wants: ByYear::of(self.used[g]).a_month(), at: self.price[g], all: ByMonth::of(f64::INFINITY), makers, others: ByYear::of((self.used[g] - made).max(0.0)).a_month(), wishes: Vec::new() }])
    }

    /// The founder's sum, at a few sizes: `prospect::at_size` without a place. `own` are the pits he digs for himself, `far` says that he
    /// counts on others to dig.
    fn weigh(&self, g: usize, buyers: &Buyers, patience: f64, raise: &dyn Fn(f64) -> f64, own: &[usize], far: bool) -> Option<Plan> {
        let given = |x: &'static Given| self.givens.get(x);
        let (use_, years) = (given(&works::USE), given(&works::HORIZON));
        let earnest = |i: usize| RUN[i] + BILL[i] * a_year(self.givens) / (LEAST[i] * use_);
        let costs = |i: usize| if own.contains(&i) { RUN[i] } else if far { earnest(i).min(self.price[i]) } else { self.price[i] };
        let run = if g == IRON { self.beside + (0..2).map(|i| TAKES[i] * (costs(i) + WAY[i])).sum::<f64>() } else { RUN[g] };
        let mut best: Option<Plan> = None;
        let fit = buyers.room((run + buyers.best()) / 2.0).max(buyers.room(run) * 0.7).a_year().0 / (LEAST[g] * use_);
        let mut sizes = vec![fit.max(1.0), (fit * 0.6).max(1.0), (fit * 0.35).max(1.0), 1.0];
        sizes.dedup();
        for size in sizes {
            let grows = |bill: f64, size: f64| bill * maths::pow(size, 0.7);
            let could = LEAST[g] * size * use_;
            let (mut makes, mut left) = (could, buyers.left(ByYear::of(could).a_month()));
            if left < run * 1.02 { (makes, left) = (buyers.room(run * 1.02).a_year().0.clamp(0.0, could), run * 1.02); }
            if makes <= 0.0 { continue; }
            let pits: Vec<(usize, f64)> = own.iter().map(|i| (*i, (could * TAKES[*i] / (LEAST[*i] * use_)).max(1.0))).collect();
            let bill = grows(BILL[g], size) + pits.iter().map(|(i, s)| grows(BILL[*i], *s)).sum::<f64>();
            let stock = run * makes / rate::WEEKS_IN_YEAR * given(&works::FIRST_STOCK);
            let earns = (left - run) * makes;
            let hope = cost::Hope { a_year: ByYear::of(earns), grows: 0.0, years, wait: BUILT_IN as f64 + buyers.waits / 12.0, scrap: 0.0, patience };
            let (worth, back) = (hope.worth() - bill - stock, hope.earns_on(bill + stock));
            let pays = bill * (1.0 - LOAN.0) + stock <= raise(back);
            if worth > 0.0 && pays && best.as_ref().is_none_or(|b| worth > b.worth) { best = Some(Plan { of: g, size, own: pits, worth, back, bill, stock, plain: worth, run, makes, left, hopes: 1.0, waits: buyers.waits / 12.0 }); }
        }
        best
    }

    fn look_about(&mut self, came: &mut Came) {
        for g in [COAL, ORE, IRON] {
            let luck = self.luck.why("somebody thinks of").nth((self.year * 8 + g) as i64);
            for n in 0..luck.how_many(1000, self.trial.looks / 1000.0) {
                let luck = luck.nth(n as i64);
                let weights: Vec<f64> = self.families.iter().map(|f| maths::sqrt(f.coin.max(0.0))).collect();
                let Some(who) = luck.why("who").pick(&weights) else { continue };
                if let Some(plan) = self.thinks_of(who, g, luck) { self.found(plan, came, luck); }
            }
        }
    }

    /// Everybody hears of all that has works what came of them: as in the game, so much for every pound that those own.
    fn listen(&mut self) {
        let day = self.day();
        let worth: f64 = self.plants.iter().map(|p| p.promise.outlay).sum();
        // Of a plant that is given up its owners go on telling, and what they had was theirs before.
        self.worth = worth.max(self.worth * maths::exp(-1.0 / self.givens.get(&judging::REMEMBERS)));
        let mut t = Tells::default();
        t.began(self.givens, &self.told, self.worth);
        let mut heard = Heard::default();
        heard.hears(self.givens, day, &t.told(), self.trial.hears, true);
        self.heard = [COAL, ORE, IRON].map(|g| heard.hopes(self.givens, day, kind(g), &Lived::default(), 0.0));
    }

    fn patience(&self, f: &Family) -> f64 { judging::asks(f.temper.patience(), f.lived.loses(self.givens, self.day(), On::Share, 0.0, f.coin + f.lived.lost_in_all(self.givens, self.day()))) }

    fn thinks_of(&self, who: usize, g: usize, luck: Chance) -> Option<Plan> {
        let f = &self.families[who];
        let hopes = f.temper.hopes_of(self.givens, kind(g), self.heard[g]) * maths::exp(self.mood);
        let patience = self.patience(f);
        // What the town would put into one thing, and what it asks for that (`found::town_puts_in`).
        let all: f64 = self.families.iter().map(|f| f.coin * f.temper.bold).sum::<f64>() * INTO_ONE;
        let asks = self.families.iter().map(|f| f.coin * self.patience(f)).sum::<f64>() / self.families.iter().map(|f| f.coin).sum::<f64>().max(1e-9);
        let raise = |back: f64| all * joins(asks, back);
        let far = luck.why("sees far").happens(self.trial.far);
        let sober = self.buyers(g);
        let seen = |mut b: Buyers| {
            // For so much a furnace could buy it and still pay.
            if far && g != IRON && !self.plants.iter().any(|p| p.of == IRON) {
                let use_ = self.givens.get(&works::USE);
                let rest: f64 = self.beside + BILL[IRON] * a_year(self.givens) / (LEAST[IRON] * use_) + TAKES[1 - g] * (RUN[1 - g] + BILL[1 - g] * a_year(self.givens) / (LEAST[1 - g] * use_) + WAY[1 - g]);
                b.waits_for(TownId(0), ((self.price[IRON] - rest) / TAKES[g] - WAY[g]).min(self.price[g]), 0.0, ByYear::of(IRON_USED * TAKES[g]).a_month(), self.givens);
            }
            b.hoped(hopes)
        };
        let buyers = seen(sober.clone());
        let mut plans: Vec<Plan> = Vec::new();
        let dear: Vec<usize> = { let mut d = vec![COAL, ORE]; d.sort_by(|a, b| (TAKES[*b] * self.price[*b]).total_cmp(&(TAKES[*a] * self.price[*a]))); d };
        let most = if g == IRON { self.trial.itself.min(2) } else { 0 };
        for many in 0..=most { plans.extend(self.weigh(g, &buyers, patience, &raise, &dear[..many], far)); }
        let mut best = plans.into_iter().max_by(|a, b| a.worth.total_cmp(&b.worth))?;
        let own: Vec<usize> = best.own.iter().map(|o| o.0).collect();
        best.plain = self.weigh(g, &sober, patience, &|_| f64::INFINITY, &own, false).map_or(-best.bill, |p| p.worth);
        best.hopes = hopes;
        Some(best)
    }

    /// Whoever hears of it joins by the rule of `people::stakes`. With four fifths of what was asked for it is begun.
    fn found(&mut self, plan: Plan, came: &mut Came, luck: Chance) {
        let asked = plan.bill * (1.0 - LOAN.0) + plan.stock;
        let gives: Vec<f64> = self.families.iter().enumerate().map(|(n, f)| {
            let earns = plan.back * f.temper.hopes * maths::exp(self.mood);
            f.coin * (INTO_ONE * f.temper.bold).min(1.0) * (1.0 - self.patience(f) / earns.max(1e-9)).max(0.0) * luck.why("likes it").nth(n as i64).between(0.0, 2.0)
        }).collect();
        let all: f64 = gives.iter().sum();
        if all < asked * self.givens.get(&works::PROMISED) { return; }
        let part = (asked / all).min(1.0);
        let had = all * part;
        let owners: Vec<(usize, f64)> = gives.iter().enumerate().filter(|g| *g.1 > 0.0).map(|(n, g)| (n, g / all)).collect();
        for (n, share) in &owners { self.families[*n].coin -= had * share; }
        came.ever[plan.of] += 1;
        if came.all.is_none() {
            came.founded += 1;
            came.against += (plan.plain < 0.0) as u32;
        }
        let use_ = self.givens.get(&works::USE);
        let whole = plan.bill.max(1e-9);
        let of_pits: f64 = plan.own.iter().map(|(i, s)| BILL[*i] * maths::pow(*s, 0.7)).sum();
        let mut stands = |of: usize, could: f64, run: f64, bill: f64, purse: f64| {
            let part = bill / whole;
            // Where he digs for himself the sum is that of the furnace and the pits together, and here each keeps books of its own.
            // And what would lose by the plain sum could stand still (`works::came`).
            let takes = plan.makes * plan.left / plan.hopes;
            let promise = if of == plan.of && plan.own.is_empty() { Promise { outlay: plan.bill + plan.stock, earns: (takes - plan.run * plan.makes).max(0.0), takes } } else { Promise::default() };
            self.plants.push(Plant { of, could, run, opens: self.year + BUILT_IN, owners: owners.clone(), put_in: had * part, owes: (plan.bill - (had - plan.stock)).max(0.0) * part, purse, worked: 0.0, poor: 0, promise, from: self.year as f64 + BUILT_IN as f64 + plan.waits });
        };
        stands(plan.of, LEAST[plan.of] * plan.size * use_, plan.run, plan.bill - of_pits, plan.stock);
        for (i, size) in &plan.own { stands(*i, LEAST[*i] * size * use_, RUN[*i], BILL[*i] * maths::pow(*size, 0.7), 0.0); }
    }

    /// One family in thirty goes to its children, who have what their parents had and a temper of their own.
    fn pass_on(&mut self) {
        for n in 0..self.families.len() {
            let luck = self.luck.why("the young").nth((self.year * 1000 + n) as i64);
            if !luck.happens(1.0 / LIVES) { continue; }
            let f = &mut self.families[n];
            f.key = f.key.and(self.year as u64);
            f.temper = Temper::draw(self.givens, self.luck.who(f.key), self.givens.get(&cost::WAITING));
            f.lived = Lived::default();
        }
    }
}
