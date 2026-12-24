//! School, trades, and what people make of themselves.
//!
//! What can be written down is learnt at school, and it opens the trades that ask for it.
//! The rest is learnt beside somebody who does it, only where there is such work, and it
//! fades in those who stop.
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
use crate::group::{Cell, Group, Kid, Kind, MEN, RENTS, SALES, SHARES, WAGES, WOMEN};
use crate::kit::TradeKit;
use crate::passing::{EARNED, Pass, PassWhy, can_pass, hand_down, some_houses};
use crate::purse::mouths;
use crate::town::{Ages, Ctx, Out, Town, TradeNow};
use crate::working::effect;
use base::*;
use board::LivesOn;
use books::Terms;

/// The share of a pupil's school that somebody else pays for. A council counts only places
/// that all pay for, as a share of the children there are.
fn paid(town: &Town, age: f64) -> f64 {
    if age < town.times.school_to {
        town.schools
    } else if age >= 18.0 {
        town.times.university_paid
    } else {
        0.0
    }
}

/// What the time since the last count has taught everybody.
pub(crate) fn grow(ctx: &Ctx, town: &Town, g: &mut Group, years: f64) {
    // What was bought of the schooling that was wanted.
    let asked = g.school_need as f64 * years;
    if asked > 0.0 {
        Group::glide(&mut g.school_got, (g.school_had as f64 / asked).min(1.0), 2.0);
    }
    g.school_had = 0.0;
    let (bought, parents) = (g.school_got as f64, g.school as f64);
    let (from, months) = (ctx.given(&SCHOOL_FROM), ctx.given(&SCHOOL_MONTHS));
    let mut need = 0.0;
    for k in &mut g.kids {
        let age = ctx.age(k.born);
        if (from..g.school_to as f64).contains(&age) {
            let free = paid(town, age);
            // Parents who can read teach their own a little where there is no school.
            let home = if (k.school as f64) < parents { ctx.given(&HOME_TEACHES) + ctx.given(&LIBRARY_TEACHES) * town.library } else { 0.0 };
            k.school += (years * f64::max(free + (1.0 - free) * bought, home)) as f32;
            need += (k.n[0] + k.n[1]) as f64 * months * (1.0 - free);
        }
        if let Some(t) = k.trade {
            let now = &town.trades[t.index()];
            // Learnt by doing it, so only where there is work of the kind.
            let place = if now.jobs > 0.0 || now.short > 0.0 { 1.0 } else { ctx.given(&WITHOUT_WORK) };
            // Whoever came with too little school for it learns to write and to reckon at the same
            // desk: a clerk's boy, a surgeon's apprentice, one who helps the curate with the small ones.
            let letters = if ctx.kit.trade(t).school > k.school as f64 + 1.0 { ctx.given(&LETTERS_BESIDE) } else { 0.0 };
            k.school += (years * letters) as f32;
            k.learnt += (years * now.speed * place * (1.0 - letters)) as f32;
        }
    }
    g.school_need = need as f32;

    // The grown get better while they work at it, and rusty when they do not.
    if let Some(t) = g.kind.trade {
        let work = ctx.kit.trade(t).work.max(0.1);
        // A smith at his own bench is at work as well.
        let bench = g.bench.as_ref().filter(|b| b.trade == Some(t)).map_or(0.0, |b| b.hours as f32 / books::WORKING_DAYS as f32);
        let at_work = if g.able.own > 0.0 { (1.0 - (g.free()[0] - bench) / g.able.own).clamp(0.0, 1.0) as f64 } else { 0.0 };
        let up = at_work * (years * town.trades[t.index()].speed / work).min(1.0) * (1.0 - g.skill as f64);
        let down = (1.0 - at_work) * years * ctx.given(&SKILL_FADES) * g.skill as f64;
        g.skill = (g.skill as f64 + up - down).clamp(0.0, 1.0) as f32;
    }

    // At fourteen, or when school is over, each takes up a trade.
    let starts = f64::max(ctx.given(&TAKES_UP_AT), g.school_to as f64);
    if g.kids.iter().any(|k| k.trade.is_none() && ctx.age(k.born) >= starts) {
        let kids = std::mem::take(&mut g.kids);
        for (i, k) in kids.into_iter().enumerate() {
            if k.trade.is_some() || ctx.age(k.born) < starts {
                g.kids.push(k);
            } else {
                take_up(ctx, town, g, k, i as i64);
            }
        }
    }
}

/// What two people who live by a trade have in a year: he works at it, and she too where it
/// is open to her, or else at whatever pays her best of the work that anybody can do.
fn couple(ctx: &Ctx, town: &Town, t: usize) -> f64 {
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

/// What a trade is worth today to somebody of this age with so much school: its pay over a
/// working life, less the years of waiting, by this family's own patience.
fn worth(ctx: &Ctx, town: &Town, t: usize, age: f64, school: f64, patience: f64) -> f64 {
    let (kit, now): (&TradeKit, &TradeNow) = (&ctx.kit.trades[t], &town.trades[t]);
    let study = (kit.school - school).max(0.0);
    let wait = study + kit.work / now.speed.max(0.1);
    let life = ctx.given(&RESTS_FROM) - age - wait;
    if life <= 0.0 {
        return 0.0;
    }
    let pay = couple(ctx, town, t);
    let learner = ctx.given(&LEARNER) * pay * maths::annuity(patience, kit.work) * maths::discount(patience, study);
    pay * maths::annuity(patience, life) * maths::discount(patience, wait) + learner
}

/// How strongly each trade draws children of this group who have had so much school.
fn draws(ctx: &Ctx, town: &Town, g: &Group, age: f64, school: f64) -> Vec<f64> {
    let patience = g.habit.patience.max(0.01);
    let mut worths: Vec<f64> = (0..ctx.kit.trades.len())
        .map(|t| {
            let kit = &ctx.kit.trades[t];
            let ours = g.kind.trade.or(if g.kind.lives == LivesOn::Land { ctx.kit.field } else { None }) == Some(TradeId::new(t));
            // The school has to be behind them, but for what is learnt by the way; or there has to be
            // somebody here who lives by it and takes them on. So a country without a school has
            // clerks and teachers all the same, and when it wants schools there is who can teach.
            if kit.school > school + 1.0 && town.trades[t].hands <= 0.0 {
                return 0.0;
            }
            let mut w = worth(ctx, town, t, age, school, patience);
            if ours {
                // They grew up beside it: half learnt, and known to whoever hires.
                w *= 1.0 + ctx.given(&FOLLOWS);
            } else if (!town.times.trade_open || town.times.union >= 2.0) && kit.work >= 2.0 && !kit.at_home {
                w *= ctx.given(&KEPT_OUT);
            }
            w
        })
        .collect();
    let best = worths.iter().copied().fold(0.0, f64::max);
    if best > 0.0 {
        let sharp = ctx.given(&CHOOSES);
        for w in &mut worths {
            *w = if *w > 0.0 { maths::exp(sharp * (*w / best - 1.0)) } else { 0.0 };
        }
    }
    worths
}

/// Children of one year part into trades. Girls part as boys do: most will marry within
/// their own kind of household, and what they may learn themselves is counted in
/// [`knows`].
fn take_up(ctx: &Ctx, town: &Town, g: &mut Group, kid: Kid, nth: i64) {
    let luck = ctx.luck(g.key, "take up a trade").nth(nth);
    let draws = draws(ctx, town, g, ctx.age(kid.born), kid.school as f64);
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
        g.kids.push(Kid { trade: g.other, ..kid });
        return;
    }
    for (t, n) in into.into_iter().enumerate().filter(|(_, n)| *n != [0, 0]) {
        let trade = Some(TradeId::new(t));
        // A child of the trade has watched it for years.
        let learnt = if trade == g.kind.trade { ctx.kit.trades[t].work * ctx.given(&WATCHED) } else { 0.0 };
        g.kids.push(Kid { n, trade, learnt: learnt as f32, ..kid });
    }
}

/// How somebody lives who leaves home with a trade. The children of owners stay owners as
/// long as there is enough for them; the more of them there are, the more go to work.
pub(crate) fn lives_like(ctx: &Ctx, town: &Town, from: Kind, trade: TradeId, income: [f32; 5], grown: u32, luck: Chance) -> (LivesOn, Option<TradeId>) {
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
    if from.lives == LivesOn::Land && from.trade.is_none() && Some(trade) == ctx.kit.field {
        let each = income[SALES] as f64 / (grown as f64 / 2.0 + 1.0) * 0.5;
        let pay = couple(ctx, town, trade.index()).max(1e-9);
        if luck.happens(each / (each + pay)) { return (LivesOn::Land, None); }
    }
    (ctx.kit.lives(Some(trade)), Some(trade))
}

/// Once a year or so a group thinks further ahead than the next wage.
pub(crate) fn think_ahead(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) {
    let years = (ctx.day - g.thought).max(1) as f64 / calendar::DAYS_IN_YEAR as f64;
    g.thought = ctx.day;
    plan_school(ctx, town, g);
    hand_down(ctx, g, out);
    if !live_on_own(ctx, town, g, out) {
        rest_at_last(ctx, town, g, years, out);
        change_trade(ctx, town, g, years, out);
    }
    g.tidy();
}

/// How long to keep children at school: until another year would cost more, in fees and in
/// the wage the child does not bring home, than it adds to what it can become; no more than
/// the family can spare, and seldom less than its parents had.
///
/// What it can spare follows from what it really buys, beside a bare living and beside what
/// its people had as children. Today's price of the cheapest loaf has no say: a dear year
/// would otherwise take the children out of school, and a cheap one would fill it.
fn plan_school(ctx: &Ctx, town: &Town, g: &mut Group) {
    let patience = g.habit.patience.max(0.01);
    let price = ctx.kit.schooling.and_then(|h| town.shelf.price(h as usize));
    let common = ctx.kit.common.map_or(0.0, |t| town.trades[t.index()].pay[MEN]);
    // What a year at this age costs, or None where there is no school to go to.
    let year = |age: f64| -> Option<f64> {
        let free = paid(town, age);
        let fees = if free >= 1.0 { 0.0 } else { price? * ctx.given(&SCHOOL_MONTHS) * (1.0 - free) };
        let earns = if age < town.times.work_from { 0.0 } else { common * ctx.given(&CHILD_EARNS) * Ages::at(&ctx.ages.works, age) };
        Some(fees + earns)
    };
    let from = ctx.given(&SCHOOL_FROM);
    // Children in each year of age, on the mean of all who could be at school.
    let ages = 20.0 - from;
    let at_school = g.kids.iter().filter(|k| (from..20.0).contains(&ctx.age(k.born))).map(|k| (k.n[0] + k.n[1]) as f64).sum::<f64>() / ages.max(1.0);
    let spare = g.net() * (1.0 - 1.0 / (g.life as f64).max(1.0)) * ctx.given(&SCHOOL_SHARE) * maths::pow(g.better(), ctx.given(&HOPE_BENDS));
    let (mut best, mut most) = (0.0, f64::MIN);
    let (mut spent, mut burden) = (0.0, 0.0);
    let mut can = 0.0;
    for s in 0..=18 {
        let had = s as f64;
        let start = f64::max(from + had, ctx.given(&TAKES_UP_AT));
        let gives = (0..ctx.kit.trades.len())
            .filter(|&t| ctx.kit.trades[t].school <= had)
            .map(|t| worth(ctx, town, t, start, had, patience))
            .fold(0.0, f64::max)
            * maths::discount(patience, start - from);
        if gives - spent > most {
            (best, most) = (had, gives - spent);
        }
        can = had;
        let Some(costs) = year(from + had + 0.5) else { break };
        burden += costs * at_school;
        if burden > spare && costs > 0.0 {
            break;
        }
        spent += costs * maths::discount(patience, had);
    }
    let wish = f64::max(best, g.school as f64 * ctx.given(&AS_PARENTS)).min(can);
    let to = f64::max(from + wish, town.times.school_to);
    // Habits of a family change over some years.
    let step = if g.school_to == 0.0 { 1.0 } else { 0.5 };
    g.school_to += ((to - g.school_to as f64) * step) as f32;
}

/// Grown people whose trade pays badly take up another, the young sooner than the old, and
/// what is learnt in weeks sooner than what takes years.
fn change_trade(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    let age = g.mean_age(ctx.now);
    if age > ctx.given(&RESTS_FROM) {
        return;
    }
    let patience = g.habit.patience.max(0.01);
    let left = (ctx.given(&RESTS_FROM) - age).max(1.0);
    let homes = g.homes().max(1e-6);
    let now = match g.kind.trade {
        Some(t) => couple(ctx, town, t.index()) * maths::annuity(patience, left),
        // Whoever lives on what they own goes to work when it no longer feeds them.
        None => g.yearly() / homes * maths::annuity(patience, left),
    };
    let gains: Vec<f64> = (0..ctx.kit.trades.len())
        .map(|t| {
            let kit = &ctx.kit.trades[t];
            if g.kind.trade == Some(TradeId::new(t)) || kit.school > g.school as f64 + 0.5 || (kit.work > 2.0 && age > ctx.given(&TOO_OLD)) {
                return 0.0;
            }
            let gain = worth(ctx, town, t, age, g.school as f64, patience) / now.max(1e-9) - 1.0 - ctx.given(&CHANGE_COSTS);
            // The pull grows with the gain, and levels off.
            crate::shelf::cube(gain.max(0.0) / (1.0 + gain.max(0.0)))
        })
        .collect();
    let luck = ctx.luck(g.key, "change trade");
    let Some(t) = luck.nth(0).pick(&gains) else { return };
    let pull = maths::cbrt(gains[t]);
    // Nor do they linger over it when they have thought of it.
    let years = if g.hungry_months > 0.5 { years.max(0.5) } else { years };
    let a_year = ctx.given(&CHANGES) * pull * years;
    let (grown, kids) = g.take(ctx.now, |age| a_year / (1.0 + a_year) * (1.25 - maths::ease(22.0, 55.0, age)), true, luck.nth(1));
    if grown.is_empty() {
        return;
    }
    let share = part_of(&grown, g);
    let trade = Some(TradeId::new(t));
    let coin = g.last_coin.at_least_none().share(share);
    g.last_coin -= coin;
    let knows_it = if ctx.kit.trades[t].quick { ctx.given(&NEW_HAND) } else { ctx.given(&NEW_LEARNER) };
    let (income, rent) = (g.part_income(&EARNED, share), g.rent * share as f32);
    let to = Kind { lives: ctx.kit.lives(trade), trade, ..g.kind };
    out.passes.push(Pass { grown, kids, skill: knows_it as f32, learnt: knows(ctx, town, trade), coin, income, rent, ..Pass::from(g, to, PassWhy::ChangedTrade) });
}

/// Which part of a group's grown people those are who have just left it.
fn part_of(went: &[Cell], g: &Group) -> f64 {
    let n: u32 = went.iter().map(|c| c.n[0] + c.n[1]).sum();
    n as f64 / (g.grown_ups() + n).max(1) as f64
}

/// The old stop working when they can live without it, or when nobody wants them. They go
/// on living in the town, on what they have put by, a pension, their children or the parish.
fn rest_at_last(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    if g.kind.lives == LivesOn::Savings || g.mean_age(ctx.now) < ctx.given(&TIRES_FROM) {
        return;
    }
    let age = g.mean_age(ctx.now);
    let bare = (town.plain_living() * mouths(g)).max(1e-9);
    let still = (ctx.given(&LIVES_TILL) - age).max(4.0);
    let has = (g.unearned() + g.last_coin.to_f64() / still) / (bare * ctx.given(&RESTS_ON));
    let must = ctx.given(&RESTS_ANYHOW);
    let can = must + (1.0 - must) * has.min(1.0);
    let (pension, pensioned) = (town.times.pension_age, ctx.given(&PENSIONED));
    let share = |age: f64| {
        if pension.is_some_and(|p| age >= p) {
            return pensioned;
        }
        let a_year = maths::ease(ctx.given(&TIRES_FROM), 80.0, age) * can * years;
        a_year / (1.0 + a_year)
    };
    let (grown, kids) = g.take(ctx.now, share, true, ctx.luck(g.key, "rest at last"));
    if grown.is_empty() {
        return;
    }
    let share = part_of(&grown, g);
    let coin = g.last_coin.at_least_none().share(share);
    g.last_coin -= coin;
    // Their wages end with their work. What the parish or their children gave them goes on.
    let mut income = g.part_income(&EARNED, share);
    (income[WAGES], income[SALES]) = (0.0, 0.0);
    let rent = g.rent * share as f32;
    let to = Kind { lives: LivesOn::Savings, trade: None, ..g.kind };
    out.passes.push(Pass { grown, kids, skill: 0.0, learnt: [0.0; 2], coin, income, rent, ..Pass::from(g, to, PassWhy::Rests) });
}

/// Those whose shares, ground or houses would keep a home well by themselves stop hiring
/// themselves out: a firm's founders become a class of their own. True if somebody did.
fn live_on_own(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) -> bool {
    if !matches!(g.kind.lives, LivesOn::Land | LivesOn::Shopwork | LivesOn::Office) {
        return false;
    }
    // What others owe them cannot be handed on, so the interest on it stays with the rest.
    let lends = g.lends.min(g.income[SHARES]);
    let owned = (g.income[RENTS] + g.income[SHARES] - lends) as f64;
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
        if can_pass(terms) {
            firm |= matches!(terms, Terms::Owned { of: Party::Firm(_) | Party::Bank(_) | Party::Project(_), .. });
            deals.push(id);
        }
    }
    let luck = ctx.luck(g.key, "live on their own");
    let houses = some_houses(ctx, g, 1.0, luck);
    if deals.is_empty() && houses.is_empty() {
        return false;
    }
    let part = homes / g.homes();
    let (grown, kids) = g.take(ctx.now, |_| part, true, luck);
    if grown.is_empty() {
        return false;
    }
    let lives = if firm { LivesOn::Business } else { LivesOn::Property };
    let coin = g.last_coin.at_least_none().share(part);
    g.last_coin -= coin;
    // All that is owned goes with them, and no wage.
    let mut income = g.part_income(&[RENTS, SHARES], 1.0);
    income[SHARES] -= lends;
    g.income[SHARES] += lends;
    g.part_income(&[WAGES, SALES], part);
    let rent = g.rent * part as f32;
    let to = Kind { lives, trade: None, ..g.kind };
    out.passes.push(Pass { grown, kids, skill: 0.0, learnt: [0.0; 2], coin, deals, houses, income, rent, ..Pass::from(g, to, PassWhy::LivesOnOwn) });
    true
}

/// How a woman's pay and a man's differ here and why, for the card: strength, hours, and
/// trades that are closed to her.
pub(crate) fn pay_gap(ctx: &Ctx, town: &Town, trade: TradeId) -> (f64, f64) {
    let t = ctx.kit.trade(trade);
    (effect(ctx, WOMEN, t.strength), if open_to_women(town, t) { 1.0 } else { ctx.given(&LET_IN) })
}
