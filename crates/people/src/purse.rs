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
use crate::group::{Cell, Group, Held, RELIEF, SALES, SHARES, WAGES, WantNow};
use crate::kit::{LEVELS, WantKit};
use crate::passing::HAS_HEIRS;
use crate::town::{Ctx, Town};
use crate::working;
use crate::{TAG_BANK, TAG_KIN};
use cost::roll::Roll;
use base::*;
use board::{LivesOn, Tray};
use books::{BookAct, Leased, Terms, Why};
use std::collections::BTreeSet;


/// Once a week a group reads in the books what it has been promised and what it owes: its
/// jobs, its rooms, what the bank keeps for it, what it owns, and how much coin it has.
/// Promises change hands when groups join, and a number in the books may later stand for
/// something else, so nothing of this is trusted for longer.
pub(crate) fn promises(ctx: &Ctx, g: &mut Group, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    let books = ctx.look.books;
    let who = g.party();
    g.holds.jobs.clear();
    g.holds.leases.clear();
    g.holds.servants = Roll::of(books, who).at_work();
    g.holds.servants.iter_mut().for_each(crate::servants::rounds);
    g.holds.savings.clear();
    g.holds.lets.clear();
    (g.holds.saved, g.holds.lends, g.holds.lent, g.holds.owns) = (Coin::NONE, 0.0, Coin::NONE, false);
    let mut firms: Vec<(DealId, FirmId, u32)> = Vec::new();
    let mut lets_in: BTreeSet<StreetId> = BTreeSet::new();
    for id in books.is_owed(who) {
        let deal = books.deal(id);
        if deal.ended.is_some() {
            continue;
        }
        match deal.terms {
            // Over: only old wages are still to come, and the books see to them.
            Terms::Job { hours_a_day, .. } if hours_a_day.is_none() => {}
            Terms::Job { trade, hours_a_day, wage } => {
                // A part of it may be paid in corn, and lies in the larder already ([`paid_in_corn`]).
                let corn = ctx.look.board.in_corn(id);
                // And one who lives with his master has bed and board, which is no coin but worth as much.
                let table = ctx.look.board.at_table(id).0;
                g.holds.jobs.push(Held { deal: id, trade, hours: hours_a_day.to_f64() as f32, wage: (wage.to_f64() + corn + table) as f32 });
            }
            // Behind doors that are shut lies nothing that anybody could spend. What comes of it comes as coin.
            Terms::Savings { .. } if matches!(deal.from, Party::Bank(bank) if books.is_shut(bank)) => {}
            Terms::Savings { owed } => {
                g.holds.savings.push(id);
                g.holds.saved += owed;
                if let Party::Bank(bank) = deal.from
                    && owed.is_some()
                {
                    for act in g.saver(&ctx.look, purse).fetches(&ctx.look, bank, id, owed) { tray.book(who, TAG_BANK, act); }
                }
            }
            Terms::Lease { what, .. } => {
                g.holds.owns = true;
                // A landlord has hundreds of leases in a few dozen streets.
                if let Leased::Rooms { street, .. } = what && lets_in.insert(street) { g.holds.lets.push(street); }
            }
            Terms::Owned { of, parts } => {
                g.holds.owns = true;
                if let Party::Firm(firm) = of { firms.push((id, firm, parts)); }
            }
            // A promise of others for goods, bought of whoever had it. It is paid in one sum.
            Terms::Trust { owed, .. } => g.holds.lent += owed,
            // A debtor who is behind brings no interest.
            Terms::Loan { owed, rate, .. } if deal.behind.is_none() => {
                g.holds.lends += (owed.to_f64() * rate.to_f64()) as f32;
                g.holds.lent += owed;
            }
            Terms::Loan { .. } | Terms::Supply { .. } | Terms::Dues { .. } => {}
        }
    }
    g.holds.puts_right(books, ctx.day);
    g.sums.week.came[WAGES] += Coin::from_f64(paid_in_corn(ctx, g));
    crate::shop::reads(ctx, g, &firms);
    crate::trust::week(ctx, g, tray);
    // Notes in the purse are a promise of the same house.
    for act in cost::wants_coin(&ctx.look, g.key, purse) { tray.book(who, TAG_BANK, act); }
    g.sums.roofs.pays_off = 0.0;
    for id in books.owes(who) {
        let deal = books.deal(id);
        if deal.ended.is_none() && matches!(deal.terms, Terms::Loan { .. }) { g.sums.roofs.pays_off += (deal.a_year().0 + deal.behind.to_f64()) as f32; }
        if deal.ended.is_none() && matches!(deal.terms, Terms::Lease { what: Leased::Rooms { .. }, .. }) {
            g.holds.leases.push(id);
        }
    }
    // The carrier comes round once a week, and is paid for what he brought and took.
    let carried = std::mem::take(&mut g.sums.carried_t) as f64;
    let round = ctx.look.board.carters.get(g.kind.town).and_then(|c| Some((c.purse?, Coin::from_f64(carried * c.tonne as f64))));
    Group::glide(&mut g.sums.freight, round.map_or(0.0, |r| r.1.to_f64()) * rate::WEEKS_IN_YEAR, ctx.given(&INCOME_WEEKS));
    if let Some((to, freight)) = round.filter(|r| r.1.is_some()) { tray.book(who, TAG_KIN, BookAct::Pay { from: purse, to, most: freight, why: Why::Freight }); }
    // Not theirs is what they owe for stuff that is worked up and sold, nor what new stuff costs for it.
    g.sums.last_coin = (books.coin(purse) + g.holds.saved - Coin::from_f64(g.holds.bound.max(g.holds.turns) as f64)).at_least_none();
    // Rents from houses in other towns come into purses there. They are sent home.
    for other in books.purses_of(who) {
        let most = books.coin(other);
        if other != purse && most.is_some() {
            g.sums.last_coin += most;
            tray.book(who, TAG_KIN, BookAct::Pay { from: other, to: purse, most, why: Why::Moved });
        }
    }
}

/// Pounds that a week's wages in corn are worth to a family.
pub(crate) fn paid_in_corn(ctx: &Ctx, g: &Group) -> f64 { g.holds.jobs.iter().map(|j| ctx.look.board.in_corn(j.deal) * j.hours as f64).sum::<f64>() * books::WORKING_DAYS as f64 }

/// Adds up a week: what came in, by where it came from, and what went without anything bought
/// for it. The books say of every coin who paid it and why (`Done::received`), so nothing here
/// is worked out from what is left in the purse.
///
/// One thing they do not say: a payment on a loan is part interest and part paying back, and goes
/// by the second name, which is no income. So the interest is taken from the promise itself, a
/// week's worth each week.
pub(crate) fn accounts(ctx: &Ctx, g: &mut Group) {
    let slow = ctx.given(&INCOME_WEEKS);
    let mut week = std::mem::take(&mut g.sums.week);
    week.came[SHARES] += Coin::from_f64(g.holds.lends as f64 / rate::WEEKS_IN_YEAR);
    // Counted whole, what makers take would be a quarter more than all of them have, and they would lay out as
    // much, and pay taxes on their yarn.
    week.came[SALES] = week.came[SALES] - week.stuff;
    for (year, came) in g.sums.income.iter_mut().zip(week.came) {
        Group::glide(year, came.to_f64() * rate::WEEKS_IN_YEAR, slow);
    }
    // Who has laid in more than he sold this quarter has earned nothing by it yet.
    g.sums.income[SALES] = g.sums.income[SALES].max(0.0);
    // What falls due on a loan is laid by whether it was paid this month or not.
    Group::glide(&mut g.sums.taken, week.gave.to_f64() * rate::WEEKS_IN_YEAR + g.sums.roofs.pays_off as f64, slow);
    Group::glide(&mut g.sums.rent, week.rent.to_f64() * rate::WEEKS_IN_YEAR, slow);
    // What an hour at its benches has brought, by the hours that went into each.
    g.sums.benches.iter_mut().for_each(|b| b.weigh(ctx.given(&BENCH_WEEKS)));
    let hours: f64 = g.at_benches();
    let brings = if hours > 0.5 { g.sums.benches.iter().map(|b| b.an_hour() * b.hours).sum::<f64>() / hours } else { 0.0 };
    Group::glide(&mut g.habits.bench_hour, brings, slow);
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
    for ((now, want), aisle) in g.sums.wants.iter_mut().zip(&ctx.kit.wants).zip(&town.shelf.aisles) {
        now.heads = ((young * want.young + grown + old * want.old) * aisle.cold) as f32;
    }
    // Journeymen and boys sleep and eat with their masters: what they want of bread, of a warm room and of the bed in it is wanted there and not here.
    let more = crate::shop::at_table(ctx, town, g);
    for w in [ctx.kit.food, ctx.kit.table, ctx.kit.warmth, ctx.kit.room].into_iter().flatten() {
        g.sums.wants[w].heads = (g.sums.wants[w].heads as f64 + more * town.shelf.aisles.get(w).map_or(1.0, |a| a.cold)).max(0.0) as f32;
    }
    for (now, want) in g.sums.wants.iter_mut().zip(&ctx.kit.wants) { now.least = (want.least * now.heads as f64) as f32; }
    // Whoever works with his back eats more before he has enough.
    let strength = ctx.kit.strength_of(g.kind.lives, g.kind.trade);
    for (now, want) in g.sums.wants.iter_mut().zip(&ctx.kit.wants) { now.hard = (1.0 + want.by_work * strength) as f32; }
    // A house of twelve rooms wants more hands than one of three.
    if let Some(w) = ctx.kit.home_things {
        g.sums.wants[w].heads *= g.large_house(ctx.given(&HOUSE_ROOMS)) as f32;
    }
    // Servants sleep where they serve.
    if let Some(w) = ctx.kit.room { g.sums.wants[w].heads *= (1.0 - crate::servants::live_in(ctx, g)) as f32; }
    let (child, aged) = ctx.kit.food.map_or((1.0, 1.0), |w| (ctx.kit.wants[w].young, ctx.kit.wants[w].old));
    g.sums.mouths = (young * child + grown + old * aged + more).max(0.0) as f32;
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
    let all = want.enough * heads * now.hard as f64 * want.share(ln_worth + ln_more + want.scale);
    if poor && need > 0.0 {
        // Not enough for the least of everything: as much as was set aside for this buys.
        return ((now.coin as f64 / least.max(1e-12)).min(need), 0.0);
    }
    (need, (all - need).max(0.0))
}

/// About once a month: how much to spend, how much to keep, what a coin is worth.
pub(crate) fn reckon(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    g.days.reckoned = ctx.day;
    let coming = g.net();
    let kept = (g.sums.last_coin.to_f64()).max(0.0);
    let bare = town.bare_goods(ctx) * mouths(g) + g.sums.rent as f64;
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
        let put_by = kept - g.sums.drawer as f64;
        let wish = coming * ease * ctx.given(&SAVES_YEARS) * maths::ease(GROWN, 60.0, age) * stops(g);
        let soon = ctx.given(&CATCH_UP_YEARS);
        let a_life = (ctx.given(&RESTS_FROM) - GROWN).max(soon);
        coming + put_by.min(0.0) / soon + if put_by > wish { (put_by - wish) / soon } else { (put_by.max(0.0) - wish) / a_life }
    };
    // The hungry do not save: they eat what they have put by.
    let spend = spend.max(bare.min(coming + 2.0 * kept)).max(0.0);
    g.sums.lays_by = (coming - spend).max(0.0) as f32;
    let price = |level: usize| ctx.kit.schools[level].map_or(0.0, |h| town.shelf.price(h as usize).unwrap_or(0.0));
    let school: f64 = (0..LEVELS).map(|n| price(n) * (g.sums.school_need[n] * g.habits.school_got[n]) as f64).sum();
    let has = (spend - school - crate::servants::cost(g)).max(0.0);
    g.sums.spends = has as f32;
    set_worth(ctx, town, g, has);
    crate::stores::reckon(ctx, town, g);

    // How well it lives. Lives in two centuries are compared by it.
    if let Some(life) = town.living.buys(spend, mouths(g)) {
        if g.habits.grew {
            g.means.life += ((life - g.means.life as f64) * 0.3) as f32;
        } else {
            // The first people of a region: nobody knows how their parents lived, so it was as
            // they live themselves. That is known when they have lived for a year, with a
            // harvest in it.
            // For as long they have not lived worse or better than usual either: that they had been used to a quarter
            // of it brought a sixth more children in the second year.
            (g.means.life, g.means.childhood, g.means.usual) = (life as f32, life as f32, life as f32);
            g.habits.grew = ctx.day.years_since(g.days.since) >= 1.0;
        }
    }
    bank(ctx, town, g, coming, tray);
}

/// Grown people it takes to eat as much as this group.
pub(crate) fn mouths(g: &Group) -> f64 {
    (g.sums.mouths as f64).max(1e-6)
}

/// What a purse goes on: pounds a year for what is bought for each want, and what is put by.
pub(crate) struct LaidOut { pub wants: Vec<f64>, pub put_by: f64 }

/// How a group would lay out so many pounds a year if it had them to spend and its habits had caught
/// up. Bacon that is bought for the table is counted there with its whole price, whatever it fills.
pub(crate) fn lays_out(ctx: &Ctx, town: &Town, g: &Group, spend: f64) -> LaidOut {
    let mut g = g.clone();
    // The rooms are paid first. How many it would have follows from what a coin is worth to it, and that
    // from what is left when they are paid.
    for _ in 0..8 {
        g.habits.ln_worth = 0.0;
        set_worth(ctx, town, &mut g, spend);
        if let Some(r) = ctx.kit.room { g.sums.rent = 0.5 * (g.sums.rent + g.sums.wants[r].plan * town.shelf.aisles[r].more as f32); }
    }
    let wants = bill(ctx, town, &g);
    let put_by = (spend - wants.iter().sum::<f64>()).max(0.0);
    LaidOut { wants, put_by }
}

/// Pounds a year for what a group means to buy, want by want, by its plan as it stands. What comes along
/// with bacon is in the price of the bacon, as far as it does come, and need not be bought as bread.
pub(crate) fn bill(ctx: &Ctx, town: &Town, g: &Group) -> Vec<f64> {
    let shelf = &town.shelf;
    let more = |of: u8| shelf.aisles[of as usize].more;
    (0..ctx.kit.wants.len())
        .map(|w| {
            let (now, a) = (&g.sums.wants[w], &shelf.aisles[w]);
            let came = came(ctx, g, w);
            let along = shelf.along.iter().filter(|x| x.with as usize == w).fold([0.0; 2], |s, x| [s[0] + came * x.liked as f64 * more(x.of), s[1] + came * x.plain as f64 * more(x.of)]);
            let (base, plan) = (now.base as f64, now.plan as f64);
            let bought = if Some(w) == ctx.kit.room { 1.0 } else { now.to_buy(ctx.kit) };
            bought * (base * (a.least + along[1]) * now.dear.max(1.0) as f64 + (plan - base).max(0.0) * (a.more + along[0]) * now.dear as f64)
        })
        .collect()
}

/// What the last tenth of a purse went for, and what a tenth more would: pounds by want, and what of
/// it is put by.
pub(crate) fn last_and_next(ctx: &Ctx, town: &Town, g: &Group, spend: f64) -> [LaidOut; 2] {
    const STEP: f64 = 0.1;
    let [less, now, more] = [1.0 - STEP, 1.0, 1.0 + STEP].map(|x| lays_out(ctx, town, g, spend * x));
    let beyond = |a: &LaidOut, b: &LaidOut| LaidOut { wants: a.wants.iter().zip(&b.wants).map(|(a, b)| (b - a).max(0.0)).collect(), put_by: (b.put_by - a.put_by).max(0.0) };
    [beyond(&less, &now), beyond(&now, &more)]
}

/// Finds the worth of a coin at which so many pounds a year are just spent, and the plan
/// that goes with it.
pub(crate) fn set_worth(ctx: &Ctx, town: &Town, g: &mut Group, spend: f64) {
    let kit = ctx.kit;
    let shelf = &town.shelf;
    let left = spend - g.sums.rent as f64;
    let open = |w: usize| Some(w) != kit.room && shelf.aisles[w].open();
    let ln_dear = |now: &WantNow| maths::ln((now.dear as f64).max(1e-6));
    // The least of everything, in the order in which it is needed.
    let mut order: Vec<usize> = (0..kit.wants.len()).filter(|&w| kit.wants[w].least > 0.0 && open(w) && shelf.needs(kit, w, shelf.aisles[w].least)).collect();
    order.sort_by_key(|&w| (kit.wants[w].order, w));
    let costs = |now: &WantNow, w: usize| kit.wants[w].least * now.heads as f64 * shelf.aisles[w].least * now.dear.max(1.0) as f64;
    let least: f64 = order.iter().map(|&w| costs(&g.sums.wants[w], w)).sum();
    let first = order.first().copied();
    // With so little that even the least is out of reach, a coin is worth what a unit of
    // the first want is, and more the further away it is.
    let top = first.map_or(0.0, |w| maths::ln(kit.wants[w].at_least) - shelf.aisles[w].ln_more);
    g.habits.poor = least > 0.0 && left <= least;
    let target = if g.habits.poor {
        let mut coin = left.max(0.0);
        g.sums.wants.iter_mut().for_each(|w| w.coin = 0.0);
        for &w in &order {
            let c = costs(&g.sums.wants[w], w).min(coin);
            g.sums.wants[w].coin = c as f32;
            coin -= c;
        }
        top + 2.0 * maths::ln(least / left.max(least * 0.1))
    } else {
        let cost = |g: &Group, ln_worth: f64| -> f64 {
            (0..kit.wants.len())
                .filter(|&w| open(w))
                .map(|w| {
                    let (a, now) = (&shelf.aisles[w], &g.sums.wants[w]);
                    let (u, more) = units(&kit.wants[w], now, ln_worth, false, shelf.needs(kit, w, a.least), a.least, a.ln_more + ln_dear(now));
                    // What comes for nothing need not be bought. What comes along with something else
                    // is in the price of that.
                    u * a.least * now.dear.max(1.0) as f64 + (more - now.instead(kit, more)) * a.more * now.dear as f64
                })
                .sum()
        };
        // Spending falls as a coin is worth more, so halving finds the place.
        // It is seldom far from where it was a month ago.
        let near = (g.habits.ln_worth - 2.0, g.habits.ln_worth + 2.0);
        let (mut lo, mut hi, halves) = if g.habits.ln_worth != 0.0 && cost(g, near.0) > left && cost(g, near.1) <= left { (near.0, near.1, 17) } else { (top - 30.0, top + 30.0, 26) };
        for _ in 0..halves {
            let middle = 0.5 * (lo + hi);
            if cost(g, middle) > left { lo = middle } else { hi = middle }
        }
        // That took bread to be spared at the price at which people like it, and what bacon fills spares
        // the cheapest; and where more comes along with one thing than anybody wants of it, that is in the
        // price all the same. So the bill of the whole plan is held against the purse.
        let mut seeks = Seeks::default();
        for _ in 0..4 {
            plan(ctx, town, g, hi);
            let all: f64 = bill(ctx, town, g).iter().enumerate().filter(|c| Some(c.0) != kit.room).map(|c| c.1).sum();
            // Whoever has nothing left when the rent is paid, where nothing is sold that keeps him alive, has no
            // purse to hold it against.
            if left <= 0.0 || all <= 0.0 || (all / left - 1.0).abs() < 0.005 { break; }
            hi = seeks.next(hi, maths::ln(all / left));
        }
        hi
    };
    let target = f64::max(target, put_by(ctx, town, g));
    let step = if g.habits.ln_worth == 0.0 { 1.0 } else { ctx.given(&LEARNS_WORTH) };
    g.habits.ln_worth += step * (target - g.habits.ln_worth);
    plan(ctx, town, g, g.habits.ln_worth);
}

/// Looks for the worth of a coin at which the bill of a whole plan comes to what there is, from the bills
/// written so far.
///
/// Spending goes about by some power of that worth, which says how large a first step to take. Where a want answers
/// more strongly than that a step goes past the place, and the next one further still. So as soon as one worth
/// spends too much and another too little the next lies between them.
#[derive(Default)]
pub(crate) struct Seeks {
    /// The last worth that spent too much and the last that spent too little, each with the logarithm of how much.
    ends: [Option<(f64, f64)>; 2],
    last: Option<usize>,
}

impl Seeks {
    /// The next worth to try, where `ln_worth` has spent `ln_over` too much.
    pub(crate) fn next(&mut self, ln_worth: f64, ln_over: f64) -> f64 {
        const ANSWERS: f64 = 1.3;
        let side = (ln_over < 0.0) as usize;
        self.ends[side] = Some((ln_worth, ln_over));
        // An end that stays while the other comes nearer counts for less each time, or they would creep.
        if self.last == Some(side) { if let Some(stays) = &mut self.ends[1 - side] { stays.1 *= 0.5; } }
        self.last = Some(side);
        match self.ends {
            [Some(much), Some(little)] => much.0 + (little.0 - much.0) * much.1 / (much.1 - little.1),
            _ => ln_worth + ANSWERS * ln_over,
        }
    }
}

/// What a group means to have of each want when a coin is worth so much to it, and what of that comes
/// along with something else.
pub(crate) fn plan(ctx: &Ctx, town: &Town, g: &mut Group, ln_worth: f64) {
    let (kit, shelf) = (ctx.kit, &town.shelf);
    let poor = g.habits.poor;
    for (w, now) in g.sums.wants.iter_mut().enumerate() {
        let a = &shelf.aisles[w];
        (now.base, now.plan) = if a.open() {
            let ln_dear = maths::ln((now.dear as f64).max(1e-6));
            let (u, more) = units(&kit.wants[w], now, ln_worth, poor && Some(w) != kit.room, shelf.needs(kit, w, a.least), a.least * now.dear.max(1.0) as f64, a.ln_more + ln_dear);
            (u as f32, (u + more) as f32)
        } else {
            (0.0, 0.0)
        };
    }
    comes_along(ctx, town, g);
}

/// What of each want comes with the things that are bought for others, so that nobody buys bread
/// for what the bacon has filled already. Only as far as the bacon really came these last weeks: whoever
/// means to have some and cannot get it needs his bread all the same. Some times round, since what need
/// not be bought brings nothing along.
///
/// One want is settled after the other, each by what the others are bought for by now. Settled all at once
/// they would pass one another by where meat fills as cheaply as bread: no bread because of the bacon and no
/// bacon because of the bread, and nobody would buy either.
pub(crate) fn comes_along(ctx: &Ctx, town: &Town, g: &mut Group) {
    g.sums.wants.iter_mut().for_each(|w| w.aside = 0.0);
    // What each brings if all of it is bought.
    let brings: Vec<(usize, usize, f64)> = town.shelf.along.iter().map(|x| {
        let w = &g.sums.wants[x.with as usize];
        (x.with as usize, x.of as usize, came(ctx, g, x.with as usize) * (w.base * x.plain + (w.plan - w.base).max(0.0) * x.liked) as f64)
    }).collect();
    for _ in 0..ROUND {
        let mut still = false;
        for of in 0..g.sums.wants.len() {
            let aside: f64 = brings.iter().filter(|b| b.1 == of).map(|b| b.2 * g.sums.wants[b.0].to_buy(ctx.kit)).sum();
            still |= (aside - g.sums.wants[of].aside as f64).abs() > 0.001 * g.sums.wants[of].plan as f64;
            g.sums.wants[of].aside = aside as f32;
        }
        if !still { break; }
    }
}
/// So often at the most the wants are gone through until none changes any more what the others need.
const ROUND: usize = 8;

/// How much of what it means to have of a want has really come to a group these last weeks, 0 to 1.
/// Somebody who has only just sat down here has had nothing yet, and counts on what he means to buy.
fn came(ctx: &Ctx, g: &Group, w: usize) -> f64 {
    let now = &g.sums.wants[w];
    let new = ((ctx.day - g.days.since) as f64) < ctx.given(&SITS_DOWN_DAYS);
    if now.plan <= 0.0 || (new && now.had <= 0.0) { 1.0 } else { ((now.had / now.plan) as f64).min(1.0) }
}

/// What a coin is worth that is not spent: the rest it will buy some day. A wage kept is an
/// hour that need not be worked later, and the more hours have been put by, the less one
/// more is worth. This is why people work and save where there is little to buy, and why
/// the rich do not spend their last pound on a tenth dinner.
///
/// What is put by beyond a purse for bad weeks is for the years when the strength is gone, and those are
/// far off. An hour is worth what comes in in one. Whoever has the rents of a village buys an hour of his own
/// with a hundred of the hired man's, so a pound put by is worth little to him, and he spends. And as far as
/// it comes in without his working it goes on when he is old ([`stops`]).
pub(crate) fn put_by(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let own = g.net() / (g.grown_ups().max(1) as f64 * working::year(town).max(1.0));
    let hour = f64::max(working::common_hour(ctx, town), own);
    let years = g.sums.last_coin.to_f64().max(0.0) / g.net().max(1e-6);
    let far = maths::pow(1.0 + ctx.given(&cost::WAITING), -ctx.given(&LATER));
    maths::ln(town.times.rest * ctx.given(&TOIL) * far * stops(g).max(1e-3) / hour) - maths::ln(1.0 + years)
}

/// The part of what comes in that stops when the strength is gone. Rents, shares and a pension go on: whoever
/// lives from them has nothing to save for. Landlords who put by a third of their rents like a careful
/// weaver were what left the hands idle that would have worked for them.
fn stops(g: &Group) -> f64 { (1.0 - g.unearned() / g.yearly().max(1e-9)).clamp(0.0, 1.0) }

/// Coin beyond what goes out until the purse is looked at again goes to the bank, and comes back when that is thin. What
/// lies there is within reach, and stands on the list of what they keep like that in the drawer.
fn bank(ctx: &Ctx, town: &Town, g: &mut Group, coming: f64, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    let coin = ctx.look.books.coin(purse).to_f64();
    let wish = coming.max(g.sums.spends as f64) * ctx.given(&RECKONS_DAYS) / rate::YEAR;
    if coin < 0.5 * wish {
        let mut short = Coin::from_f64(wish - coin);
        for &deal in &g.holds.savings {
            let Terms::Savings { owed } = ctx.look.books.deal(deal).terms else { continue };
            let much = short.min(owed);
            if much.is_some() {
                // Below nought: out of the bank and into the purse.
                tray.book(g.party(), TAG_BANK, BookAct::Settle { deal, coin: -much });
                short -= much;
            }
        }
    } else if coin > 1.5 * wish && wish > 0.0 {
        let Some(bank) = town.bank else { return };
        // A bank opens no book for shillings, until there is one that is meant for them.
        let least = if g.holds.savings.is_empty() { cost::saving::least(&ctx.look, town.id) * g.homes() } else { 0.0 };
        if let Some(act) = g.saver(&ctx.look, purse).brings(&ctx.look, bank, Coin::from_f64(coin - wish), g.holds.saved, least) { tray.book(g.party(), TAG_BANK, act); }
    }
}

/// The years between which the grown people of a group were born, but for the few at either end ([`HAS_HEIRS`]). In a small trade old and young have one purse, and its name
/// says only when they were born on the mean: by that no trade of a small town had any kin.
fn born_between(grown: &[Cell]) -> [i32; 2] {
    let mut born: Vec<(i16, u32)> = grown.iter().map(|c| (c.born, c.n[0] + c.n[1])).collect();
    born.sort_unstable();
    let few = HAS_HEIRS * born.iter().map(|x| x.1 as f64).sum::<f64>();
    // The first of whom more than those few were born by then, or from then on.
    fn first<'a>(mut years: impl Iterator<Item = &'a (i16, u32)>, few: f64) -> i32 {
        let mut n = 0.0;
        years.find(|x| { n += x.1 as f64; n > few }).map_or(i16::MIN, |x| x.0) as i32
    }
    [first(born.iter(), few), first(born.iter().rev(), few)]
}
/// May some of the ones be parents and children of some of the others, or grandchildren? So many years lie between these.
fn are_kin([a, b]: [i32; 2], [c, d]: [i32; 2]) -> bool { (b - c).max(d - a) >= 20 && (c - b).max(a - d) <= 60 }

/// Bread for kin out of one's own barn: whoever has less than keeps him alive, and next to nothing in the house, has some for the week from
/// parents or children who farm here and have more than they need until there is new corn. No coin passes, and no price is asked.
pub(crate) fn bread_for_kin(ctx: &Ctx, groups: &[Group], tray: &mut Tray) {
    let Some(food) = ctx.kit.food else { return };
    let of = |good: GoodId| ctx.kit.place(good).map(|h| &ctx.kit.goods[h]).filter(|k| !k.fresh && k.lasts <= 0.0).and_then(|k| k.serves.iter().find(|s| s.0 == food)).map(|s| s.1);
    let lies = |g: &Group| g.store.map_or(0.0, |s| ctx.look.books.store(s).goods.iter().filter_map(|(good, n)| Some(of(*good)? * n.to_f64())).sum::<f64>());
    // What each has beyond its own needs, as it goes down.
    let mut spare: Vec<f64> = groups.iter().map(|g| if g.kind.lives == LivesOn::Land { (g.sums.own.beyond as f64).min(lies(g)).max(0.0) } else { 0.0 }).collect();
    if spare.iter().all(|s| *s <= 0.0) { return; }
    let weeks = rate::WEEKS_IN_YEAR;
    let born: Vec<[i32; 2]> = groups.iter().map(|g| born_between(&g.grown)).collect();
    for (i, g) in groups.iter().enumerate().filter(|(_, g)| g.means.body < 1.0 && g.kind.lives != LivesOn::Study) {
        let Some(to) = g.store else { continue };
        let a_week = ctx.kit.wants[food].least * mouths(g) / weeks;
        let mut lacks = a_week - lies(g);
        if lacks <= 0.0 { continue; }
        for (n, giver) in groups.iter().enumerate().filter(|(n, _)| *n != i && are_kin(born[*n], born[i])) {
            let (Some(from), has) = (giver.store, spare[n]) else { continue };
            if has <= 0.0 || lacks <= 0.0 { continue; }
            let gives = lacks.min(has);
            (spare[n], lacks) = (has - gives, lacks - gives);
            // Of all that lies there an equal part.
            let part = gives / lies(giver).max(1e-9);
            for (good, much) in ctx.look.books.store(from).goods.iter().filter(|x| of(x.0).is_some()) {
                let most = Amount::from_f64(much.to_f64() * part);
                if most.is_some() { tray.book(giver.party(), TAG_KIN, BookAct::Move { from, to, good: *good, most, why: Why::Relief }); }
            }
        }
    }
}

/// Families keep their own old and their own hungry, as far as they can (design page 9: the
/// old "live on savings, a pension or the parish, or move in with a child"). Asked once a
/// week, and never for more than a small part of what the others have in hand. Children do it for their parents and
/// parents for their children who have a house of their own: a weaver whose father has corn in the barn does not starve next to it. As
/// long as only the young gave to the old, a quarter of the people of new land died in one bad year beside farms with bread for half of the next.
pub(crate) fn kin_help(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let bare = town.shelf.bare;
    if bare <= 0.0 {
        return;
    }
    let (gives, from) = (ctx.given(&KIN_GIVE), ctx.given(&KIN_FROM));
    // What each gives to all of them together, as it goes down: whoever has a hungry son and a hungry father does not give that part twice. Counted
    // for each of them anew, a farmer of new land gave up to six tenths of his purse in a week. Hunger is weighed by today's bread, on both sides.
    let has = |g: &Group| if g.kind.lives == LivesOn::Study || g.net() < from * bare * mouths(g) { 0.0 } else { g.sums.last_coin.to_f64().max(0.0) * gives };
    let mut left: Vec<f64> = groups.iter().map(has).collect();
    let born: Vec<[i32; 2]> = groups.iter().map(|g| born_between(&g.grown)).collect();
    for i in 0..groups.len() {
        let need = {
            let g = &groups[i];
            let needs = bare * mouths(g);
            let short = needs - g.net() + g.sums.income[RELIEF] as f64 * 0.5;
            // Only when the purse is down to a few weeks.
            if g.purse.is_none() || short <= 0.0 || g.sums.last_coin.to_f64() > needs / 10.0 { 0.0 } else { short / rate::WEEKS_IN_YEAR }
        };
        if need <= 0.0 {
            continue;
        }
        let Some(to) = groups[i].purse else { continue };
        // Parents, children and grandchildren who stayed in the town, those with the most to spare first.
        let kin = |n: &usize| *n != i && are_kin(born[*n], born[i]);
        let all: f64 = (0..groups.len()).filter(kin).map(|n| left[n]).sum();
        if all <= 0.0 {
            continue;
        }
        let share = (need / all).min(1.0);
        for n in (0..groups.len()).filter(kin) {
            let g = &groups[n];
            let (most, Some(from)) = (Coin::from_f64(left[n] * share), g.purse) else { continue };
            left[n] *= 1.0 - share;
            if most.is_some() {
                tray.book(g.party(), TAG_KIN, BookAct::Pay { from, to, most, why: Why::Relief });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of a small town in which each trade is one group of old and young all are kin, though all have the same name; and of the generations of a large trade those who
    /// lie twenty to sixty years apart, as before.
    #[test]
    fn who_is_kin() {
        let born = |from: i16, to: i16| born_between(&(from..to).map(|born| Cell { born, n: [3, 3], ..Cell::default() }).collect::<Vec<_>>());
        let (weavers, farmers) = (born(1690, 1732), born(1688, 1734));
        assert!(are_kin(weavers, farmers) && are_kin(farmers, weavers));
        let ten = |from: i16| born(from, from + 10);
        for (years, kin) in [(0, false), (10, false), (20, true), (40, true), (60, true), (70, false)] {
            assert_eq!([are_kin(ten(1700), ten(1700 + years)), are_kin(ten(1700 + years), ten(1700))], [kin; 2], "{years} years");
        }
    }
}
