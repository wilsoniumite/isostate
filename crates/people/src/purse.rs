//! What a group can spend, what it keeps, and what a coin more is worth to it.
//!
//! The purse goes first to the least a body can live on, the most needed first. After that
//! each coin goes where it does the most good (the formula at the head of `wants.toml`).
//! Where that is follows from one number, **the worth of a coin**: a further unit of any
//! want is bought as long as it is worth more than the coin it costs. So a group needs to
//! know only that number to go to any one market and say what it would take there, and the
//! markets need not wait for each other.
//!
//! About once a month a group works the number out again from what it expects to spend.
//! It goes only part of the way to the new one. What went wrong meanwhile (bread was dear,
//! work was short) shows in what is left in the purse, and through that in the next number,
//! so nothing has to be corrected by hand and no error adds up.

use crate::given::*;
use crate::group::{Group, Held, RELIEF, SHARES, WAGES, WantNow};
use crate::kit::{LEVELS, WantKit};
use crate::town::{Ctx, Town};
use crate::working;
use crate::{TAG_BANK, TAG_KIN};
use cost::fear_for;
use base::*;
use board::{LivesOn, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};

const WEEKS: f64 = 365.0 / 7.0;

/// Once a week a group reads in the books what it has been promised and what it owes: its
/// jobs, its rooms, what the bank keeps for it, what it owns, and how much coin it has.
/// Promises change hands when groups join, and a number in the books may later stand for
/// something else, so nothing of this is trusted for longer.
pub(crate) fn promises(ctx: &Ctx, g: &mut Group, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    let books = ctx.look.books;
    let who = g.party();
    g.jobs.clear();
    g.leases.clear();
    g.servants.clear();
    g.savings.clear();
    g.lets.clear();
    (g.saved, g.lends, g.lent, g.owns) = (Coin::NONE, 0.0, Coin::NONE, false);
    for id in books.is_owed(who) {
        let deal = books.deal(id);
        if deal.ended.is_some() {
            continue;
        }
        match deal.terms {
            // Over: only old wages are still to come, and the books see to them.
            Terms::Job { hours_a_day, .. } if hours_a_day.is_none() => {}
            Terms::Job { trade, hours_a_day, wage } => {
                // A part of it may be paid in corn, and lies in the larder already.
                let corn = ctx.look.board.in_corn(id);
                g.week.came[WAGES] += Coin::from_f64(corn * hours_a_day.to_f64() * books::WORKING_DAYS as f64);
                g.jobs.push(Held { deal: id, trade, hours: hours_a_day.to_f64() as f32, wage: (wage.to_f64() + corn) as f32 });
            }
            // Behind doors that are shut lies nothing that anybody could spend. What comes of it comes as coin.
            Terms::Savings { .. } if matches!(deal.from, Party::Bank(bank) if books.is_shut(bank)) => {}
            Terms::Savings { owed } => {
                g.savings.push(id);
                g.saved += owed;
                // Whoever hears that the bank has lost much comes for what they have there, and
                // stands in line with the others. If the till is empty they come again.
                if let Party::Bank(bank) = deal.from
                    && owed.is_some()
                    && ctx.look.luck(g.key, "is it safe at the bank").happens(fear_for(&ctx.look, bank))
                {
                    // And no paper of that house, but coin.
                    tray.book(who, TAG_BANK, BookAct::Settle { deal: id, coin: -owed });
                    tray.book(who, TAG_BANK, BookAct::Cash { purse, of: Some(bank), most: owed });
                }
            }
            Terms::Lease { what, .. } => {
                g.owns = true;
                if let Leased::Rooms { street, .. } = what
                    && !g.lets.contains(&street)
                {
                    g.lets.push(street);
                }
            }
            Terms::Owned { .. } => g.owns = true,
            // A promise of others for goods, bought of whoever had it. It is paid in one sum.
            Terms::Trust { owed, .. } => g.lent += owed,
            // A debtor who is behind brings no interest.
            Terms::Loan { owed, rate, .. } if deal.behind.is_none() => {
                g.lends += (owed.to_f64() * rate.to_f64()) as f32;
                g.lent += owed;
            }
            Terms::Loan { .. } | Terms::Supply { .. } | Terms::Dues { .. } => {}
        }
    }
    crate::trust::week(ctx, g, tray);
    // Notes in the purse are a promise of the same house.
    for act in cost::wants_coin(&ctx.look, g.key, purse) { tray.book(who, TAG_BANK, act); }
    for id in books.owes(who) {
        let deal = books.deal(id);
        if deal.ended.is_none() && matches!(deal.terms, Terms::Lease { what: Leased::Rooms { .. }, .. }) {
            g.leases.push(id);
        }
        if let (None, Terms::Job { trade, hours_a_day, wage }) = (deal.ended, &deal.terms) && hours_a_day.is_some() {
            g.servants.push(Held { deal: id, trade: *trade, hours: hours_a_day.to_f64() as f32, wage: wage.to_f64() as f32 });
        }
    }
    // The carrier comes round once a week, and is paid for what he brought and took.
    let carried = std::mem::take(&mut g.carried_t) as f64;
    if let Some(c) = ctx.look.board.carters.get(g.kind.town)
        && let (Some(to), freight) = (c.purse, Coin::from_f64(carried * c.tonne as f64))
        && freight.is_some()
    {
        tray.book(who, TAG_KIN, BookAct::Pay { from: purse, to, most: freight, why: Why::Freight });
    }
    // Not theirs is what they owe for stuff that is worked up and sold.
    g.last_coin = (books.coin(purse) + g.saved - Coin::from_f64(g.bound as f64)).at_least_none();
    // Rents from houses in other towns come into purses there. They are sent home.
    for other in books.purses_of(who) {
        let most = books.coin(other);
        if other != purse && most.is_some() {
            g.last_coin += most;
            tray.book(who, TAG_KIN, BookAct::Pay { from: other, to: purse, most, why: Why::Rent });
        }
    }
}

/// Adds up a week: what came in, by where it came from, and what went without anything bought
/// for it. The books say of every coin who paid it and why (`Done::received`), so nothing here
/// is worked out from what is left in the purse.
///
/// One thing they do not say: a payment on a loan is part interest and part paying back, and goes
/// by the second name, which is no income. So the interest is taken from the promise itself, a
/// week's worth each week.
pub(crate) fn accounts(ctx: &Ctx, g: &mut Group) {
    let slow = ctx.given(&INCOME_WEEKS);
    let mut week = std::mem::take(&mut g.week);
    week.came[SHARES] += Coin::from_f64(g.lends as f64 / WEEKS);
    for (year, came) in g.income.iter_mut().zip(week.came) {
        Group::glide(year, came.to_f64() * WEEKS, slow);
    }
    Group::glide(&mut g.taken, week.gave.to_f64() * WEEKS, slow);
    Group::glide(&mut g.rent, week.rent.to_f64() * WEEKS, slow);
    if let Some(b) = &mut g.bench {
        b.weigh(week.sold);
        Group::glide(&mut g.bench_hour, b.an_hour(), slow);
    } else {
        g.bench_hour *= (1.0 - 1.0 / slow) as f32;
    }
}

/// How many grown people would want as much as this group does, want by want. Counted anew
/// whenever its people are.
pub(crate) fn heads(ctx: &Ctx, town: &Town, g: &mut Group) {
    let (mut young, mut grown, mut old) = (0.0, 0.0, 0.0);
    for c in &g.grown {
        let n = (c.n[0] + c.n[1]) as f64;
        let aged = maths::ease(60.0, 78.0, ctx.age(c.born));
        old += n * aged;
        grown += n * (1.0 - aged);
    }
    for k in &g.kids {
        let n = (k.n[0] + k.n[1]) as f64;
        let ripe = maths::ease(2.0, 17.0, ctx.age(k.born));
        young += n * (1.0 - ripe);
        grown += n * ripe;
    }
    for ((now, want), aisle) in g.wants.iter_mut().zip(&ctx.kit.wants).zip(&town.shelf.aisles) {
        now.heads = ((young * want.young + grown + old * want.old) * aisle.cold) as f32;
    }
    // A house of twelve rooms wants more hands than one of three.
    if let Some(w) = ctx.kit.home_things {
        g.wants[w].heads *= g.large_house(ctx.given(&HOUSE_ROOMS)) as f32;
    }
    // Servants sleep where they serve.
    if let Some(w) = ctx.kit.room { g.wants[w].heads *= (1.0 - crate::servants::live_in(ctx, g)) as f32; }
    let (child, aged) = ctx.kit.food.map_or((1.0, 1.0), |w| (ctx.kit.wants[w].young, ctx.kit.wants[w].old));
    g.mouths = (young * child + grown + old * aged) as f32;
}

/// Units a year of one want at a price: the least, bought in its cheapest form, and what is
/// bought beyond it. `least` and `ln_more` say what a unit of each costs, and `needed` whether
/// the least of it is a need at that price ([`crate::shelf::Shelf::needs`]).
pub(crate) fn units(want: &WantKit, now: &WantNow, ln_worth: f64, poor: bool, needed: bool, least: f64, ln_more: f64) -> (f64, f64) {
    let heads = now.heads as f64;
    let need = if needed { want.least * heads } else { 0.0 };
    if poor && want.least > 0.0 && !needed {
        return (0.0, 0.0);
    }
    let all = want.enough * heads * want.share(ln_worth + ln_more + want.scale);
    if poor && need > 0.0 {
        // Not enough for the least of everything: as much as was set aside for this buys.
        return ((now.coin as f64 / least.max(1e-12)).min(need), 0.0);
    }
    (need, (all - need).max(0.0))
}

/// About once a month: how much to spend, how much to keep, what a coin is worth.
pub(crate) fn reckon(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    g.reckoned = ctx.day;
    let coming = g.net();
    let kept = (g.last_coin.to_f64()).max(0.0);
    let bare = town.bare_goods(ctx) * mouths(g) + g.rent as f64;
    let age = g.mean_age(ctx.now);
    // The share of its income a group could do without. Whoever has little of it saves
    // little, whatever they would like.
    let ease = if coming > 0.0 { (1.0 - bare / coming).max(0.0) } else { 0.0 };
    let old = g.kind.lives == LivesOn::Savings || age > ctx.given(&RESTS_FROM);
    let spend = if old {
        // What was put by is for these years: spread over those still to come.
        coming + kept / (ctx.given(&LIVES_TILL) - age).max(4.0)
    } else {
        // A purse that is some weeks too thin is filled in a year or two. What somebody would
        // like to have put by for old age is another matter: it is the work of a life, and who
        // has nothing at fifty does not go hungry to have it at fifty-two.
        const GROWN: f64 = 18.0;
        let put_by = kept - coming * ctx.given(&PURSE_YEARS);
        let wish = coming * ease * ctx.given(&SAVES_YEARS) * maths::ease(GROWN, 60.0, age);
        let soon = ctx.given(&CATCH_UP_YEARS);
        let a_life = (ctx.given(&RESTS_FROM) - GROWN).max(soon);
        coming + put_by.min(0.0) / soon + if put_by > wish { (put_by - wish) / soon } else { (put_by.max(0.0) - wish) / a_life }
    };
    // The hungry do not save: they eat what they have put by.
    let spend = spend.max(bare.min(coming + 2.0 * kept)).max(0.0);
    let price = |level: usize| ctx.kit.schools[level].map_or(0.0, |h| town.shelf.price(h as usize).unwrap_or(0.0));
    let school: f64 = (0..LEVELS).map(|n| price(n) * (g.school_need[n] * g.school_got[n]) as f64).sum();
    set_worth(ctx, town, g, (spend - school - crate::servants::cost(g)).max(0.0));

    // How well it lives. Lives in two centuries are compared by it.
    if let Some(life) = town.living.buys(spend, mouths(g)) {
        if g.grew {
            g.life += ((life - g.life as f64) * 0.3) as f32;
        } else {
            // The first people of a region: nobody knows how their parents lived, so it was as
            // they live themselves. That is known when they have lived for a year, with a
            // harvest in it.
            (g.life, g.childhood) = (life as f32, life as f32);
            g.grew = ctx.day.years_since(g.since) >= 1.0;
        }
    }
    bank(ctx, town, g, coming, tray);
}

/// Grown people it takes to eat as much as this group.
pub(crate) fn mouths(g: &Group) -> f64 {
    (g.mouths as f64).max(1e-6)
}

/// Finds the worth of a coin at which so many pounds a year are just spent, and the plan
/// that goes with it.
pub(crate) fn set_worth(ctx: &Ctx, town: &Town, g: &mut Group, spend: f64) {
    let kit = ctx.kit;
    let shelf = &town.shelf;
    let left = spend - g.rent as f64;
    let open = |w: usize| Some(w) != kit.room && shelf.aisles[w].open();
    let ln_dear = |now: &WantNow| maths::ln((now.dear as f64).max(1e-6));
    // The least of everything, in the order in which it is needed.
    let mut order: Vec<usize> = (0..kit.wants.len()).filter(|&w| kit.wants[w].least > 0.0 && open(w) && shelf.needs(kit, w, shelf.aisles[w].least)).collect();
    order.sort_by_key(|&w| (kit.wants[w].order, w));
    let costs = |now: &WantNow, w: usize| kit.wants[w].least * now.heads as f64 * shelf.aisles[w].least * now.dear.max(1.0) as f64;
    let least: f64 = order.iter().map(|&w| costs(&g.wants[w], w)).sum();
    let first = order.first().copied();
    // With so little that even the least is out of reach, a coin is worth what a unit of
    // the first want is, and more the further away it is.
    let top = first.map_or(0.0, |w| maths::ln(kit.wants[w].at_least) - shelf.aisles[w].ln_more);
    g.poor = least > 0.0 && left <= least;
    let target = if g.poor {
        let mut coin = left.max(0.0);
        g.wants.iter_mut().for_each(|w| w.coin = 0.0);
        for &w in &order {
            let c = costs(&g.wants[w], w).min(coin);
            g.wants[w].coin = c as f32;
            coin -= c;
        }
        top + 2.0 * maths::ln(least / left.max(least * 0.1))
    } else {
        let cost = |ln_worth: f64| -> f64 {
            (0..kit.wants.len())
                .filter(|&w| open(w))
                .map(|w| {
                    let (a, now) = (&shelf.aisles[w], &g.wants[w]);
                    let (u, more) = units(&kit.wants[w], now, ln_worth, false, shelf.needs(kit, w, a.least), a.least, a.ln_more + ln_dear(now));
                    u * a.least * now.dear.max(1.0) as f64 + more * a.more * now.dear as f64
                })
                .sum()
        };
        // Spending falls as a coin is worth more, so halving finds the place.
        let (mut lo, mut hi) = (top - 30.0, top + 30.0);
        for _ in 0..26 {
            let middle = 0.5 * (lo + hi);
            if cost(middle) > left { lo = middle } else { hi = middle }
        }
        hi
    };
    let target = f64::max(target, put_by(ctx, town, g));
    let step = if g.ln_worth == 0.0 { 1.0 } else { ctx.given(&LEARNS_WORTH) };
    g.ln_worth += step * (target - g.ln_worth);
    for w in 0..kit.wants.len() {
        let a = &shelf.aisles[w];
        let now = &mut g.wants[w];
        now.plan = if a.open() {
            let (u, more) = units(&kit.wants[w], now, g.ln_worth, g.poor && Some(w) != kit.room, shelf.needs(kit, w, a.least), a.least * now.dear.max(1.0) as f64, a.ln_more + ln_dear(now));
            (u + more) as f32
        } else {
            0.0
        };
    }
}

/// What a coin is worth that is not spent: the rest it will buy some day. A wage kept is an
/// hour that need not be worked later, and the more hours have been put by, the less one
/// more is worth. This is why people work and save where there is little to buy, and why
/// the rich do not spend their last pound on a tenth dinner.
fn put_by(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let hour = working::common_hour(ctx, town);
    let years = g.last_coin.to_f64().max(0.0) / g.net().max(1e-6);
    maths::ln(ctx.given(&REST) / (hour * ctx.given(&LATER))) - maths::ln(1.0 + years)
}

/// Coin beyond some weeks' needs goes to the bank, and comes back when the purse is thin.
fn bank(ctx: &Ctx, town: &Town, g: &mut Group, coming: f64, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    let coin = ctx.look.books.coin(purse).to_f64();
    let wish = coming * ctx.given(&PURSE_YEARS);
    if coin < 0.5 * wish {
        let mut short = Coin::from_f64(wish - coin);
        for &deal in &g.savings {
            let Terms::Savings { owed } = ctx.look.books.deal(deal).terms else { continue };
            let much = short.min(owed);
            if much.is_some() {
                // Below nought: out of the bank and into the purse.
                tray.book(g.party(), TAG_BANK, BookAct::Settle { deal, coin: -much });
                short -= much;
            }
        }
    } else if coin > 1.5 * wish && wish > 0.0 {
        // A promise with something owed in it is opened by paying that in, and joined to the
        // book the group already has at that bank.
        let Some((bank, till)) = town.bank.filter(|b| fear_for(&ctx.look, b.0) <= 0.0) else { return };
        tray.book(
            g.party(),
            TAG_BANK,
            BookAct::Agree(Deal {
                key: g.key.and(ctx.day.0 as i64 as u64),
                from: Party::Bank(bank),
                from_purse: till,
                to: g.party(),
                to_purse: purse,
                terms: Terms::Savings { owed: Coin::from_f64(coin - wish) },
                since: ctx.day,
                until: None,
                every: 30,
                behind: Coin::NONE,
                missed: 0,
                ended: None,
            }),
        );
    }
}

/// Families keep their own old and their own hungry, as far as they can (design page 9: the
/// old "live on savings, a pension or the parish, or move in with a child"). Asked once a
/// week, and never for more than a small part of what the younger ones have in hand.
pub(crate) fn kin_help(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let bare = town.shelf.bare;
    if bare <= 0.0 {
        return;
    }
    let (gives, from) = (ctx.given(&KIN_GIVE), ctx.given(&KIN_FROM));
    for i in 0..groups.len() {
        let need = {
            let g = &groups[i];
            let needs = bare * mouths(g);
            let short = needs - g.net() + g.income[RELIEF] as f64 * 0.5;
            // Only when the purse is down to a few weeks.
            if g.purse.is_none() || short <= 0.0 || g.last_coin.to_f64() > needs / 10.0 { 0.0 } else { short / WEEKS }
        };
        if need <= 0.0 {
            continue;
        }
        let (born, to) = (groups[i].kind.born, groups[i].purse);
        let Some(to) = to else { continue };
        // Children and grandchildren who stayed in the town, those with the most to spare first.
        let can = |g: &Group| -> f64 {
            let younger = (g.kind.born - born) as i32;
            // Hunger is weighed by today's bread, on both sides.
            if g.kind.lives == LivesOn::Study || !(20..=60).contains(&younger) || g.net() < from * bare * mouths(g) { 0.0 } else { g.last_coin.to_f64().max(0.0) * gives }
        };
        let all: f64 = groups.iter().map(can).sum();
        if all <= 0.0 {
            continue;
        }
        let share = (need / all).min(1.0);
        for g in groups.iter() {
            let (most, Some(from)) = (Coin::from_f64(can(g) * share), g.purse) else { continue };
            if most.is_some() {
                tray.book(g.party(), TAG_KIN, BookAct::Pay { from, to, most, why: Why::Relief });
            }
        }
    }
}
