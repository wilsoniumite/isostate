//! Moving to where one would live better (design page 9).
//!
//! About twice a year, each on a day of its own, a group looks at a handful of towns: those
//! where kin already live, and a few it has heard of, the near and the large ones sooner
//! than the rest. It compares what it would have there with what it has here: the pay of its
//! trade and the likelihood of a place, or a farm of its own where land is free; what its own
//! basket, rent and all, would cost there; and the journey spread over some years. Then a few
//! of its young people go.
//!
//! What keeps a whole region from running to one town: only a small part looks round on
//! any day, each at other towns; the place of a trade there already counts everybody who
//! came yesterday; and the rents there rise with them.

use crate::given::*;
use crate::group::{Group, MEN, WOMEN};
use crate::kit::Kit;
use crate::passing::{EARNED, Pass, PassWhy, abroad};
use crate::town::{Ctx, Face, Out, Town};
use base::*;
use board::LivesOn;
use facts::Medium;

/// Towns where kin live that somebody looks at, and others they have heard of.
const LOOKS_AT_KIN: i64 = 2;
const LOOKS_AT_OTHERS: i64 = 3;

/// Pounds a year that a couple of this trade would earn in a town.
fn earns(ctx: &Ctx, face: &Face, trade: Option<TradeId>) -> f64 {
    let kit: &Kit = ctx.kit;
    let pay = |t: Option<TradeId>, sex: usize| t.and_then(|t| face.pay.get(t.index())).map_or(0.0, |p| p[sex]);
    // Whoever finds no place in their own trade does what anybody can, or breaks new ground.
    let anybody = |sex: usize| f64::max(pay(kit.common, sex), pay(kit.field, sex));
    let his = pay(trade, MEN).max(anybody(MEN) * ctx.given(&STRANGE_WORK)).max(face.land);
    his + anybody(WOMEN) * ctx.given(&HER_PART)
}

/// Pounds a year for a bare living of such a home.
fn bare_home(ctx: &Ctx, face: &Face) -> f64 {
    (face.bare * ctx.given(&HOME_EATS) + face.room * ctx.given(&HOME_ROOMS)).max(1e-9)
}

/// What a group's own basket costs there beside here. What cannot be had in one of the two
/// towns is left out: nobody knows what it would cost.
fn dearer(g: &Group, here: &Face, there: &Face) -> f64 {
    let (mut now, mut then) = (0.0, 0.0);
    for (want, (a, b)) in g.wants.iter().zip(here.more.iter().zip(&there.more)) {
        if *a > 0.0 && *b > 0.0 {
            now += want.plan as f64 * a;
            then += want.plan as f64 * b;
        }
    }
    if now > 0.0 && then > 0.0 { then / now } else { 1.0 }
}

pub(crate) fn look_round(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) {
    let years = (ctx.day - g.looked_round).max(1) as f64 / calendar::DAYS_IN_YEAR as f64;
    g.looked_round = ctx.day;
    if g.kind.lives == LivesOn::Study { return; }
    let Some(here) = ctx.faces.get(town.id.index()).filter(|f| f.bare > 0.0) else { return };
    let homes = g.homes().max(1e-6);
    let owned = g.unearned() / homes;
    // What it has here is what it really has, and not only what the trade is said to pay.
    let now = 0.5 * (earns(ctx, here, g.kind.trade) + owned + g.yearly() / homes);
    let now = now.max(0.05 * bare_home(ctx, here));

    let Some(routes) = ctx.look.board.routes.get(town.id) else { return };
    let luck = ctx.luck(g.key, "look round");
    // Whom they know, and whom they have heard of.
    let kin: f64 = town.kin.iter().map(|k| k.1).sum();
    let mut look_at: Vec<TownId> = Vec::with_capacity(6);
    let mut known: Vec<f64> = town.kin.iter().map(|k| k.1).collect();
    for n in 0..LOOKS_AT_KIN {
        if let Some(i) = luck.nth(n).pick(&known) {
            look_at.push(town.kin[i].0);
            known[i] = 0.0;
        }
    }
    let mut heard: Vec<f64> = ctx
        .faces
        .iter()
        .enumerate()
        .map(|(t, f)| {
            let id = TownId::new(t);
            if !f.alive || f.bare <= 0.0 || id == town.id || look_at.contains(&id) {
                return 0.0;
            }
            match routes.people.get(id) {
                Some(Some(r)) => maths::sqrt(f.people.max(1.0)) / (r.hours as f64 + ctx.given(&HEARD_HOURS)),
                _ => 0.0,
            }
        })
        .collect();
    for n in LOOKS_AT_KIN..LOOKS_AT_KIN + LOOKS_AT_OTHERS {
        if let Some(i) = luck.nth(n).pick(&heard) {
            look_at.push(TownId::new(i));
            heard[i] = 0.0;
        }
    }

    // The best of what it has looked at, by its own reckoning.
    let mut best: Option<(TownId, f64)> = None;
    for id in look_at {
        let Some(face) = ctx.faces.get(id.index()).filter(|f| f.alive && f.bare > 0.0) else { continue };
        let Some(Some(route)) = routes.people.get(id) else { continue };
        let errs = ctx.given(&HEARSAY);
        let there = (earns(ctx, face, g.kind.trade) + owned) * luck.nth(20 + id.0 as i64).between(1.0 - errs, 1.0 + errs) / dearer(g, here, face);
        // Water at the door, a school, a park and lit streets are a part of what one lives on, and
        // nobody has to pay for them over a counter.
        let there = there * (1.0 + face.kept) / (1.0 + here.kept);
        // The journey of two, and some weeks of living before the first wage, spread over the
        // years that people think ahead when they pack.
        let packing = 2.0 * route.tonne + bare_home(ctx, face) * ctx.given(&SETTLING_WEEKS) / 52.0;
        let journey = packing / maths::annuity(g.habit.patience.max(0.01), ctx.given(&PACKS_YEARS));
        let gain = (there - journey) / now - 1.0;
        // Kin make a strange town less strange.
        let friends = if kin > 0.0 { town.kin.iter().find(|k| k.0 == id).map_or(0.0, |k| k.1 / (k.1 + ctx.given(&KIN_ENOUGH))) } else { 0.0 };
        let known = ctx.given(&STRANGER) + (1.0 - ctx.given(&STRANGER)) * friends;
        let lodged = ctx.given(&NO_ROOMS);
        let rooms = lodged + (1.0 - lodged) * maths::ease(0.0, ctx.given(&ROOMS_ENOUGH), face.empty);
        let well = 1.0 / (1.0 + ctx.given(&SHUNS_FEVER) * face.fever + ctx.given(&SHUNS_HUNGER) * face.hungry);
        let pull = gain * known * rooms * well;
        if gain > 0.0 && best.is_none_or(|b| pull > b.1) {
            best = Some((id, pull));
        }
    }

    // Those who own ground or a mill here stay by it.
    let rooted = match g.kind.lives {
        LivesOn::Property | LivesOn::Business => ctx.given(&OWNERS_LEAVE),
        LivesOn::Savings => ctx.given(&OLD_LEAVE),
        LivesOn::Land if g.kind.trade.is_none() => ctx.given(&OWNERS_LEAVE),
        LivesOn::Land | LivesOn::Shopwork | LivesOn::Office | LivesOn::Study => 1.0,
    };
    if let Some((to, pull)) = best {
        let a_year = ctx.given(&MOVES) * pull / (1.0 + 0.5 * pull) * rooted * years;
        go(ctx, g, to, a_year, out);
    }

    // With nothing left to hope for within the region, people leave by the nearest port, whether or
    // not anybody comes in through it. They go while they can still walk there: when they live far
    // worse than people do beyond the sea, or have eaten less than they need for a month.
    let hopeless = ctx.given(&HOPELESS) * abroad(&ctx.look, ctx.now);
    let lives = (g.life as f64).min(g.body as f64).max(0.05);
    if lives < hopeless || g.hungry_months > 1.0 {
        let hopeless = hopeless.max(1.0);
        // Whoever has no coin for a seat walks. What the board says of a way counts the hours on it,
        // and nobody pays for those: only for a boat has he to have the fare.
        let each = g.last_coin.to_f64() / g.heads().max(1) as f64;
        let port = ctx.faces.iter().enumerate().any(|(t, f)| {
            f.alive && f.harbour && (t == town.id.index() || matches!(routes.people.get(TownId::new(t)), Some(Some(r)) if r.tonne < each || on_foot(ctx, r)))
        });
        if port {
            let a_year = ctx.given(&MOVES) * (hopeless / lives - 1.0) * years;
            let late = ctx.given(&LATE_LEAVE);
            let (grown, kids) = g.take(ctx.now, |age| leaves(late, age) * a_year / (1.0 + a_year), true, luck.nth(50));
            out.sailed += grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() + kids.iter().map(|k| k.n[0] + k.n[1]).sum::<u32>();
        }
    }
    g.tidy();
}

/// Is it a way that somebody can walk from end to end?
fn on_foot(ctx: &Ctx, route: &ways::Route) -> bool {
    let kind = |link: LinkId| ctx.look.ways.links.get(link).map(|l| ctx.look.facts.way_kinds[l.kind].medium);
    route.links.iter().all(|(link, _)| !matches!(kind(*link), None | Some(Medium::River | Medium::Canal | Medium::Sea | Medium::Air)))
}

/// How readily somebody goes at an age. Most who move are between fifteen and thirty-five
/// (design page 9); `late` is how many of the others do beside them.
fn leaves(late: f64, age: f64) -> f64 {
    late + (1.0 - late) * maths::ease(14.0, 20.0, age) * (1.0 - maths::ease(28.0, 45.0, age))
}

fn go(ctx: &Ctx, g: &mut Group, to: TownId, a_year: f64, out: &mut Out) {
    let before = g.grown_ups();
    let luck = ctx.luck(g.key, "go");
    let late = ctx.given(&LATE_LEAVE);
    let (grown, kids) = g.take(ctx.now, |age| leaves(late, age) * a_year / (1.0 + a_year), true, luck);
    if grown.is_empty() {
        return;
    }
    let share = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64 / before.max(1) as f64;
    // They take their savings along, and what they are used to live on.
    let coin = g.last_coin.at_least_none().share(share);
    g.last_coin -= coin;
    let (income, rent) = (g.part_income(&EARNED, share), g.rent * share as f32);
    let to = crate::group::Kind { town: to, ..g.kind };
    out.passes.push(Pass { grown, kids, coin, income, rent, ..Pass::from(g, to, PassWhy::MovedAway) });
}
