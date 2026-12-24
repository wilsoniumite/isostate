//! Births, deaths, and children who leave home.
//!
//! Nobody is told how many children to have. A family weighs how it lives against how its
//! people lived as children, whether there is work, free land and a room to be had, and what
//! a child costs it: food, a bed, school, and hours its mother could have been paid for. That
//! gives the number of children it would like to see grow up. It then has as many as it
//! takes, by what it has seen of children dying. When fewer die, that habit changes only
//! over a generation, and in between a region fills.

use crate::given::*;
use crate::group::{Group, Kid, Kind, MEN, WAGES, WOMEN, decade, whole};
use crate::kit::{FIRST, HIGH_SCHOOL};
use crate::passing::{Pass, PassWhy};
use crate::purse::{heads, mouths};
use crate::town::{Ages, Ctx, Out, Town, Turn};
use crate::{cures, learning, sickness, working};
use base::*;
use board::LivesOn;

/// Counts a group's people again: who died, who was born, who has learnt what, who left.
/// Each group on days of its own, about once in two months.
pub(crate) fn count(ctx: &Ctx, town: &mut Town, g: &mut Group, out: &mut Out) {
    let years = (ctx.day - g.counted).max(1) as f64 / calendar::DAYS_IN_YEAR as f64;
    g.counted = ctx.day;
    let before = g.grown_ups();
    deaths(ctx, town, g, years);
    births(ctx, town, g, years);
    learning::grow(ctx, town, g, years, out);
    leave_home(ctx, town, g, years, out);
    g.tidy();
    let now = g.grown_ups();
    if before > 0 {
        g.died += ((before - now.min(before)) as f32 / before as f32).min(1.0);
    }
    working::hands(ctx, town, g);
    heads(ctx, town, g);
    // However few they are, students are nobody's household but their own.
    let few = if g.kind.lives == LivesOn::Study {
        1.0
    } else if matches!(g.kind.lives, LivesOn::Property | LivesOn::Business) { ctx.given(&FEW_OWNERS) } else { ctx.given(&FEW) };
    if (now as f64) < few {
        out.folds.push(g.id);
    }
}

/// The dangers a group lives with, beside those of its age: for the young, for everybody,
/// for the old, and what kills at any age.
pub(crate) fn dangers(ctx: &Ctx, town: &Town, g: &Group) -> [f64; 4] {
    let times = &town.times;
    let kit = ctx.kit;
    // Food. Well fed is a good deal more than not starving.
    let fed = g.body as f64;
    let thin = ((ctx.given(&WELL_FED) - crate::using::nourished(ctx, g)) / (ctx.given(&WELL_FED) - 1.0)).clamp(0.0, 1.0);
    let starving = if fed < 1.0 { ctx.given(&HUNGER_KILLS) * maths::pow(1.0 - fed, 1.5) } else { 0.0 };
    let food = 1.0 + ctx.given(&THIN) * thin;
    // Warmth: less than twice the least a body can bear.
    let cold = match kit.warmth {
        Some(w) if kit.wants[w].least > 0.0 && g.wants[w].heads > 0.0 => {
            let had = g.wants[w].had as f64 / (kit.wants[w].least * g.wants[w].heads as f64);
            1.0 + ctx.given(&COLD_KILLS) * (1.0 - had / 2.0).clamp(0.0, 1.0)
        }
        _ => 1.0,
    };
    // Crowding: other people's sickness, in the street and in the room. Clean water and
    // drains take most of it away. Whoever lives on the land meets fewer people.
    let among = if g.kind.lives == LivesOn::Land { ctx.given(&COUNTRY_MEETS) } else { 1.0 };
    let street = among * town.crowd / (town.crowd + ctx.given(&CROWDED));
    let to_a_room = g.heads() as f64 / (g.rooms as f64).max(g.heads() as f64 / 8.0).max(1e-6);
    let room = (to_a_room - 1.0).max(0.0) / (to_a_room + 2.0);
    let dirt = sickness::dirt(ctx, town) * crate::hours::lets_in(ctx, g);
    let crowd = 1.0 + ctx.given(&CROWDING_KILLS) * (street * dirt + ctx.given(&ROOM_CROWDS) * room) * times.crowding;
    // Hours of a nurse or a doctor, the first of them the most: somebody who feeds the sick and
    // turns them over. What they know how to do, and everything that is swallowed, stands with
    // the cures.
    let hours = cures::hours_of_care(ctx, g);
    let care = 1.0 - ctx.given(&CARE_SAVES) * hours / (hours + ctx.given(&CARE_HOURS));
    let healed = cures::leaves(ctx, town, g);
    let sick = sickness::kills(ctx, town, g);
    let (grown, old) = (ctx.given(&GROWN_FEEL), ctx.given(&OLD_FEEL));
    [
        times.young * healed[0] * food * cold * crowd * care * sick[0],
        times.grown * healed[1] * (1.0 + grown * (food - 1.0)) * (1.0 + grown * (crowd - 1.0)) * care * sick[1],
        times.old * healed[2] * food * cold * (1.0 + old * (crowd - 1.0)) * care * sick[2],
        starving,
    ]
}

/// Likelihood of dying within a year at an age, as a rate.
fn rate(ages: &Ages, age: f64, d: &[f64; 4]) -> f64 {
    let young = Ages::at(&ages.young, age);
    let old = Ages::at(&ages.old, age);
    // Hunger takes the smallest and the oldest first.
    let weak = if age < 5.0 { ages.weak } else { 1.0 + (ages.weak - 1.0) * maths::ease(50.0, 80.0, age) };
    young * d[0] + ages.grown * d[1] + old * d[2] + d[3] * weak
}

fn deaths(ctx: &Ctx, town: &mut Town, g: &mut Group, years: f64) {
    let danger = dangers(ctx, town, g);
    let luck = ctx.luck(g.key, "death");
    let mut dead = 0u32;
    let mut take = |born: i16, n: &mut [u32; 2], at: i64| {
        let risk = rate(ctx.ages, ctx.age(born), &danger) * years;
        // Never more than there are, however long it has been.
        let share = risk / (1.0 + risk);
        for (sex, n) in n.iter_mut().enumerate() {
            let gone = whole(*n as f64 * share, luck.nth(at * 2 + sex as i64)).min(*n);
            *n -= gone;
            dead += gone;
        }
    };
    for (i, c) in g.grown.iter_mut().enumerate() {
        take(c.born, &mut c.n, i as i64);
    }
    for (i, k) in g.kids.iter_mut().enumerate() {
        take(k.born, &mut k.n, 1000 + i as i64);
    }
    town.counted.add(Turn::Died, dead as f64);
    // The town's usual dangers, for the length of a life here.
    let weight = (g.heads() as f64 / town.face.people.max(1.0)).min(1.0);
    for (r, d) in town.risk.iter_mut().zip(danger) {
        *r += (d - *r) * weight * 0.5;
    }
}

/// Years somebody born today would live if everything stayed as it is.
pub(crate) fn lives_to(ctx: &Ctx, danger: [f64; 4]) -> f64 {
    let (mut alive, mut years) = (1.0, 0.0);
    for age in 0..ctx.ages.young.len() {
        let risk = rate(ctx.ages, age as f64, &danger);
        let next = alive * (1.0 - risk / (1.0 + 0.5 * risk)).max(0.0);
        years += 0.5 * (alive + next);
        alive = next;
    }
    years
}

/// The share of children who live to be fifteen.
fn grow_up(ctx: &Ctx, danger: &[f64; 4]) -> f64 {
    let risk: f64 = (0..15).map(|age| rate(ctx.ages, age as f64, danger)).sum();
    maths::exp(-risk)
}

/// What a child costs a family over the years, beside what a couple has, as a share.
fn child_costs(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let women = g.women().max(1) as f64;
    let coming = (g.yearly() / women).max(1e-9);
    let shelf = &town.shelf;
    let food = ctx.kit.food.map_or(1.0, |w| ctx.kit.wants[w].young);
    // It is to live as its parents do, on the smaller part of what one of them has.
    let keep = g.yearly() / mouths(g) * food * ctx.given(&CHILD_LIVES);
    let bed = shelf.rent * 12.0 * ctx.kit.room.map_or(0.0, |w| ctx.kit.wants[w].young * ctx.given(&CHILD_ROOM));
    let price = |level: usize| ctx.kit.schools[level].and_then(|h| shelf.price(h as usize)).unwrap_or(0.0);
    let fees = [FIRST, HIGH_SCHOOL].map(|n| price(n) * g.school_need[n] as f64).iter().sum::<f64>() / (g.children() as f64).max(1.0);
    // The hours it takes, at what its mother could be paid for them.
    let pay = g.other.map_or(0.0, |t| town.trades[t.index()].pay[WOMEN]);
    let hours = pay * ctx.given(&CHILD_HOURS) / ctx.given(&cost::WORKED_DAY).max(1.0) * ctx.given(&CHILD_HOLDS);
    // It earns from about ten, or from the end of school, and until it leaves at twenty.
    let from = (g.school_to as f64).max(town.times.work_from).max(9.0);
    let earns = ctx.kit.common.map_or(0.0, |t| town.trades[t.index()].pay[MEN]) * ctx.given(&CHILD_EARNS) * (20.0 - from).max(0.0) / 20.0;
    (keep + bed + fees + hours - earns).max(0.0) / coming
}

fn births(ctx: &Ctx, town: &mut Town, g: &mut Group, years: f64) {
    let danger = dangers(ctx, town, g);
    let seen = grow_up(ctx, &danger);
    // What parents expect of a child's life is what they have seen, over a generation.
    let slow = (years / ctx.given(&GENERATION)).min(1.0) * (g.heads() as f64 / town.face.people.max(1.0)).min(1.0);
    town.expected_to_live += (seen - town.expected_to_live) * slow;

    let mut bearing = 0.0;
    for c in &g.grown {
        bearing += c.n[WOMEN] as f64 * Ages::at(&ctx.ages.bears, ctx.age(c.born));
    }
    // Nobody has a family before he can feed one.
    if bearing <= 0.0 || g.kind.lives == LivesOn::Study {
        return;
    }
    // Do we live better than we did as children?
    let better = maths::pow(g.better(), ctx.given(&HOPE_BENDS));
    // Is there a place in some work for one more, and a room? On free land there is both, as
    // far as a farm there would feed those who begin it.
    let farm = town.land.place * (town.land.hour / working::common_hour(ctx, town).max(1e-12)).min(1.0);
    let able = (g.able.own + g.able.other) as f64;
    let idle = if able > 0.0 { g.idle() / able } else { 0.0 };
    let work = 1.0 - ctx.given(&IDLE_WEIGHS) * idle * (1.0 - farm) + ctx.given(&LAND_CALLS) * farm;
    let empty = 1.0 + ctx.given(&ROOMS_CALL) * maths::ease(0.0, 0.1, town.face.empty);
    let costs = maths::exp(-child_costs(ctx, town, g) / ctx.given(&CHILD_WEIGHS));
    let living = ctx.given(&CHILDREN_WISHED) * better * work * empty * costs;
    // So many must be born for so many to live; and no more than a body can bear.
    let wish = living / town.expected_to_live.max(1e-3);
    let most = ctx.given(&CHILDREN_AT_MOST);
    let each = wish / maths::sqrt(1.0 + (wish / most) * (wish / most)) * town.times.births * cures::leaves(ctx, town, g)[3];
    // A hungry year has few births.
    let fit = maths::ease(ctx.given(&BARREN), ctx.given(&FERTILE), g.body as f64);
    let luck = ctx.luck(g.key, "birth");
    let born = whole(bearing * each * fit * years, luck.nth(0));
    // Some do not outlive their first week.
    let frail = ctx.given(&NEWBORN_DIE) * danger[0];
    let live = born - whole(born as f64 * frail / (1.0 + frail), luck.nth(1)).min(born);
    if born > 0 {
        let boys = luck.nth(2).how_many(live as u64, ctx.given(&BOYS)) as u32;
        let year = ctx.now.floor() as i16;
        g.kids.push(Kid { born: year, n: [live - boys, boys], ..Kid::default() });
    }
    town.counted.add(Turn::Born, born as f64);
    town.counted.add(Turn::Died, (born - live) as f64);
}

/// A child leaves when its pay covers a room and a living, and stays longer where rooms are
/// dear. It joins whoever in the town lives by the same work and is of its age.
fn leave_home(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    let alone = (town.bare_goods(ctx) * ctx.given(&PLAIN_LIVING) + town.shelf.rent * 12.0).max(1e-9);
    let luck = ctx.luck(g.key, "leave home");
    let grown = g.grown_ups();
    let heads = g.heads().max(1);
    for (i, k) in g.kids.iter_mut().enumerate() {
        let age = ctx.age(k.born);
        if age < ctx.given(&TAKES_UP_AT) {
            continue;
        }
        let (Some(trade), true) = (k.trade.or(g.other), age >= g.school_to as f64) else { continue };
        let t = ctx.kit.trade(trade);
        let done = if t.work > 0.0 { (k.learnt as f64 / t.work).clamp(0.0, 1.0) } else { 1.0 };
        let mut went = [0u32; 2];
        for sex in [WOMEN, MEN] {
            let covers = town.trades[trade.index()].pay[sex] * working::grade(ctx, done) / alone;
            // Most women of the time left to marry, and lived on two people's work. Nobody
            // whose parents are gone has a home to stay in.
            let covers = if sex == WOMEN { covers.max(ctx.given(&MARRIES_ON) * town.trades[trade.index()].pay[MEN] / alone) } else { covers };
            let ripe = maths::ease(14.0, 21.0, age) + maths::ease(24.0, 34.0, age);
            let mut a_year = ctx.given(&LEAVES_HOME) * ripe * covers * covers / (1.0 + covers * covers);
            if grown == 0 {
                a_year += 4.0;
            }
            let share = a_year * years / (1.0 + a_year * years);
            went[sex] = whole(k.n[sex] as f64 * share, luck.nth(2 * i as i64 + sex as i64)).min(k.n[sex]);
            k.n[sex] -= went[sex];
        }
        let n = went[0] + went[1];
        if n == 0 {
            continue;
        }
        let pay = town.trades[trade.index()].pay;
        let (lives, trade) = learning::lives_like(ctx, town, g.kind, trade, g.income, grown, luck.nth(100 + i as i64));
        // It takes a little of the family's coin along, a bed and a pot.
        let coin = g.last_coin.at_least_none().share(n as f64 / heads as f64 * ctx.given(&DOWRY));
        g.last_coin -= coin;
        // They reckon with what their work is said to pay, until they have been paid.
        let mut income = [0.0; 5];
        if trade.is_some() {
            income[WAGES] = ((went[WOMEN] as f64 * pay[WOMEN] + went[MEN] as f64 * pay[MEN]) * working::grade(ctx, done)) as f32;
        }
        out.passes.push(Pass {
            from: g.id,
            to: Kind { town: g.kind.town, lives, trade, born: decade(k.born) },
            grown: vec![crate::group::Cell { born: k.born, n: went }],
            kids: Vec::new(),
            skill: if trade == k.trade { done as f32 } else { 0.0 },
            learnt: learning::knows(ctx, town, trade),
            school: k.school,
            childhood: g.life,
            coin,
            deals: Vec::new(),
            houses: Vec::new(),
            homes: Vec::new(),
            ground: 0.0,
            income,
            rent: 0.0,
            why: PassWhy::LeftHome,
        });
    }
}
