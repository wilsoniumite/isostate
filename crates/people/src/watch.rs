//! Who passes from one way of living to another, and how each trade looks to whoever chooses one: for `iso-run livings`.
//! Nothing in the game reads any of it.

use crate::group::{Kind, MEN, WOMEN};
use crate::learning;
use crate::town::{Ctx, Town};
use base::*;
use board::LivesOn;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<BTreeMap<(String, String, String), u64>> = Mutex::new(BTreeMap::new());

/// From now on everything is counted, or nothing.
pub fn watch(on: bool) { ON.store(on, Ordering::Relaxed); }

/// Heads since the last time this was asked: why, how they lived, and how they live now.
pub fn watched() -> Vec<(String, String, String, u64)> {
    std::mem::take(&mut *SEEN.lock().unwrap_or_else(|e| e.into_inner())).into_iter().map(|((a, b, c), n)| (a, b, c, n)).collect()
}

/// Farmers have ground and no trade; farm hands are the others who live from the land.
pub fn living(lives: LivesOn, trade: Option<TradeId>) -> String {
    match (lives, trade) {
        (LivesOn::Land, None) => "farmers".to_string(),
        (LivesOn::Land, Some(_)) => "farmhands".to_string(),
        (l, _) => format!("{l:?}").to_lowercase(),
    }
}

pub(crate) fn passes(why: &str, from: Kind, to: Kind, heads: u32) {
    if !on() || heads == 0 { return; }
    let key = (why.to_string(), living(from.lives, from.trade), living(to.lives, to.trade));
    *SEEN.lock().unwrap_or_else(|e| e.into_inner()).entry(key).or_default() += heads as u64;
}

/// How a trade looks in a town.
#[derive(Clone, Debug)]
pub struct TradeSeen {
    pub trade: TradeId,
    /// Pounds an hour that it pays for hire, and at a bench of one's own.
    pub hour: f64,
    pub bench: f64,
    /// Hours a day: with a place, of them for hire, those of all who know it, of those who learn it, and those that are lacking.
    pub jobs: f64,
    pub hired: f64,
    pub hands: f64,
    pub learners: f64,
    pub short: f64,
    pub place: f64,
    /// Pounds a year of a man, of a woman and of a couple.
    pub pay: [f64; 2],
    pub couple: f64,
    /// Of a hundred children of farmers who take up a trade today, and of a hundred of those who live by a trade.
    pub draws: [f64; 2],
}

pub(crate) fn trades(ctx: &Ctx, town: &Town) -> Vec<TradeSeen> {
    let mut draws = vec![[0.0f64; 2]; ctx.kit.trades.len()];
    for (n, land) in [true, false].into_iter().enumerate() {
        let (mut all, mut sum) = (0.0, vec![0.0; draws.len()]);
        for g in town.groups.iter().filter(|g| if land { g.kind.lives == LivesOn::Land } else { matches!(g.kind.lives, LivesOn::Shopwork | LivesOn::Office) }) {
            let kids: f64 = g.kids.iter().filter(|k| (10.0..15.0).contains(&ctx.age(k.born))).map(|k| (k.n[0] + k.n[1]) as f64).sum();
            if kids <= 0.0 { continue; }
            let d = learning::draws_of(ctx, town, g);
            let whole: f64 = d.iter().sum::<f64>().max(1e-12);
            all += kids;
            for (s, d) in sum.iter_mut().zip(&d) { *s += kids * d / whole; }
        }
        for (d, s) in draws.iter_mut().zip(&sum) { d[n] = 100.0 * s / f64::max(all, 1e-9); }
    }
    town.trades.iter().enumerate().map(|(t, n)| TradeSeen {
        trade: TradeId::new(t),
        hour: n.hour,
        bench: n.bench,
        jobs: n.jobs,
        hired: n.hired,
        hands: n.hands,
        learners: n.learners,
        short: n.short,
        place: n.place,
        pay: [n.pay[MEN], n.pay[WOMEN]],
        couple: learning::couple(ctx, town, t),
        draws: draws[t],
    }).collect()
}

/// Sums over heads: what somebody reckoned with who made up his mind, by what decided it.
static WHYS: Mutex<BTreeMap<String, Vec<f64>>> = Mutex::new(BTreeMap::new());

/// Is anybody counting?
pub(crate) fn on() -> bool { ON.load(Ordering::Relaxed) }

pub(crate) fn why(name: &str, heads: f64, figures: &[f64]) {
    if !on() || heads <= 0.0 { return; }
    let mut all = WHYS.lock().unwrap_or_else(|e| e.into_inner());
    let row = all.entry(name.to_string()).or_insert_with(|| vec![0.0; figures.len() + 1]);
    row[0] += heads;
    for (a, x) in row[1..].iter_mut().zip(figures) { *a += heads * x; }
}

/// Heads, and the mean of each figure over them, since the last time this was asked.
pub fn whys() -> Vec<(String, Vec<f64>)> {
    std::mem::take(&mut *WHYS.lock().unwrap_or_else(|e| e.into_inner())).into_iter().map(|(k, mut v)| { let n = v[0].max(1e-9); v[1..].iter_mut().for_each(|x| *x /= n); (k, v) }).collect()
}

/// What the homes of farmers near to an age really have in a year in a town, for each pair of grown people, less what they pay for ground.
pub(crate) fn farmers_have(ctx: &Ctx, town: TownId, born: i16) -> Option<f64> {
    let (mut sum, mut pairs) = (0.0, 0.0);
    for (id, g) in ctx.look.board.groups_in(town).filter(|(_, g)| g.lives_on == LivesOn::Land && g.trade.is_none() && (g.born - born).abs() <= 10) {
        let heads = (g.women + g.men + g.children) as f64;
        let pays: f64 = ctx.look.books.owes(Party::Group(id)).into_iter().map(|d| ctx.look.books.deal(d)).filter(|d| matches!(d.terms, books::Terms::Lease { what: books::Leased::Farm { .. }, .. })).map(|d| d.a_year()).sum();
        sum += g.income.iter().map(|x| *x as f64).sum::<f64>() * heads - pays;
        pairs += (g.women + g.men) as f64 / 2.0;
    }
    (pairs >= 5.0).then(|| sum / pairs)
}
