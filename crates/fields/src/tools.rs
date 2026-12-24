//! The work of a farm's year by kind, and the teams and machines that take a share of it.
//!
//! The facts count all field work in hand hours. A helper takes the easiest share of one
//! kind of work, asks for some minding, eats or burns something, and wears out. The farms
//! of a town use whichever leaves an hour's worth of that work cheapest, so a reaper comes
//! when hands are dear and not in a certain year, and to the plain before the hills. All
//! farms of a town share one set of machines, as steam ploughs and threshing sets went from
//! farm to farm, and so a small farm has them too.

use crate::given::*;
use crate::lay::Lay;
use crate::plot::NONE;
use base::*;
use board::Look;
use facts::{Catalogue, FarmWork};
use serde::{Deserialize, Serialize};

pub const PLOUGHING: usize = 0;
pub const SOWING: usize = 1;
pub const WEEDING: usize = 2;
pub const WATERING: usize = 3;
/// Corn, by sickle, scythe or reaper.
pub const REAPING: usize = 4;
/// Roots, cane and cabbages: what is heavy and wet.
pub const LIFTING: usize = 5;
/// Everything that is gathered piece by piece.
pub const PICKING: usize = 6;
pub const HAYING: usize = 7;
pub const THRESHING: usize = 8;
pub const BEASTS: usize = 9;
pub const FELLING: usize = 10;
pub const CARTING: usize = 11;
/// Clearing, hedging, spreading, hunting.
pub const OTHER: usize = 12;
pub const JOBS: usize = 13;

/// What a job is called where somebody follows a farm through its days.
pub const JOB_NAMES: [&str; JOBS] = ["plough", "sow", "weed", "water", "reap", "lift", "pick", "hay", "thresh", "beasts", "fell", "cart", "other"];

/// In which order hands are put to it when there are not enough of them: living things
/// first, then what is ripe, then what has its week, then what can wait.
pub const FIRST: [usize; JOBS] = [BEASTS, REAPING, LIFTING, PICKING, HAYING, SOWING, PLOUGHING, WATERING, CARTING, THRESHING, WEEDING, FELLING, OTHER];

/// The work that a field and a herd cannot do without in its season.
pub const IN_SEASON: [usize; 9] = [BEASTS, PLOUGHING, SOWING, WEEDING, WATERING, REAPING, LIFTING, PICKING, HAYING];

/// The job that the facts mean by a part of a farm's work. Each helper names those it takes.
fn job_of(work: FarmWork) -> usize {
    match work {
        FarmWork::Plough => PLOUGHING,
        FarmWork::Sow => SOWING,
        FarmWork::Weed => WEEDING,
        FarmWork::Water => WATERING,
        FarmWork::Reap => REAPING,
        FarmWork::Lift => LIFTING,
        FarmWork::Pick => PICKING,
        FarmWork::Hay => HAYING,
        FarmWork::Thresh => THRESHING,
        FarmWork::Beasts => BEASTS,
        FarmWork::Fell => FELLING,
        FarmWork::Cart => CARTING,
        FarmWork::Other => OTHER,
    }
}

#[derive(Clone, Debug)]
pub struct HelperLay {
    /// Its place in the facts, and the place of its machine among the farms' machines.
    pub helper: usize,
    pub good: u16,
    pub share: f32,
    /// Hours of hands' work that it does in one of its own, with people who know it well. What
    /// it does in a town is [`Tool::does`].
    pub does: f32,
    /// Hours of hands with it for each of its own.
    pub mind: f32,
    pub life: f32,
    pub kwh: f32,
    pub burns: Vec<(GoodId, f32)>,
    pub upkeep: f32,
}

/// What a town's farms use for one kind of work.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Tool {
    /// A place in `Lay::helpers`; [`NONE`] is hands alone.
    pub helper: u16,
    /// Hours of hands' work that it does in one of its own, as well as they know it here.
    pub does: f32,
    /// Pounds for one hand hour's worth of the work as the helper does it, all counted.
    pub cost: f32,
    /// The most that would be paid for one more machine.
    pub worth: f32,
}
impl Default for Tool {
    fn default() -> Self { Self { helper: NONE, does: 1.0, cost: 0.0, worth: 0.0 } }
}

pub fn learn(all: &Catalogue, farmhand: Option<TradeId>) -> (Vec<HelperLay>, Vec<Vec<u16>>, Vec<GoodId>) {
    let mut list = Vec::new();
    let mut by_job = vec![Vec::new(); JOBS];
    let mut goods: Vec<GoodId> = Vec::new();
    let Some(farmhand) = farmhand else { return (list, by_job, goods) };
    for (n, h) in all.helpers.iter().enumerate() {
        if !h.trades.contains(&farmhand) || h.does_hours <= 0.0 { continue; }
        let mut jobs: Vec<usize> = h.does.iter().map(|work| job_of(*work)).collect();
        // Something that hauls or tends anywhere does on a farm what is nobody's own work.
        if jobs.is_empty() { jobs.push(if h.task == facts::Task::Hauling { OTHER } else { BEASTS }); }
        let good = match goods.iter().position(|g| *g == h.good) {
            Some(k) => k,
            None => {
                goods.push(h.good);
                goods.len() - 1
            }
        };
        for job in jobs { by_job[job].push(list.len() as u16); }
        list.push(HelperLay {
            helper: n,
            good: good as u16,
            share: h.share as f32,
            does: h.does_hours as f32,
            mind: h.minding.iter().map(|m| m.hours).sum::<f64>() as f32,
            life: h.life_hours.max(1.0) as f32,
            kwh: h.power_kwh as f32,
            burns: h.burns.iter().map(|(g, a)| (*g, *a as f32)).collect(),
            upkeep: h.upkeep_share as f32,
        });
    }
    (list, by_job, goods)
}

/// Hours in a year in which a machine for this work can be used at all. A reaper stands
/// for eleven months, and its price has to come back in the twelfth.
pub fn season_hours(look: &Look, job: usize) -> f64 {
    let days = match job {
        REAPING | LIFTING | PICKING | HAYING => look.given(&REAP_DAYS) * 1.5,
        PLOUGHING | SOWING => look.given(&SOW_DAYS) * 2.0,
        WEEDING | WATERING => 70.0,
        THRESHING => look.given(&THRESH_DAYS),
        _ => 290.0,
    };
    days * cost::usual_day(look.givens, look.board)
}

/// What turns a farm's machines here: the good, how much of it for a kilowatt hour, and
/// pounds for that. A wire if there is one, else the cheapest fire under a boiler.
pub fn turning(look: &Look, lay: &Lay, town: TownId) -> Option<(GoodId, f32, f32)> {
    let wire = lay.ids.electricity.and_then(|g| {
        let price = crate::prices::line(look, town, look.facts.ware(facts::Ware::Good(g)))?.price?;
        Some((g, 0.001, (price.to_f64() * 0.001) as f32))
    });
    let mj = 3.6 / look.given(&STEAM_USES);
    let fire = cost::heat(look, town, mj, 200.0, &[]).and_then(|(g, pounds)| {
        let held = look.facts.goods[g].burns?.mj;
        (held > 0.0).then(|| (g, (mj / held) as f32, pounds as f32))
    });
    match (wire, fire) {
        (Some(a), Some(b)) => Some(if a.2 <= b.2 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// Hours of hands' work that a helper does in one of its own in a town that knows it. Whoever
/// only just heard of a reaper gets less out of it for the same coal, the same minder and the
/// same wear. `cost` reckons the farmhands' hours in the same way, so what corn is said to
/// cost and what farmers do stay together.
fn does_here(look: &Look, town: TownId, h: &HelperLay) -> f64 {
    let ideas = &look.facts.helpers[h.helper].knows;
    let skill = ideas.iter().map(|i| look.board.known[(town, *i)].skill as f64).fold(1.0, f64::min);
    h.does as f64 / maths::pow(look.given(&cost::given::NOVICE).max(1.0), 1.0 - skill)
}

/// The helper that makes a kind of work cheapest for the farms of a town, at the prices
/// they see. What they already have costs them only its running and wear, which is why a
/// town keeps its horses for some years after the first tractor. `stands` says which part of the
/// beasts for a team is in the yards. Those are paid for, and until they grow old they cost feed
/// and a driver; so nobody changes from oxen to horses and back because one or the other has
/// got a little cheaper this week.
pub fn choose(look: &Look, lay: &Lay, town: TownId, job: usize, wage: f64, patience: f64, turns: Option<(GoodId, f32, f32)>, fleet: &[f32], stands: &dyn Fn(&HelperLay, f64) -> f64) -> Tool {
    let mut best = Tool::default();
    let mut least = wage;
    let season = season_hours(look, job);
    for k in &lay.tools_for[job] {
        let h = &lay.helpers[*k as usize];
        let facts = &look.facts.helpers[h.helper];
        if !crate::prices::knows(look, town, &facts.knows) { continue; }
        // A law may keep the work for people.
        if lay.ids.farmhand.is_some_and(|t| cost::kept(look, town, t, facts.task)) { continue; }
        let Some(price) = cost::to_have(look, town, facts.good).filter(|p| p.is_finite()) else { continue };
        let does = does_here(look, town, h);
        let mut run = h.mind as f64 * wage;
        let mut can = true;
        let new = 1.0 - stands(h, does).clamp(0.0, 1.0);
        for (g, n) in &h.burns {
            let bought = if cost::works_years(look, *g).is_some() { new } else { 1.0 };
            let cheapest = feed(lay, *g).into_iter().filter_map(|(g, times)| cost::to_have(look, town, g).map(|p| p * times as f64)).min_by(f64::total_cmp);
            match cheapest {
                Some(p) => run += p * *n as f64 * bought,
                None if bought > 0.0 => can = false,
                None => {}
            }
        }
        if h.kwh > 0.0 {
            match turns {
                Some((_, _, pounds)) => run += h.kwh as f64 * pounds as f64,
                None => can = false,
            }
        }
        if !can { continue; }
        run += price * (h.upkeep as f64 + 1.0) / h.life as f64;
        // Part of the waiting is spared where the machine stands in the yard already.
        let there = fleet.get(h.good as usize).copied().unwrap_or(0.0);
        let waiting = price * patience / season * if there > 0.5 { 0.5 } else { 1.0 };
        let hour = (run + waiting) / does;
        let whole = wage * (1.0 - h.share as f64) + hour * h.share as f64;
        if whole < least {
            least = whole;
            let saves = (wage * does - (run - price / h.life as f64)).max(0.0);
            let years = (h.life as f64 / season).max(0.5);
            best = Tool { helper: *k, does: does as f32, cost: hour as f32, worth: (saves * season * maths::annuity(patience, years)) as f32 };
        }
    }
    best
}

/// Pounds that the team and the machine themselves cost for one hand hour's worth of the work: feed,
/// wear, what drives them, and the waiting for their price. The hours of whoever minds them are left
/// out, for those are hours of hands.
pub fn without_hands(h: &HelperLay, tool: &Tool, wage: f64) -> f64 { (tool.cost as f64 - h.mind as f64 * wage / tool.does.max(1e-6) as f64).max(0.0) }

/// What can be given to a team in place of something it eats, itself first, and how much of each
/// is as good as one measure. A list of what an ox eats says hay; when there is none it gets
/// straw, as the cows beside it do, and it does not stand still beside a full rick.
pub fn feed(lay: &Lay, good: GoodId) -> Vec<(GoodId, f32)> {
    let mut out = vec![(good, 1.0)];
    let Some(k) = lay.good(good) else { return out };
    for list in [&lay.rough, &lay.corn] {
        let Some((_, dry)) = list.iter().find(|f| f.0 == k) else { continue };
        out.extend(list.iter().filter(|f| f.0 != k && f.1 > 0.0).map(|(other, its)| (lay.goods[*other as usize], dry / its)));
    }
    out
}

/// The beasts that have to stand in the yards of a town's farms, when a team is to do so many
/// hours of hands' work in a year: as many as wear out in the years for which one works.
pub fn stands<'a>(look: &'a Look, h: &'a HelperLay, does: f32, by_hand: f32) -> impl Iterator<Item = (GoodId, f32)> + 'a {
    let hours = by_hand * h.share / does.max(1e-6);
    h.burns.iter().filter_map(move |(g, n)| cost::works_years(look, *g).map(|years| (*g, hours * n * years as f32)))
}

/// Pounds for an hand hour's worth of a job, on ground where machines can do this share
/// (`level`) of what they do on the plain.
pub fn hour(lay: &Lay, tool: &Tool, wage: f64, level: f64) -> f64 {
    let Some(h) = lay.helpers.get(tool.helper as usize) else { return wage };
    let share = h.share as f64 * level;
    wage * (1.0 - share) + share * tool.cost as f64
}
