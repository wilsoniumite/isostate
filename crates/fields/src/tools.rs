//! The work of a farm's year by kind, and the teams and machines that take a share of it.
//!
//! The facts count all field work in hand hours. A helper takes the easiest share of one
//! kind of work, asks for some minding, eats or burns something, and wears out. The farms
//! of a town use whichever leaves an hour's worth of that work cheapest ([`crate::teams`]), so a reaper comes
//! when hands are dear and not in a certain year, and to the plain before the hills. All
//! farms of a town share one set of machines, as steam ploughs and threshing sets went from
//! farm to farm.
//!
//! They do not take to a new one all together. Once a year the farms of each size think of it, with
//! a likelihood that follows from what it would bring a farm of that size ([`take_up`]): a small one
//! has work for a reaper on two days, and shares one with its neighbours or goes without. So for a
//! generation some of a town's corn is cut by the machine and the rest as before
//! (`TownFarm::using`), large farms are ahead of small ones, and where it does not pay it stays so.

use crate::given::*;
use crate::lay::Lay;
use crate::plot::NONE;
use crate::teams::{self, ALL_OF_THEM};
use crate::town::TownFarm;
use base::*;
use board::{Look, SIZES, WhyNot};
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
pub const JOB_NAMES: [&str; JOBS] = board::LAND_JOBS;

/// In which order hands are put to it when there are not enough of them: living things
/// first, then what is ripe, then what has its week, then what can wait.
pub const FIRST: [usize; JOBS] = [BEASTS, REAPING, LIFTING, PICKING, HAYING, SOWING, PLOUGHING, WATERING, CARTING, THRESHING, WEEDING, FELLING, OTHER];
/// The same while an hour in the woods brings more than one in the fields does. A tree can wait for years, and so it stood at the end of the line. But
/// where a town cries for timber at a hundred times its old price nobody goes on hoeing until there is not a weed left.
const WOODS_FIRST: [usize; JOBS] = [BEASTS, REAPING, LIFTING, PICKING, HAYING, SOWING, FELLING, PLOUGHING, WATERING, CARTING, THRESHING, WEEDING, OTHER];

/// The order for a town whose felling brings so many pounds an hour, and its fields so many.
pub fn order(woods: f32, fields: f32) -> [usize; JOBS] { if woods > fields && fields > 0.0 { WOODS_FIRST } else { FIRST } }

/// The work that a field and a herd cannot do without in its season.
pub const IN_SEASON: [usize; 9] = [BEASTS, PLOUGHING, SOWING, WEEDING, WATERING, REAPING, LIFTING, PICKING, HAYING];

/// The job that the facts mean by a part of a farm's work. Each helper names those it takes.
pub(crate) fn job_of(work: FarmWork) -> usize {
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

/// How far the farms of a town are with one new kind of machine, by the size of the farm: the share
/// of those that use it, and how many times over it would pay them.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Took {
    pub idea: IdeaId,
    pub share: [f32; SIZES],
    pub pays: [f32; SIZES],
    pub why: [WhyNot; SIZES],
    /// Hours of hands' work in a year that it could take from them all.
    pub hours: f32,
    /// What such a machine is, how many of it would pay those who have none, and what one would be
    /// worth to them.
    pub would_have: Option<(GoodId, f32, f32)>,
}

impl Default for Tool {
    fn default() -> Self { Self { helper: NONE, does: 1.0, cost: 0.0, worth: 0.0 } }
}

/// Whatever goes at a walk behind one beast goes behind any other that draws, as with the carts (`trade::manger`): so beside each tool of the facts with
/// horses before it there is the same with oxen, camels or buffaloes, unless the facts have one of their own. `years` are those for which a beast works. As long as a
/// drill and a hoe could be drawn by horses alone, a horse was worth to a farm whatever the spade would have cost, in a country full of oxen for six pounds.
pub fn learn(all: &Catalogue, farmhand: Option<TradeId>, years: &dyn Fn(GoodId) -> f64) -> (Vec<HelperLay>, Vec<Vec<u16>>, Vec<GoodId>) {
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
    let pullers = cost::pullers(all);
    let Some(horse) = pullers.first().map(|b| b.good) else { return (list, by_job, goods) };
    // Those after them are copies: an ox before the reaper is no reason why none should go before the binder that came after it.
    let own = list.len();
    for at in 0..own {
        let Some(wears) = list[at].burns.iter().find(|b| b.0 == horse).map(|b| b.1 as f64) else { continue };
        for b in &pullers[1..] {
            let jobs: Vec<usize> = (0..JOBS).filter(|job| by_job[*job].contains(&(at as u16)) && !by_job[*job].iter().filter(|k| (**k as usize) < own).any(|k| list[*k as usize].burns.iter().any(|x| x.0 == b.good))).collect();
            if jobs.is_empty() { continue; }
            let mut team = list[at].clone();
            // It is behind the beasts for as many hours of its own, and gets as much further in one as they go faster.
            team.does *= b.pace as f32;
            // So many of them for each hour, beside those of a horse.
            let stand = b.many / b.hours.max(1e-6);
            let worn = wears * stand * years(horse) / years(b.good);
            team.burns.retain(|x| !all.goods[horse].uses_up.iter().any(|u| u.0 == x.0));
            team.burns.extend(all.goods[b.good].uses_up.iter().map(|(g, much)| (*g, (worn * much) as f32)));
            for (g, much) in &mut team.burns {
                let eaten = &all.goods[*g];
                if *g == horse { (*g, *much) = (b.good, worn as f32); }
                else if eaten.fodder.is_some_and(|f| f.rough > 0.0) { *much *= (stand * b.rough) as f32; }
                else if eaten.fodder.is_some() || eaten.family == "food" { *much *= (stand * b.corn) as f32; }
            }
            for job in jobs { by_job[job].push(list.len() as u16); }
            list.push(team);
        }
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
pub(crate) fn does_here(look: &Look, town: TownId, h: &HelperLay) -> f64 {
    let ideas = &look.facts.helpers[h.helper].knows;
    let skill = ideas.iter().map(|i| look.board.known[(town, *i)].skill as f64).fold(1.0, f64::min);
    h.does as f64 / maths::pow(look.given(&cost::given::NOVICE).max(1.0), 1.0 - skill)
}

/// Pounds for an hour of a team or a machine: whoever minds it, what it eats or burns, and its wear. The beasts of a team are not in it: those that stand in the yard are paid
/// for, and what others cost says [`crate::teams`]. None where something for it cannot be had.
pub(crate) fn an_hour(look: &Look, lay: &Lay, town: TownId, h: &HelperLay, wage: f64, price: f64, turns: Option<(GoodId, f32, f32)>) -> Option<f64> {
    let mut run = h.mind as f64 * wage;
    for (g, n) in h.burns.iter().filter(|b| cost::works_years(look, b.0).is_none()) {
        run += feed(lay, *g).into_iter().filter_map(|(g, times)| cost::to_have(look, town, g).or(look.facts.is_kit(g).then_some(0.0)).map(|p| p * times as f64)).min_by(f64::total_cmp)? * *n as f64;
    }
    if h.kwh > 0.0 { run += h.kwh as f64 * turns?.2 as f64; }
    Some(run + price * (h.upkeep as f64 + 1.0) / h.life as f64)
}

/// Is all of it known in a town, and does no law keep its work for people?
pub(crate) fn may_use(look: &Look, lay: &Lay, town: TownId, h: &HelperLay) -> bool {
    let facts = &look.facts.helpers[h.helper];
    crate::prices::knows(look, town, &facts.knows) && !lay.ids.farmhand.is_some_and(|t| cost::kept(look, town, t, facts.task))
}

// ---------------------------------------------------------------- taking to a new one

impl TownFarm {
    /// On which part of the land a team or a machine may be found at work: that of the farms which have taken to it, and all of it where there is nothing new about it.
    pub(crate) fn land_of(&self, look: &Look, lay: &Lay, town: TownId, h: &HelperLay) -> f32 {
        if !may_use(look, lay, town, h) { return 0.0; }
        cost::newest(look.facts, &look.facts.helpers[h.helper].knows).map_or(1.0, |idea| self.part_with(look, idea))
    }

    /// What the farms of a town do a job with, and on which part of the land each: the newest that
    /// some have taken to, and what the rest go on with.
    pub fn using(&self, job: usize) -> impl Iterator<Item = (Tool, f32)> + use<> {
        let part = self.parts[job].clamp(0.0, 1.0);
        [(self.tools[job], part), (self.olds[job], 1.0 - part)].into_iter().filter(|t| t.1 > 0.0)
    }

    /// Pounds for an hand hour's worth of a job over all of a town's land, at this wage, on ground
    /// where machines can do so much of what they do on the plain.
    pub fn hour(&self, lay: &Lay, job: usize, wage: f64, level: f64) -> f64 { self.using(job).map(|(tool, part)| part as f64 * hour(lay, &tool, wage, level)).sum() }

    pub fn land_by_size(&self, look: &Look) -> [f64; SIZES] { crate::taking::land_by_size(look, (self.small.ha / self.farmed_ha.max(1e-6)) as f64) }

    /// The share of all farmland on which a new kind of machine is used.
    pub(crate) fn part_with(&self, look: &Look, idea: IdeaId) -> f32 {
        let sizes = self.land_by_size(look);
        self.newer.iter().find(|t| t.idea == idea).map_or(0.0, |t| t.share.iter().zip(sizes).map(|(s, land)| s * land as f32).sum())
    }

    /// On which part of the land the first of two is used, when some have taken to it and the rest go on with the other.
    pub(crate) fn part_of_land(&self, look: &Look, lay: &Lay, new: &Tool, old: &Tool) -> f32 {
        match lay.helpers.get(new.helper as usize).and_then(|h| cost::newest(look.facts, &look.facts.helpers[h.helper].knows)) {
            Some(idea) if new.helper != old.helper => self.part_with(look, idea).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }
}

impl TownFarm {
    /// What the farms of a country do each kind of work with on the day on which it is laid out, of all that is known there by then. As in any
    /// other week those of each size have taken to a machine that pays them, and as many of them as would have come round to it since it was
    /// first known ([`take_up`]); with everything there that it takes, for they have had it for years. `yearly` are the hours of each kind of
    /// work in a year, by hand, on `farmed_ha` of which families have the part `own`.
    ///
    /// The plan had left out every machine that hangs on an idea, so that 72 in 100 people of 1990 were to live from the land behind horses,
    /// and stood idle on the first evening beside the tractors that the farms had after all.
    pub fn of_their_year(&mut self, look: &Look, lay: &Lay, town: TownId, yearly: [f32; JOBS], farmed_ha: f64, own: f64, leaves: f64) {
        (self.yearly, self.farmed_ha, self.small.ha, self.rent) = (yearly, farmed_ha as f32, own as f32, leaves as f32);
        self.newer.clear();
        let fleet = vec![1.0; lay.tool_goods.len()];
        let wage = self.wage as f64;
        for round in 0..2 {
            // First what everybody had before, against which the new is weighed.
            for job in 0..JOBS {
                let best = |me: &TownFarm, uses: &dyn Fn(IdeaId) -> bool| teams::with_all_to_buy(look, lay, town, job, wage, look.given(&cost::WAITING), me.turns, &fleet, uses);
                let (new, old) = (best(self, &|i| self.part_with(look, i) > 0.0), best(self, &|i| self.part_with(look, i) >= ALL_OF_THEM));
                (self.tools[job], self.olds[job], self.parts[job]) = (new, old, self.part_of_land(look, lay, &new, &old));
            }
            if round == 0 { take_up(look, lay, town, self); }
        }
    }
}

/// Weeks in a year.
const WEEKS: i32 = 52;

/// Once a year, each kind of machine on a day of its own, the farms of a town think of what is new.
/// A few more of those of each size take to it, if it would pay a farm of that size; and what keeps
/// the others is noted.
pub(crate) fn take_up(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm) {
    if town.index() >= look.board.known.rows() || tf.wage <= 0.0 { return; }
    let facts = look.facts;
    let sizes = tf.land_by_size(look);
    let mut ideas: Vec<IdeaId> = lay.helpers.iter().map(|h| &facts.helpers[h.helper].knows).filter(|k| crate::prices::knows(look, town, k)).filter_map(|k| cost::newest(facts, k)).collect();
    ideas.sort_unstable();
    ideas.dedup();
    for idea in ideas {
        let i = &facts.ideas[idea];
        let first = !tf.newer.iter().any(|t| t.idea == idea);
        // They look about once a week, so their year is counted in such weeks: most days that could be
        // drawn out of a whole year would fall between two of them.
        let week = Day(look.day.0.div_euclid(7));
        if !first && !week.is_turn_of(look.chance.who(tf.key.and(i.key.0)), WEEKS, "farms think of a machine") { continue; }
        let known = &look.board.known[(town, idea)];
        let mut now = tf.newer.iter().find(|t| t.idea == idea).copied().unwrap_or(Took { idea, share: [0.0; SIZES], pays: [0.0; SIZES], why: [WhyNot::NotThought; SIZES], hours: 0.0, would_have: None });
        now.hours = jobs_of(lay, look, idea).map(|(job, h)| tf.yearly[job] * h.share).sum();
        // Nobody has counted a year's work yet.
        if now.hours <= 0.0 { continue; }
        let mut would_have: Vec<(GoodId, f64, f64)> = Vec::new();
        for s in 0..SIZES {
            let would = would_pay(look, lay, town, tf, idea, s, None);
            let gain = would.map(|w| w.0);
            now.pays[s] = gain.map_or(0.0, |g| g.pays as f32);
            let Some(gain) = gain.filter(|g| g.pays >= 1.0) else {
                let kept = jobs_of(lay, look, idea).all(|(_, h)| lay.ids.farmhand.is_some_and(|t| cost::kept(look, town, t, facts.helpers[h.helper].task)));
                let masters = || would_pay(look, lay, town, tf, idea, s, Some(1.0)).is_some_and(|g| g.0.pays >= 1.0);
                now.why[s] = if kept { WhyNot::Law } else if masters() { WhyNot::Unskilled } else { WhyNot::TooDear };
                continue;
            };
            now.why[s] = WhyNot::NotThought;
            let pace = cost::pace(look, Some(town), &i.branch, gain);
            let share = now.share[s] as f64;
            now.share[s] = if first {
                // It has been about for as long as somebody here has known all that it takes: in the old country for
                // years before anybody looked.
                let whole = |h: &HelperLay| facts.helpers[h.helper].knows.iter().map(|i| look.board.known[(town, *i)].since).max();
                let since = jobs_of(lay, look, idea).filter(|(_, h)| may_use(look, lay, town, h)).filter_map(|(_, h)| whole(h)).min();
                cost::share_after(look.givens, pace, look.day.years_since(since.unwrap_or(known.since)))
            } else {
                share + (1.0 - share) * cost::takes_to_it(look.givens, pace, known.seen as f64, 1.0)
            } as f32;
            if let Some((_, good, each, price)) = would {
                let farms = tf.farmed_ha as f64 * sizes[s] / crate::taking::usual_ha(look)[s];
                board::add_would_have(&mut would_have, good, farms * each * (1.0 - now.share[s] as f64), price * gain.pays);
            }
        }
        now.would_have = would_have.first().map(|w| (w.0, w.1 as f32, w.2 as f32));
        match tf.newer.iter_mut().find(|t| t.idea == idea) {
            Some(t) => *t = now,
            None => tf.newer.push(now),
        }
    }
}

/// The jobs that a kind of machine does, each with the machine.
fn jobs_of<'a>(lay: &'a Lay, look: &'a Look, idea: IdeaId) -> impl Iterator<Item = (usize, &'a HelperLay)> + 'a {
    (0..JOBS).flat_map(move |job| lay.tools_for[job].iter().map(move |k| (job, &lay.helpers[*k as usize]))).filter(move |(_, h)| cost::newest(look.facts, &look.facts.helpers[h.helper].knows) == Some(idea))
}

/// What one farm of a size would have of a new machine: an hour's worth of the work with it, for all
/// the hours that such a farm has of it in a year, against an hour as it does that work now. A
/// machine stands idle on a small farm, unless neighbours keep one between them. Beside it what the
/// machine is, how many a farm would have, and what one costs.
fn would_pay(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, idea: IdeaId, size: usize, skill: Option<f64>) -> Option<(cost::Gain, GoodId, f64, f64)> {
    let wage = tf.wage as f64;
    let ha = crate::taking::usual_ha(look)[size];
    let patience = crate::prices::patience(look, tf.key);
    let shared = 1.0 / look.given(&SHARE_ONE).max(1.0);
    let of_farm = ha / (tf.farmed_ha as f64).max(1.0);
    // What a farmer owns: his beasts and ricks, and what he could borrow on the lease or the land.
    let hours_a_year: f64 = tf.yearly.iter().map(|h| *h as f64).sum::<f64>() * of_farm;
    let owns = (tf.rent.max(0.0) as f64 / patience.max(0.01) * ha + hours_a_year * wage * look.given(&RICKS)).max(1.0);
    jobs_of(lay, look, idea)
        .filter(|(job, h)| tf.yearly[*job] > 0.0 && may_use(look, lay, town, h))
        .filter_map(|(job, h)| {
            let good = look.facts.helpers[h.helper].good;
            let price = cost::to_have(look, town, good).filter(|p| p.is_finite())?;
            let does = match skill {
                Some(skill) => h.does as f64 / maths::pow(look.given(&cost::given::NOVICE).max(1.0), 1.0 - skill),
                None => does_here(look, town, h),
            };
            let run = an_hour(look, lay, town, h, wage, price, tf.turns)? + teams::wears_out(look, town, h)?;
            // Hours of hands that it takes from this farm in a year, and how much of a machine that is.
            let hands = tf.yearly[job] as f64 * of_farm * h.share as f64;
            let machines = (hands / does / season_hours(look, job)).max(shared);
            let waits = price * patience * machines / hands.max(1e-9);
            let share = h.share as f64;
            // Beside what the others do it with, which nobody has to buy.
            let old = lay.helpers.get(tf.olds[job].helper as usize).filter(|o| !std::ptr::eq(*o, h)).map_or(wage, |_| hour(lay, &tf.olds[job], wage, 1.0));
            let new = (run / does + waits) * share + wage * (1.0 - share);
            Some((cost::Gain::of(look.givens, old, new, (waits + price / h.life as f64 / does) * share, price * shared.max(machines.min(1.0)) / owns), good, machines, price))
        })
        .max_by(|a, b| a.0.pays.total_cmp(&b.0.pays))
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

/// The same, the cheapest first, as with all that beasts are fed: a team eats the straw that nobody wants before the hay that a cow needs.
pub fn cheapest_feed(lay: &Lay, tf: &TownFarm, good: GoodId) -> Vec<(GoodId, f32)> {
    let mut out = feed(lay, good);
    let each = |f: &(GoodId, f32)| lay.good(f.0).map_or(0.0, |k| tf.worth(k)) * f.1 as f64;
    out.sort_by(|a, b| each(a).total_cmp(&each(b)).then(a.0.cmp(&b.0)));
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
