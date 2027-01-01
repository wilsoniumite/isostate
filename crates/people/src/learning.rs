//! School, trades, and what people make of themselves.
//!
//! What can be written down is learnt at school, and it opens the trades that ask for it.
//! The rest is learnt beside somebody who does it, only where there is such work, and it
//! fades in those who stop.
//!
//! School has levels ([`crate::kit::LEVELS`]): the first letters, which a widow teaches in her
//! kitchen; the high school from twelve on, whose teachers went to one themselves; and the
//! university, for which one goes away ([`crate::studies`]). Each year of any of them costs the
//! teacher's pay, and the hands of a child that would otherwise bring something home.
//!
//! **People look ahead.** A trade is judged by what it will pay once it has been learnt,
//! with those already learning it counted in ([`TradeNow::place`]), against the years it
//! takes and by the patience of this family. If everybody looked at the wage of the day, a
//! generation would rush into one trade and ruin its pay, again and again. And families
//! differ: the best trade is only the likeliest to be chosen.
//!
//! This is the simple version of design page 9, a list of kinds of work. What stands behind
//! each (five tasks, and machines that take some of them) is reckoned by `cost`.

use crate::given::*;
use crate::couples::Schooling;
use crate::group::{Cell, Group, Kid, Kind, MEN, RELIEF, RENTS, SALES, SHARES, WAGES, WOMEN, mean_birth};
use crate::kit::{FIRST, HIGH_SCHOOL, LEVELS, STUDY, TradeKit};
use crate::passing::{EARNED, Pass, PassWhy, can_pass, hand_down, some_houses};
use crate::purse::mouths;
use crate::studies::{Going, University, months_wanted, nearest};
use crate::town::{Ctx, Out, Town, TradeNow};
use base::*;
use board::LivesOn;
use books::Terms;

/// The share of a pupil's school that somebody else pays for. A council counts only places
/// that all pay for, as a share of the children there are.
pub(crate) fn paid(town: &Town, age: f64) -> f64 { if age < town.times.school_to { town.schools } else { 0.0 } }

/// Which school somebody of this age goes to who has been there from the first year on.
fn level(ctx: &Ctx, age: f64) -> usize { if age < ctx.given(&HIGH_FROM) { FIRST } else { HIGH_SCHOOL } }

/// Of children of this age who have had so many years of school on the mean, the part that goes to the high
/// school. The others are still at their first letters, whatever their age. Three years on the mean of a whole
/// year of children are not three years for each: lessons come and go, and a school has places for some, so
/// half of them had all of it and half had none.
fn in_high(ctx: &Ctx, age: f64, had: f64) -> f64 { if level(ctx, age) == FIRST { 0.0 } else { (had / (ctx.given(&HIGH_FROM) - ctx.given(&SCHOOL_FROM)).max(1e-9)).clamp(0.0, 1.0) } }

/// Is this child at school, or would it be if somebody taught? From six on until it has had as much of it as
/// its parents mean to give, or the law. Where nobody taught for a year it goes when somebody does: a child who
/// finds no dame at six goes to one at eight. When it is old enough to learn a trade that is over.
pub(crate) fn at_school(ctx: &Ctx, town: &Town, g: &Group, k: &Kid) -> bool {
    let (age, from, to) = (ctx.age(k.born), ctx.given(&SCHOOL_FROM), g.habits.school_to as f64);
    // For a month more or less nobody is sent.
    let lacks = k.school as f64 + 1.0 / ctx.given(&SCHOOL_MONTHS) < to - from;
    age >= from && (age < town.times.school_to.min(to) || lacks && age < to.max(ctx.given(&TAKES_UP_AT)))
}

/// What the time since the last count has taught everybody.
pub(crate) fn grow(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    // What was bought of the schooling that was wanted.
    for n in 0..LEVELS {
        let asked = g.sums.school_need[n] as f64 * years;
        if asked > 0.0 {
            Group::glide(&mut g.habits.school_got[n], (g.sums.school_had[n] as f64 / asked).min(1.0), 2.0);
        }
        g.sums.school_had[n] = 0.0;
    }
    let parents = g.means.school as f64;
    let months = ctx.given(&SCHOOL_MONTHS);
    let goes: Vec<bool> = g.kids.iter().map(|k| at_school(ctx, town, g, k)).collect();
    let mut need = [0.0; LEVELS];
    // Those at a university are grown, and there for nothing else.
    if g.kind.lives == LivesOn::Study { need[STUDY] = months_wanted(&ctx.look, g); }
    for (k, goes) in g.kids.iter_mut().zip(goes) {
        let age = ctx.age(k.born);
        if goes {
            let (free, high) = (paid(town, age), in_high(ctx, age, k.school as f64));
            let bought = maths::lerp(g.habits.school_got[FIRST] as f64, g.habits.school_got[HIGH_SCHOOL] as f64, high);
            // Parents who can read teach their own a little where there is no school.
            let home = if (k.school as f64) < parents { ctx.given(&HOME_TEACHES) + ctx.given(&LIBRARY_TEACHES) * town.library } else { 0.0 };
            k.school += (years * f64::max(free + (1.0 - free) * bought, home)) as f32;
            let buys = (k.n[0] + k.n[1]) as f64 * months * (1.0 - free);
            need[FIRST] += buys * (1.0 - high);
            need[HIGH_SCHOOL] += buys * high;
        }
        if let Some(t) = k.trade {
            let now = &town.trades[t.index()];
            // Learnt by doing it, so only where there is work of the kind.
            let place = if now.jobs > 0.0 || now.short > 0.0 { 1.0 } else { ctx.given(&WITHOUT_WORK) };
            // Whoever came with too little school for it learns to write and to reckon at the same
            // desk: a clerk's boy, a surgeon's apprentice, one who helps the curate with the small ones.
            let letters = if ctx.kit.trade(t).school - ctx.kit.trade(t).study > k.school as f64 + 1.0 { ctx.given(&LETTERS_BESIDE) } else { 0.0 };
            k.school += (years * letters) as f32;
            k.learnt += (years * now.speed * place * (1.0 - letters)) as f32;
        }
    }
    g.sums.school_need = need.map(|n| n as f32);

    // The grown get better while they work at it, and rusty when they do not.
    if let Some(t) = g.kind.trade {
        let work = ctx.kit.trade(t).work.max(0.1);
        // A smith at his own bench is at work as well.
        let bench = g.sums.benches.iter().filter(|b| b.trade == Some(t)).map(|b| b.hours).sum::<f64>() as f32 / books::WORKING_DAYS as f32;
        let at_work = if g.sums.able.own > 0.0 { (1.0 - (g.free()[0] - bench) / g.sums.able.own).clamp(0.0, 1.0) as f64 } else { 0.0 };
        let up = at_work * (years * town.trades[t.index()].speed / work).min(1.0) * (1.0 - g.means.skill as f64);
        let down = (1.0 - at_work) * years * ctx.given(&SKILL_FADES) * g.means.skill as f64;
        g.means.skill = (g.means.skill as f64 + up - down).clamp(0.0, 1.0) as f32;
    }

    // At fourteen, or when school is over, each takes up a trade.
    let starts = f64::max(ctx.given(&TAKES_UP_AT), g.habits.school_to as f64);
    if g.kids.iter().any(|k| k.trade.is_none() && ctx.age(k.born) >= starts) {
        let kids = std::mem::take(&mut g.kids);
        for (i, k) in kids.into_iter().enumerate() {
            if k.trade.is_some() || ctx.age(k.born) < starts {
                g.kids.push(k);
            } else {
                take_up(ctx, town, g, k, i as i64, out);
            }
        }
    }
}

/// What two people who live by a trade have in a year: he works at it, and she too where it
/// is open to her, or else at whatever pays her best of the work that anybody can do.
pub(crate) fn couple(ctx: &Ctx, town: &Town, t: usize) -> f64 {
    let p = town.trades[t].pay;
    let hers = open_to_women(town, &ctx.kit.trades[t]);
    let plain = ctx.kit.common.map_or(0.0, |c| town.trades[c.index()].pay[WOMEN]);
    // The rest of her year goes to the house and the children while they are small.
    p[MEN] + ctx.given(&HER_YEAR) * if hers { f64::max(p[WOMEN], plain) } else { plain }
}

/// Trades that take years beside a master let in whom their members choose, and for most of
/// history that was no woman. What is learnt at home or in weeks was never closed.
fn open_to_women(town: &Town, t: &TradeKit) -> bool {
    town.times.trade_open || t.at_home || t.quick || t.work < 1.0
}

/// Which share of the women and of the men in a household of this trade have learnt it.
pub(crate) fn knows(ctx: &Ctx, town: &Town, trade: Option<TradeId>) -> [f32; 2] {
    match trade {
        Some(t) if open_to_women(town, ctx.kit.trade(t)) => [1.0, 1.0],
        Some(_) => [ctx.given(&LET_IN) as f32, 1.0],
        None => [0.0, 0.0],
    }
}

/// One way of coming to a trade.
#[derive(Clone, Copy, Debug, Default)]
struct Way {
    /// What the trade is worth to somebody who goes this way: its pay over a working life, less the
    /// years of waiting and what they cost.
    worth: f64,
    /// The university, if it leads there, and pounds a year that a family has to send.
    at: Option<(University, f64)>,
}

/// What a living that pays so much a year is worth to somebody of this age, by his patience: over the years that he has left when he has learnt it, which takes so many years, and with a
/// learner's part of it until then.
fn over_a_life(ctx: &Ctx, pay: f64, learns: f64, age: f64, patience: f64) -> f64 {
    let life = ctx.given(&RESTS_FROM) - age - learns;
    if life <= 0.0 { return 0.0; }
    pay * (maths::annuity(patience, life) * maths::discount(patience, learns) + ctx.given(&LEARNER) * maths::annuity(patience, learns))
}

/// The ways to a trade for somebody of this age with so much school, by this family's own
/// patience: beside a master, and by way of a university where the trade is one that is studied.
fn ways(ctx: &Ctx, town: &Town, t: usize, age: f64, school: f64, patience: f64) -> [Way; 2] {
    let (kit, now): (&TradeKit, &TradeNow) = (&ctx.kit.trades[t], &town.trades[t]);
    let pay = couple(ctx, town, t);
    let work = kit.work / now.speed.max(0.1);
    // `lacks`: years at school before anything begins. `studies`: years in which nothing is earned.
    let way = |lacks: f64, studies: f64, costs: f64| {
        let fees = costs * maths::annuity(patience, studies) * maths::discount(patience, lacks);
        (over_a_life(ctx, pay, work, age + lacks + studies, patience) * maths::discount(patience, lacks + studies) - fees).max(0.0)
    };
    if kit.study <= 0.0 { return [Way { worth: way((kit.school - school).max(0.0), 0.0, 0.0), at: None }, Way::default()]; }
    let lacks = (kit.school - kit.study - school).max(0.0);
    // A master takes nobody where he has no work himself.
    let master = if now.jobs > 0.0 || now.short > 0.0 { way(lacks, kit.study * ctx.given(&BY_A_MASTER), 0.0) } else { 0.0 };
    let away = nearest(ctx, town.id).map_or(Way::default(), |(u, costs)| Way { worth: way(lacks, kit.study, costs), at: Some((u, costs)) });
    [Way { worth: master, at: None }, away]
}

/// What a trade is worth today to somebody of this age with so much school, by the best way there.
fn worth(ctx: &Ctx, town: &Town, t: usize, age: f64, school: f64, patience: f64) -> f64 {
    ways(ctx, town, t, age, school, patience).iter().map(|w| w.worth).fold(0.0, f64::max)
}

/// Pounds a year that a group could spare for schools of all kinds, from what it really buys beside
/// a bare living and beside what its people had as children.
pub(crate) fn can_spare(ctx: &Ctx, g: &Group) -> f64 {
    g.net() * (1.0 - 1.0 / (g.means.life as f64).max(1.0)) * ctx.given(&SCHOOL_SHARE) * maths::pow(g.better(), ctx.given(&HOPE_BENDS))
}

/// The most that parents give for a month of a child's school: what the family can spare, shared among all the
/// months that its children should have. Nobody buys lessons who has not enough to eat, or whose purse does not reach
/// for the least of everything.
///
/// Students give for a place what they have beyond a living. They gave whatever was asked once: where few taught and many came, forty thousand of them bid
/// all that their people and the state had sent for bread into the price of a month's lessons, and starved beside full stalls.
pub(crate) fn would_give(ctx: &Ctx, g: &Group, level: usize) -> f64 {
    if level == STUDY {
        let months = g.sums.school_need[STUDY] as f64;
        let Some(f) = ctx.faces.get(g.kind.town.index()).filter(|_| months > 0.0) else { return 0.0 };
        let living = cost::student_lives(&ctx.look, ByYear::of(f.bare), ByYear::of(f.room)).0 * g.grown_ups() as f64;
        let has = g.sums.income.iter().map(|x| *x as f64).sum::<f64>() + g.sums.last_coin.to_f64();
        // A month's living stays in the purse. And some pence for ink he always has.
        return (has - living * 13.0 / 12.0).max(living * 0.02) / months;
    }
    let months = (g.sums.school_need[FIRST] + g.sums.school_need[HIGH_SCHOOL]) as f64;
    if months > 0.0 && !g.habits.poor && g.means.body >= 1.0 && g.means.hungry_months <= 0.0 { can_spare(ctx, g) / months } else { 0.0 }
}

/// How strongly a trade draws, which part of those it draws goes to a university for it, and where.
#[derive(Clone, Copy, Debug, Default)]
struct Draw { weight: f64, away: f64, to: Option<University> }

/// How strongly each trade draws children of this group who have had so much school.
fn draws(ctx: &Ctx, town: &Town, g: &Group, age: f64, school: f64) -> Vec<Draw> {
    let patience = g.temper.patience().max(0.01);
    // What one family has to send somebody away with. Families of one group differ: where the mean
    // could just pay, half of them can.
    let spare = can_spare(ctx, g) / g.homes().max(1e-6);
    // Children of farmers would have a farm where others are hired.
    let farm = if g.kind.lives == LivesOn::Land && g.kind.trade.is_none() { crate::farms::at_home(ctx, town, g) } else { 1.0 };
    let all: Vec<[Way; 2]> = (0..ctx.kit.trades.len())
        .map(|t| {
            let kit = &ctx.kit.trades[t];
            let ours = g.kind.trade.or(if g.kind.lives == LivesOn::Land { ctx.kit.field } else { None }) == Some(TradeId::new(t));
            // The school has to be behind them, but for what is learnt by the way; or there has to be
            // somebody here who lives by it and takes them on. So a country without a school has
            // clerks and teachers all the same, and when it wants schools there is who can teach.
            let schooled = kit.school - kit.study <= school + 1.0;
            if !schooled && town.trades[t].hands <= 0.0 {
                return [Way::default(); 2];
            }
            let mut ways = ways(ctx, town, t, age, school, patience);
            // A university takes nobody who has not been to school.
            if !schooled { ways[1] = Way::default(); }
            let times = if ours {
                // They grew up beside it: half learnt, and known to whoever hires.
                (1.0 + ctx.given(&FOLLOWS)) * farm
            } else if (!town.times.trade_open || town.times.union >= 2.0) && ctx.look.facts.trades[TradeId::new(t)].asks_a_master() {
                ctx.given(&KEPT_OUT)
            } else {
                1.0
            };
            // A master lets in whom his guild lets in. A university takes whoever pays.
            ways[0].worth *= times;
            ways[1].worth *= times.max(1.0);
            ways
        })
        .collect();
    let best = all.iter().flatten().map(|w| w.worth).fold(0.0, f64::max);
    let sharp = ctx.given(&CHOOSES);
    let pull = |w: f64| if w > 0.0 && best > 0.0 { maths::exp(sharp * (w / best - 1.0)) } else { 0.0 };
    all.into_iter()
        .map(|[beside, away]| {
            let Some((to, costs)) = away.at else { return Draw { weight: pull(beside.worth), ..Draw::default() } };
            let x = spare / costs.max(1e-9);
            let able = x * x / (1.0 + x * x);
            // Whoever can goes the better way.
            let goes = if away.worth >= beside.worth { able * pull(away.worth) } else { 0.0 };
            let weight = goes + (1.0 - if goes > 0.0 { able } else { 0.0 }) * pull(beside.worth);
            Draw { weight, away: if weight > 0.0 { goes / weight } else { 0.0 }, to: Some(to) }
        })
        .collect()
}

/// How strongly each trade draws a child of this group who comes to the age, with as much school as its people had.
pub(crate) fn draws_of(ctx: &Ctx, town: &Town, g: &Group) -> Vec<f64> { draws(ctx, town, g, ctx.given(&TAKES_UP_AT), g.means.school as f64).iter().map(|d| d.weight).collect() }

/// Of the half-grown children of a family those who would have left for a university in the years before the country was laid out, and the
/// years of study that they have behind them.
pub(crate) fn gone_by_now(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Vec<(Going, f32)>) {
    let starts = f64::max(ctx.given(&TAKES_UP_AT), g.habits.school_to as f64);
    let longest = ctx.kit.trades.iter().map(|t| t.study).fold(0.0, f64::max);
    let mut kids = std::mem::take(&mut g.kids);
    for (i, k) in kids.iter_mut().enumerate() {
        let since = ctx.age(k.born) - starts;
        if !(0.0..longest).contains(&since) { continue; }
        let all = draws(ctx, town, g, starts, k.school as f64);
        let sum: f64 = all.iter().map(|d| d.weight).sum();
        for (t, d) in all.iter().enumerate().filter(|(t, d)| d.away > 0.0 && ctx.kit.trades[*t].study > since) {
            let (Some(to), kit) = (d.to, &ctx.kit.trades[t]) else { continue };
            let luck = ctx.luck(g.key, "at a university already").nth(i as i64 * 1000 + t as i64);
            let mut goes = [0u32; 2];
            for sex in [WOMEN, MEN] {
                if sex == WOMEN && !open_to_women(town, kit) { continue; }
                goes[sex] = luck.nth(sex as i64).how_many(k.n[sex] as u64, (d.weight / sum.max(1e-12) * d.away).min(1.0)) as u32;
                k.n[sex] -= goes[sex];
            }
            if goes == [0, 0] { continue; }
            g.recount = true;
            out.push((Going { home: g.id, from: town.id, to, trade: TradeId::new(t), born: k.born, n: goes, school: k.school, childhood: g.means.life, needs: kit.study as f32 }, since as f32));
        }
    }
    g.kids = kids;
    g.tidy();
}

/// Children of one year part into trades. Girls part as boys do: most will marry within
/// their own kind of household, and what they may learn themselves is counted in
/// [`knows`].
fn take_up(ctx: &Ctx, town: &Town, g: &mut Group, kid: Kid, nth: i64, out: &mut Out) {
    let luck = ctx.luck(g.key, "take up a trade").nth(nth);
    let all = draws(ctx, town, g, ctx.age(kid.born), kid.school as f64);
    let draws: Vec<f64> = all.iter().map(|d| d.weight).collect();
    let mut into = vec![[0u32; 2]; draws.len()];
    let mut any = false;
    for sex in [WOMEN, MEN] {
        let n = kid.n[sex];
        if n > 8 {
            for (t, m) in share_out(n as i64, &draws).into_iter().enumerate() {
                into[t][sex] += m as u32;
                any |= m > 0;
            }
        } else {
            for i in 0..n {
                if let Some(t) = luck.nth(sex as i64 * 100 + i as i64).pick(&draws) {
                    into[t][sex] += 1;
                    any = true;
                }
            }
        }
    }
    if !any {
        // No work of any kind is known here: they stay, and do what they can find.
        g.kids.push(Kid { trade: g.habits.other, ..kid });
        return;
    }
    for (t, mut n) in into.into_iter().enumerate().filter(|(_, n)| *n != [0, 0]) {
        let trade = Some(TradeId::new(t));
        let kit = &ctx.kit.trades[t];
        if let (Some(to), true) = (all[t].to, all[t].away > 0.0) {
            // Those for whom the trade is closed marry into it instead, and stay until then.
            let lets_in = [open_to_women(town, kit), true];
            let mut goes = [0u32; 2];
            for sex in [WOMEN, MEN] {
                if lets_in[sex] { goes[sex] = luck.why("to a university").nth(t as i64 * 2 + sex as i64).how_many(n[sex] as u64, all[t].away) as u32; }
                n[sex] -= goes[sex];
            }
            if goes != [0, 0] {
                out.going.push(Going { home: g.id, from: town.id, to, trade: TradeId::new(t), born: kid.born, n: goes, school: kid.school, childhood: g.means.life, needs: kit.study as f32 });
                g.recount = true;
            }
            if n == [0, 0] { continue; }
        }
        // A child of the trade has watched it for years.
        let watched = if trade == g.kind.trade { kit.work * ctx.given(&WATCHED) } else { 0.0 };
        // What a university would have taught has to be picked up first.
        let learnt = watched - kit.study * ctx.given(&BY_A_MASTER);
        g.kids.push(Kid { n, trade, learnt: learnt as f32, ..kid });
    }
}

/// How somebody lives who leaves home with a trade. The children of owners stay owners as
/// long as there is enough for them; the more of them there are, the more go to work. `farm` is how likely one that stays on the land has a farm there ([`crate::farms::heirs`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn lives_like(ctx: &Ctx, town: &Town, from: Kind, trade: TradeId, income: [f32; 5], grown: u32, farm: f64, luck: Chance) -> (LivesOn, Option<TradeId>) {
    if matches!(from.lives, LivesOn::Property | LivesOn::Business) {
        let owned = (income[RENTS] + income[SHARES]) as f64;
        // Divided among them and those who come after.
        let each = owned / (grown as f64 / 2.0 + 1.0) * 0.5;
        let pay = couple(ctx, town, trade.index()).max(1e-9);
        if luck.happens(each / (each + pay)) {
            return (from.lives, None);
        }
    }
    // And so do the children of a farm, as long as it can be divided. The others hire out.
    if from.lives == LivesOn::Land && from.trade.is_none() && Some(trade) == ctx.kit.field && luck.happens(farm) { return (LivesOn::Land, None); }
    (ctx.kit.lives(Some(trade)), Some(trade))
}

/// Once a year or so a group thinks further ahead than the next wage.
pub(crate) fn think_ahead(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) {
    let years = (ctx.day - g.days.thought).max(1) as f64 / rate::YEAR;
    g.days.thought = ctx.day;
    if g.kind.lives == LivesOn::Study { return; }
    plan_school(ctx, town, g);
    hand_down(ctx, g, out);
    if !live_on_own(ctx, town, g, out) {
        rest_at_last(ctx, town, g, years, out);
        change_trade(ctx, town, g, years, out);
    }
    g.tidy();
}

/// How long to keep children at school, and how many to have: one choice from one purse
/// ([`crate::couples::plan`]). Here every length of school is weighed for one child: what it can
/// become with it, less what it costs, in fees and in the wage the child does not bring home. The
/// schooling is no more than the family can spare, and seldom less than its parents had.
///
/// What it can spare follows from what it really buys, beside a bare living and beside what
/// its people had as children. Today's price of the cheapest loaf has no say: a dear year
/// would otherwise take the children out of school, and a cheap one would fill it.
fn plan_school(ctx: &Ctx, town: &Town, g: &mut Group) {
    let patience = g.temper.patience().max(0.01);
    // Where nobody teaches, what it would cost if somebody did: they go on wishing for it, and ask.
    let price = |age: f64| town.shelf.school(ctx.kit, level(ctx, age));
    let common = ctx.kit.common.map_or(0.0, |t| town.trades[t.index()].pay[MEN]);
    // What a year at this age costs, or None where nobody could teach it.
    let year = |age: f64| -> Option<f64> {
        let free = paid(town, age);
        let fees = if free >= 1.0 { 0.0 } else { price(age)? * ctx.given(&SCHOOL_MONTHS) * (1.0 - free) };
        // As much as it is strong for its age, where there is work to be found.
        let earns = if age < town.times.work_from { 0.0 } else { common * ctx.ages.does(age, 0.5) };
        Some(fees + earns)
    };
    let from = ctx.given(&SCHOOL_FROM);
    let spare = can_spare(ctx, g);
    let mut kinds: Vec<Schooling> = Vec::with_capacity(19);
    // Pounds a child has cost by then, at its first day of school, and simply added up.
    let (mut spent, mut costs) = (0.0, 0.0);
    let mut can = 0.0;
    for s in 0..=18 {
        let had = s as f64;
        let start = f64::max(from + had, ctx.given(&TAKES_UP_AT));
        let gives = (0..ctx.kit.trades.len())
            .filter(|&t| ctx.kit.trades[t].school - ctx.kit.trades[t].study <= had)
            .map(|t| worth(ctx, town, t, start, had, patience))
            .fold(0.0, f64::max)
            * maths::discount(patience, start - from);
        kinds.push(Schooling { to: from + had, gives: gives - spent, costs: costs / crate::couples::GROWN });
        can = had;
        let Some(next) = year(from + had + 0.5) else { break };
        spent += next * maths::discount(patience, had);
        costs += next;
    }
    let best = crate::couples::plan(ctx, town, g, &kinds, spare) - from;
    // Seldom less than the parents had: as much, where the family can spare what that costs, whatever it
    // brings; and where it cannot, some of it. If every generation gave a tenth less than it was given nobody
    // could read after a century, rich or poor.
    let theirs = g.kids.iter().filter(|k| (from..from + g.means.school as f64).contains(&ctx.age(k.born))).map(|k| (k.n[0] + k.n[1]) as f64).sum::<f64>();
    let costs = theirs * ctx.given(&SCHOOL_MONTHS) * price(from).unwrap_or(0.0);
    let bears = if costs > 0.0 { (spare / costs).min(1.0) } else { 1.0 };
    let wish = f64::max(best, g.means.school as f64 * maths::lerp(ctx.given(&AS_PARENTS), 1.0, bears)).min(can);
    let to = f64::max(from + wish, town.times.school_to);
    // Habits of a family change over some years.
    let step = if g.habits.school_to == 0.0 { 1.0 } else { 0.5 };
    g.habits.school_to += ((to - g.habits.school_to as f64) * step) as f32;
}

/// Grown people whose trade pays badly take up another, the young sooner than the old, and
/// what is learnt in weeks sooner than what takes years.
///
/// A farm of one's own is one of these changes ([`crate::farms`]), with two things beside what it would bring: what stands and grazes on it has to be paid for, and it is his to sell
/// when he leaves it again. Whoever farms already counts that too when he thinks of a trade.
fn change_trade(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    let age = g.mean_age(ctx.now);
    if age > ctx.given(&RESTS_FROM) {
        return;
    }
    let patience = g.temper.patience().max(0.01);
    let left = (ctx.given(&RESTS_FROM) - age).max(1.0);
    let homes = g.homes().max(1e-6);
    // Whoever leaves the land can have in coin today what he has in beasts and corn, and not when he is old.
    let sells = crate::farms::each_has(ctx, g).min(crate::stakes::to_spare(ctx.look.givens, g, 0.0).coin / homes) * (1.0 - maths::discount(patience, left));
    let now = match g.kind.trade {
        Some(t) => couple(ctx, town, t.index()) * maths::annuity(patience, left),
        // Whoever lives on what they own goes to work when it no longer feeds them.
        None => g.yearly() / homes * maths::annuity(patience, left),
    };
    // The pull grows with the gain, and levels off.
    let pull = |worth: f64| { let gain = (worth / now.max(1e-9) - 1.0 - ctx.given(&CHANGE_COSTS)).max(0.0); crate::shelf::cube(gain / (1.0 + gain)) };
    let mut gains: Vec<f64> = (0..ctx.kit.trades.len())
        .map(|t| {
            let kit = &ctx.kit.trades[t];
            // Nobody with a family goes back to a university.
            let studied = g.kind.trade.is_some_and(|t| ctx.kit.trade(t).study > 0.0);
            if g.kind.trade == Some(TradeId::new(t)) || kit.school > g.means.school as f64 + 0.5 || (kit.study > 0.0 && !studied) || (kit.work > 2.0 && age > ctx.given(&TOO_OLD)) {
                return 0.0;
            }
            let worth = worth(ctx, town, t, age, g.means.school as f64, patience);
            pull(if worth > 0.0 && ctx.kit.lives(Some(TradeId::new(t))) != LivesOn::Land { worth + sells } else { worth })
        })
        .collect();
    // The last of them is a farm of one's own. Whoever has a shop does not leave it for one.
    let farms = g.kind.lives == LivesOn::Land && g.kind.trade.is_none();
    let farm = crate::farms::beginning(ctx, town, g).filter(|_| !farms && g.holds.shops.is_empty() && crate::roofs::in_time(ctx, town, g));
    let learns = ctx.kit.field.filter(|t| g.kind.trade != Some(*t)).map_or(0.0, |t| ctx.kit.trade(t).work / town.trades[t.index()].speed.max(0.1));
    gains.push(farm.map_or(0.0, |f| if f.able > 0.0 { pull(over_a_life(ctx, f.pays, learns, age, patience) - f.needs * (1.0 - maths::discount(patience, left))) } else { 0.0 }));
    let luck = ctx.luck(g.key, "change trade");
    let Some(t) = luck.nth(0).pick(&gains) else { return };
    let farm = farm.filter(|_| t == ctx.kit.trades.len());
    let pull = maths::cbrt(gains[t]);
    // Nor do they linger over it when they have thought of it.
    let years = if g.means.hungry_months > 0.5 { years.max(0.5) } else { years };
    let a_year = ctx.given(&CHANGES) * pull * years;
    // Of all who would, those go who can pay for what is on it.
    let able = farm.map_or(1.0, |f| f.able);
    let (grown, kids) = g.take(ctx.now, |age| able * a_year / (1.0 + a_year) * (1.25 - maths::ease(22.0, 55.0, age)), true, luck.nth(1));
    if grown.is_empty() {
        return;
    }
    if crate::watch::on() && (farm.is_some() || ctx.kit.trades.get(t).is_some_and(|_| ctx.kit.lives(Some(TradeId::new(t))) == LivesOn::Land)) && g.kind.lives != LivesOn::Land {
        // For `iso-run livings`: what they reckoned with.
        let n = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64;
        let able_hours = (g.sums.able.own + g.sums.able.other) as f64;
        let to = if farm.is_some() { "a farm of their own" } else { "hire on the land" };
        let brings = farm.map_or_else(|| couple(ctx, town, t), |f| f.pays);
        crate::watch::why(&format!("from {} to {to}", crate::watch::living(g.kind.lives, g.kind.trade)), n, &[if able_hours > 0.0 { g.idle() / able_hours } else { 0.0 }, now / maths::annuity(patience, left), brings, farm.map_or(0.0, |f| f.needs), g.sums.last_coin.to_f64() / homes, age, g.means.skill as f64]);
    }
    if let Some(f) = farm {
        // They are the ones who had most put by, and bring along what they have to pay.
        let n = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64;
        let brings = Coin::from_f64(f.needs * n / (g.grown_ups() as f64 + n).max(1.0) * (g.homes() + n / 2.0).max(1.0)).min(g.sums.last_coin.at_least_none().share(0.9));
        g.sums.last_coin -= brings;
        let knows_it = if g.kind.trade == ctx.kit.field { (g.means.skill as f64).max(ctx.given(&NEW_HAND)) } else { ctx.given(&NEW_HAND) };
        goes_to(ctx, town, g, Kind { lives: LivesOn::Land, trade: None, ..g.kind }, knows_it, grown, kids, brings, out);
        return;
    }
    let knows_it = if ctx.kit.trades[t].quick { ctx.given(&NEW_HAND) } else { ctx.given(&NEW_LEARNER) };
    into_trade(ctx, town, g, TradeId::new(t), knows_it, grown, kids, out);
}

/// Some of a group live by another trade from now on, with their children and their part of the purse.
#[allow(clippy::too_many_arguments)]
fn into_trade(ctx: &Ctx, town: &Town, g: &mut Group, t: TradeId, knows_it: f64, grown: Vec<Cell>, kids: Vec<Kid>, out: &mut Out) {
    goes_to(ctx, town, g, Kind { lives: ctx.kit.lives(Some(t)), trade: Some(t), ..g.kind }, knows_it, grown, kids, Coin::NONE, out);
}

/// They live otherwise from now on. `brings` is coin that they have beside their part of the purse.
#[allow(clippy::too_many_arguments)]
fn goes_to(ctx: &Ctx, town: &Town, g: &mut Group, to: Kind, knows_it: f64, grown: Vec<Cell>, kids: Vec<Kid>, brings: Coin, out: &mut Out) {
    let share = part_of(&grown, g);
    let coin = g.sums.last_coin.at_least_none().share(share);
    g.sums.last_coin -= coin;
    // Whoever goes on living from the land takes his field and his cow along. Others are paid for them, and keep what nobody pays for.
    let (paid, ground) = if to.lives == LivesOn::Land { (Coin::NONE, if ctx.look.board.holds(g.id).is_some() { share as f32 } else { 0.0 }) } else { crate::farms::leaves(ctx, g, share, true) };
    let coin = coin + paid + brings;
    let (income, rent) = (g.sums.part_income(&EARNED, share), g.sums.rent * share as f32);
    // Nobody leaves his own house because he works at something else.
    let houses = some_houses(ctx, g, [0.0, share], ctx.luck(g.key, "they stay in their house").nth(to.trade.map_or(-1, |t| t.0 as i64)));
    out.passes.push(Pass { grown, kids, skill: knows_it as f32, learnt: knows(ctx, town, to.trade), coin, houses, ground, income, rent, ..Pass::from(g, to, PassWhy::ChangedTrade) });
}

/// Those of a group who read best and are asked to grow into a trade that nobody left here has learnt
/// ([`crate::working::calls`]): the first teachers of a town. They begin at a learner's pay and learn it at
/// their desk.
pub(crate) fn called(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) {
    let me = g.id;
    for (n, c) in town.called.iter().enumerate().filter(|(_, c)| c.group == me) {
        let part = (c.n as f64 / g.grown_ups().max(1) as f64).min(0.5);
        let years = 2.0 * ctx.kit.trade(c.trade).work;
        let (grown, kids) = g.take(ctx.now, |age| if age + years < ctx.given(&RESTS_FROM) { part } else { 0.0 }, true, ctx.luck(g.key, "asked to learn a trade").nth(n as i64));
        if !grown.is_empty() { into_trade(ctx, town, g, c.trade, 0.0, grown, kids, out); }
    }
}

/// Which part of a group's grown people those are who have just left it.
fn part_of(went: &[Cell], g: &Group) -> f64 {
    let n: u32 = went.iter().map(|c| c.n[0] + c.n[1]).sum();
    n as f64 / (g.grown_ups() + n).max(1) as f64
}

/// Of the people of an old country who live by their work and have come to an age, the part that has stopped by then, year by year by the same rule
/// ([`rest_at_last`]): with a pension from the age on which the law gives one, and before that as people stop who have put nothing by.
/// The plan of the first day once had nobody at rest: 19 of 187,700 in 1750 and 342 of 870,200 in 1990, where 41,900 stopped within the
/// year whom it had counted as hands.
pub(crate) fn rests_by(ctx: &Ctx, town: &Town, age: f64) -> f64 {
    let (from, pension) = (ctx.given(&TIRES_FROM), town.times.pension_age);
    let mut works = 1.0;
    for a in (from as i32..=age as i32).map(f64::from) {
        let goes = if pension.is_some_and(|p| a >= p) { ctx.given(&PENSIONED) } else { let r = maths::ease(from, 80.0, a) * ctx.given(&RESTS_ANYHOW); r / (1.0 + r) };
        works *= 1.0 - goes;
    }
    1.0 - works
}

/// The old stop working when they can live without it, or when nobody wants them. They go
/// on living in the town, on what they have put by, a pension, their children or the parish.
///
/// Each by his own age: in a small trade old and young have one purse, and on the mean such a group is forty for ever. Whoever lives on what he owns has no work to
/// stop. He keeps it until he dies, and then it goes to his heirs ([`hand_down`]).
fn rest_at_last(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    if matches!(g.kind.lives, LivesOn::Savings | LivesOn::Property | LivesOn::Business) { return; }
    let tires = ctx.given(&TIRES_FROM);
    let Some(born) = mean_birth(g.grown.iter().filter(|c| ctx.now - c.born as f64 - 0.5 >= tires)) else { return };
    let bare = (town.plain_living() * mouths(g)).max(1e-9);
    let still = (ctx.given(&LIVES_TILL) - (ctx.now - born)).max(4.0);
    // He counts on what goes with him, coin and what he is given. Rents and shares stay with those who go on ([`EARNED`]).
    let has = (g.sums.income[RELIEF] as f64 + g.sums.last_coin.to_f64() / still) / (bare * ctx.given(&RESTS_ON));
    let must = ctx.given(&RESTS_ANYHOW);
    let can = must + (1.0 - must) * has.min(1.0);
    let (pension, pensioned) = (town.times.pension_age, ctx.given(&PENSIONED));
    let share = |age: f64| {
        if pension.is_some_and(|p| age >= p) {
            return pensioned;
        }
        let a_year = maths::ease(tires, 80.0, age) * can * years;
        a_year / (1.0 + a_year)
    };
    let (grown, kids) = g.take(ctx.now, share, true, ctx.luck(g.key, "rest at last"));
    if grown.is_empty() {
        return;
    }
    let share = part_of(&grown, g);
    crate::shop::left_behind(ctx, g, share, "rests", out);
    let coin = g.sums.last_coin.at_least_none().share(share);
    g.sums.last_coin -= coin;
    // Whoever can no longer work his field has something for it to live on, and what nobody pays for he keeps.
    let (paid, ground) = crate::farms::leaves(ctx, g, share, true);
    let coin = coin + paid;
    // Their wages end with their work. What the parish or their children gave them goes on.
    let mut income = g.sums.part_income(&EARNED, share);
    (income[WAGES], income[SALES]) = (0.0, 0.0);
    let rent = g.sums.rent * share as f32;
    let to = Kind { lives: LivesOn::Savings, trade: None, ..g.kind };
    // Whoever has a house of his own in the street grows old in it.
    let houses = some_houses(ctx, g, [0.0, share], ctx.luck(g.key, "they stay in their house"));
    out.passes.push(Pass { grown, kids, skill: 0.0, learnt: [0.0; 2], coin, houses, ground, income, rent, ..Pass::from(g, to, PassWhy::Rests) });
}

/// Those whose shares, ground or houses would keep a home well by themselves stop hiring
/// themselves out: a firm's founders become a class of their own. True if somebody did.
fn live_on_own(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) -> bool {
    if !matches!(g.kind.lives, LivesOn::Land | LivesOn::Shopwork | LivesOn::Office) {
        return false;
    }
    let owned = (g.sums.income[RENTS] + g.sums.income[SHARES]) as f64;
    let Some(t) = g.kind.trade else { return false };
    // A living clearly better than the trade gives, for so many homes.
    let each = f64::max(couple(ctx, town, t.index()) * ctx.given(&LIVES_WELL), town.plain_living() * ctx.given(&HOME_EATS) * 2.0).max(1e-9);
    let homes = f64::min(owned / each, g.homes() * 0.5);
    if homes < 2.0 {
        return false;
    }
    let books = ctx.look.books;
    let mut deals = Vec::new();
    let mut firm = false;
    for id in books.is_owed(g.party()) {
        let terms = &books.deal(id).terms;
        // Whoever has a shop is in it, however well it goes: he hires a hand more and looks in ([`crate::shop`]).
        if can_pass(terms) && !g.holds.shops.iter().any(|s| s.deal == id) {
            firm |= matches!(terms, Terms::Owned { of: Party::Firm(_) | Party::Bank(_) | Party::Project(_), .. });
            deals.push((id, 1.0));
        }
    }
    let luck = ctx.luck(g.key, "live on their own");
    let part = homes / g.homes();
    // Those who stay keep the roof over them.
    let houses = some_houses(ctx, g, [1.0, part], luck);
    if deals.is_empty() && houses.is_empty() {
        return false;
    }
    let (grown, kids) = g.take(ctx.now, |_| part, true, luck);
    if grown.is_empty() {
        return false;
    }
    let lives = if firm { LivesOn::Business } else { LivesOn::Property };
    let coin = g.sums.last_coin.at_least_none().share(part);
    g.sums.last_coin -= coin;
    // All that is owned goes with them, and no wage.
    let income = g.sums.part_income(&[RENTS, SHARES], 1.0);
    g.sums.part_income(&[WAGES, SALES], part);
    let rent = g.sums.rent * part as f32;
    let to = Kind { lives, trade: None, ..g.kind };
    out.passes.push(Pass { grown, kids, skill: 0.0, learnt: [0.0; 2], coin, deals, houses, income, rent, ..Pass::from(g, to, PassWhy::LivesOnOwn) });
    true
}

/// How a woman's pay and a man's differ here and why, for the card: strength, the places that are kept for men, and
/// trades that are closed to her.
pub(crate) fn pay_gap(ctx: &Ctx, town: &Town, trade: TradeId) -> [f64; 3] {
    let t = ctx.kit.trade(trade);
    [crate::hours::by_strength(ctx, t.strength), crate::hours::let_do(ctx, town, 30.0), if open_to_women(town, t) { 1.0 } else { ctx.given(&LET_IN) }]
}
