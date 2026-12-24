//! What becomes of what was bought: eaten, burnt, worn out. Once a week for each group.
//!
//! Things that last stay in the group's store and wear away a little every week, so a
//! street does not buy all its chairs again in one year. What they give counts towards
//! their want before anything is eaten or burnt. What spoils within days was enjoyed when
//! it was bought (see `hear` in `lib.rs`) and is only counted here.

use crate::TAG_USE;
use crate::given::*;
use crate::group::Group;
use crate::kit::Gate;
use crate::purse;
use crate::shelf::closed_to;
use crate::town::{Ctx, Town};
use base::*;
use board::Tray;
use books::{BookAct, Why};

const WEEK: f64 = 7.0 / 365.0;

pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let Some(store) = g.store else { return };
    let kit = ctx.kit;
    let homes = g.homes().max(1e-6);

    // What is there for the household itself, beside what lies on its bench.
    let mut stock = vec![0.0f64; kit.goods.len()];
    for &(good, amount) in &ctx.look.books.store(store).goods {
        if let Some(h) = kit.place(good) {
            let benched = g.bench.as_ref().map_or(0.0, |b| b.holds(good, amount.to_f64()));
            // A night's spoiling comes before anything can be taken out again.
            stock[h] = ((amount.to_f64() - benched) * (1.0 - kit.goods[h].spoils)).max(0.0) * 0.999;
        }
    }

    open_gates(ctx, town, g, &stock, homes);

    // How far the lamps have current and the horses hay.
    let mut taken = vec![0.0f64; kit.goods.len()];
    let mut need = vec![0.0f64; kit.slots.len()];
    // What all of it together is worth for what these things give.
    let mut worth = vec![0.0f64; kit.slots.len()];
    for (h, k) in kit.goods.iter().enumerate() {
        if stock[h] > 0.0 && k.lasts > 0.0 {
            for &(slot, much) in &k.uses {
                need[slot as usize] += stock[h] * much;
                worth[slot as usize] += stock[h] * much * town.shelf.bears(ctx, h, slot).unwrap_or(f64::INFINITY);
            }
        }
    }
    for (n, slot) in g.slots.iter_mut().enumerate() {
        let h = kit.slots[n] as usize;
        slot.need = need[n] as f32;
        slot.bears = if need[n] > 0.0 { (worth[n] / need[n]) as f32 } else { 0.0 };
        let wanted = need[n] * WEEK;
        if wanted > 0.0 {
            let there = if kit.goods[h].fresh { 0.0 } else { (stock[h] - taken[h]).max(0.0).min((wanted - slot.got as f64).max(0.0)) };
            taken[h] += there;
            Group::glide(&mut slot.fed, ((slot.got as f64 + there) / wanted).min(1.0), 4.0);
            slot.got = (slot.got as f64 - wanted).max(0.0) as f32;
        } else {
            // Nothing runs on it yet. Whoever thinks of buying a lamp looks at the shop.
            slot.fed = town.shelf.offers[h].sure as f32;
            slot.got = 0.0;
        }
    }

    // Units a year that things in the house give, and the hours they save.
    let mut from_things = vec![0.0f64; kit.wants.len()];
    let mut spared = std::mem::take(&mut g.helped) as f64 / WEEK;
    for (h, k) in kit.goods.iter().enumerate() {
        if k.lasts <= 0.0 || stock[h] <= 0.0 {
            continue;
        }
        let fed = k.uses.iter().fold(1.0, |f, &(slot, _)| f64::min(f, g.slots[slot as usize].fed as f64));
        for &(w, much) in &k.serves {
            from_things[w] += stock[h] * much * fed;
            if k.spares && Some(w) == kit.home_things {
                spared += stock[h] * much * fed;
            }
        }
        taken[h] += stock[h] * (WEEK / k.lasts).min(1.0);
    }

    crate::cures::week(ctx, g, &stock, &mut taken);

    let fill = crate::own::fill(ctx, g);
    // What is left of each want is eaten, burnt or worn, as far as it is there.
    let mut had = vec![0.0f64; kit.wants.len()];
    // Bread comes last: by then it is known what the bacon and the beer have filled.
    let last = |w: &usize| Some(*w) == kit.food;
    let order = (0..kit.wants.len()).filter(|w| !last(w)).chain((0..kit.wants.len()).filter(last));
    for (w, want) in order.map(|w| (w, &kit.wants[w])) {
        let season = town.shelf.aisles.get(w).map_or(1.0, |a| a.season);
        let now = &mut g.wants[w];
        // Whatever the plan was, nobody goes short of the least while it lies in the house;
        // and where there is no shop to plan by, people live on what they have.
        let open = town.shelf.aisles.get(w).is_some_and(|a| a.open());
        let least = want.least * now.heads as f64 * if open { 1.0 } else { ctx.given(&PLAIN_LIVING) };
        let least = if Some(w) == kit.food && g.own.food > 0.0 { least.max(fill * g.own.food as f64) } else { least };
        let plan = f64::max(now.plan as f64, least) * season * WEEK;
        let given = from_things[w] * WEEK;
        // What has come of it this week with things that were eaten for another want.
        let along = if last(&w) { had[w] } else { 0.0 };
        let fresh = (now.fresh as f64).min((plan - given - along).max(0.0));
        // A month of a school of music is not enjoyed in one evening: the rest carries over.
        now.fresh = if Some(w) == kit.food { 0.0 } else { (now.fresh as f64 - fresh) as f32 };
        let left = (plan - given - along - fresh).max(0.0);
        let mut there = 0.0;
        for &h in &want.goods {
            if kit.goods[h as usize].lasts <= 0.0
                && let Some((m, much)) = town.shelf.main(kit, h as usize)
                && m == w
            {
                there += (stock[h as usize] - taken[h as usize]).max(0.0) * much;
            }
        }
        let share = if there > 0.0 { (left / there).min(1.0) } else { 0.0 };
        if share > 0.0 {
            for &h in &want.goods {
                let k = &kit.goods[h as usize];
                if k.lasts > 0.0 || town.shelf.main(kit, h as usize).is_none_or(|m| m.0 != w) {
                    continue;
                }
                let much = (stock[h as usize] - taken[h as usize]).max(0.0) * share;
                taken[h as usize] += much;
                for &(b, n) in &k.serves {
                    if b != w {
                        had[b] += much * n;
                    }
                    if k.spares && Some(b) == kit.home_things {
                        spared += much * n / WEEK;
                    }
                }
            }
        }
        had[w] += given + fresh + there * share;
    }
    // A roof is had while one lives under it. Nobody buys it by the week.
    if let Some(room) = kit.room { had[room] = g.rooms as f64 * WEEK; }
    // A walk in the park, a Sunday in church and a borrowed book cost those nothing who live in the
    // town itself, and some of what they would have bought they do without.
    if let Some(p) = kit.pleasure {
        let in_town = 1.0 - ctx.look.board.towns.get(town.id).map_or(0.0, |t| t.out[g.kind.lives as usize] as f64);
        g.wants[p].free = (town.treats * in_town * g.wants[p].heads as f64) as f32;
    }
    for (had, now) in had.iter_mut().zip(&g.wants) { *had += now.free as f64 * WEEK; }
    for (w, now) in g.wants.iter_mut().enumerate() {
        Group::glide(&mut now.had, had[w] / WEEK, 6.0);
    }
    // Each unit of such things gives some hours back, a day; and corn that is ground at home
    // takes some.
    let grinds: f64 = kit.goods.iter().zip(&taken).filter(|(k, _)| k.by_hand > 0.0).map(|(k, n)| k.by_hand * n).sum();
    Group::glide(&mut g.spared, spared * ctx.given(&HOURS_BACK) / 365.0 - grinds / 7.0, 6.0);
    // What of it came off their own ground they live on as on a wage. Corn that was a wage stands
    // among the wages already ([`crate::purse::promises`]).
    if g.own.food > 0.0 && ctx.look.board.holds(g.id).is_some() {
        for (k, n) in kit.goods.iter().zip(&taken).filter(|(k, n)| k.grown && k.lasts <= 0.0 && **n > 0.0) { crate::own::eaten(ctx, g, k.good, n * g.own.food as f64); }
    }

    if let Some(food) = kit.food {
        let least = kit.wants[food].least * purse::mouths(g);
        let eaten = had[food] / WEEK / least.max(1e-9);
        // A body lives on what it ate over some weeks, and not on today's dinner.
        Group::glide(&mut g.body, eaten, ctx.given(&BODY_WEEKS));
        if (g.body as f64) < ctx.given(&HUNGRY_UNDER) {
            g.hungry_months += 7.0 / 30.4;
        } else {
            g.hungry_months = 0.0;
        }
    }

    let mut eaten = Vec::new();
    let mut burnt = Vec::new();
    let mut worn = Vec::new();
    for (h, k) in kit.goods.iter().enumerate() {
        let much = Amount::from_f64(taken[h]);
        if much.is_some() {
            let list = if k.lasts <= 0.0 && k.serves.iter().any(|(w, _)| Some(*w) == kit.food) {
                &mut eaten
            } else if k.burns {
                &mut burnt
            } else {
                &mut worn
            };
            list.push((k.good, much));
        }
    }
    for (takes, why) in [(eaten, Why::Eaten), (burnt, Why::Burnt), (worn, Why::UsedUp)] {
        if !takes.is_empty() {
            tray.book(g.party(), TAG_USE, BookAct::Run { store, takes, gives: Vec::new(), why });
        }
    }
}

/// The share of a day's work that somebody can do on what he has eaten. A body that has only the
/// least lies down early; from a quarter more nobody notices it.
pub(crate) fn fit(ctx: &Ctx, g: &Group) -> f64 {
    let (fed, tired) = (g.body as f64, ctx.given(&TIRED));
    if fed >= 1.0 { maths::lerp(tired, 1.0, ((fed - 1.0) / (ctx.given(&RESTED) - 1.0).max(1e-3)).min(1.0)) } else { tired * ((fed - 0.5) / 0.5).max(0.0) }
}

/// How well somebody is fed as sicknesses see it, beside the least: what fills him, and more if there
/// is meat, milk and fruit in it than if it is bread alone.
pub(crate) fn nourished(ctx: &Ctx, g: &Group) -> f64 {
    let table = ctx.kit.table.map_or(0.0, |w| g.wants[w].had as f64 / (g.wants[w].heads as f64).max(1e-6));
    let good = table / (table + ctx.given(&GOOD_TABLE).max(1e-6));
    g.body as f64 * (1.0 + ctx.given(&TABLE_HELPS) * (2.0 * good - 1.0).max(-0.5))
}

/// A fuel wants its stove and a lamp its wire. A stove is bought like any other thing; a
/// pipe or a wire is led into more homes every month once something comes through it, into
/// those of the better off first.
fn open_gates(ctx: &Ctx, town: &Town, g: &mut Group, stock: &[f64], homes: f64) {
    let kit = ctx.kit;
    for (n, gate) in kit.gates.iter().enumerate() {
        match *gate {
            Gate::Own(h) => g.gates[n] = (stock[h as usize] / homes).min(1.0) as f32,
            Gate::Joined(h) => {
                let years = if town.shelf.offers[h as usize].sure > 0.0 { ctx.given(&JOINS_YEARS) } else { ctx.given(&UNJOINS_YEARS) };
                let to = if town.shelf.offers[h as usize].sure > 0.0 { g.wealthy() } else { 0.0 };
                if to > g.gates[n] as f64 || town.shelf.offers[h as usize].sure <= 0.0 {
                    Group::glide(&mut g.gates[n], to, years * 365.0 / 7.0);
                }
            }
        }
    }
    for w in 0..kit.wants.len() {
        let (miss, miss_least, dear) = closed_to(kit, &town.shelf, |gates| g.open_for(gates), w);
        let now = &mut g.wants[w];
        (now.miss, now.miss_least, now.dear) = (miss as f32, miss_least as f32, dear as f32);
    }
}
