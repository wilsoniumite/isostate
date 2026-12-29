//! Moving to where one would live better (design page 9), going home again, and leaving in hunger.
//!
//! Most people move once, on the day they leave home, and look round then ([`for_the_young`], asked by
//! [`crate::life`]). Those who have a home look at other towns about twice a year, each on a day of
//! its own, and few of them go. Either looks at a handful of towns: those where kin already live, and a
//! few it has heard of, those sooner of which more is told here (`Board::hearing`). It knows them as they were
//! when the news left ([`Ctx::heard`]): a mill that has closed since still hires, as far as anybody here
//! can say, and some who set out for it are sorry. It compares what it would
//! have there with what it has here: the pay of its trade and the likelihood of a place, or a
//! farm of its own where land is free; what its own basket, rent and all, would cost there; and the
//! journey spread over some years.
//!
//! What keeps a whole region from running to one town: only a small part looks round on
//! any day, each at other towns; the place of a trade there already counts everybody who
//! came yesterday; and the rents there rise with them.
//!
//! **Kin run both ways.** Where a tenth of a town's people have gone, many have a brother there, whether
//! that is four men or four hundred. And those who came have kin at home. A part of them goes back
//! each year, for no gain at all, and more of them when there is no work here ([`home_again`]).
//!
//! **Hunger has three ways out** ([`in_need`]). Whoever can still pay for a passage sails. Whoever cannot
//! takes to the roads, to the towns where there is bread, a wage or somebody building; he comes with
//! nothing, as a labourer, and may bring the fever along. And the weakest stay. Two different things drive
//! the two: a better life beyond the sea draws also those who have enough to eat, and nobody but the hungry
//! walks off with nothing.

use crate::TAG_KIN;
use crate::given::*;
use crate::group::{Group, Kind, MEN, WOMEN};
use crate::kit::Kit;
use crate::passing::{EARNED, Pass, PassWhy, abroad};
use crate::town::{Ctx, Face, Out, Town};
use base::*;
use board::{LIVINGS, LivesOn};
use books::BookAct;
use facts::Medium;
use serde::{Deserialize, Serialize};

/// Towns where kin live that somebody looks at, and others they have heard of.
const LOOKS_AT_KIN: i64 = 2;
const LOOKS_AT_OTHERS: i64 = 3;

/// A town that people of another have heard of.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Heard {
    pub town: TownId,
    /// By way of living, how much sooner than others it comes to mind: of all that they hear, the share that
    /// tells of it.
    pub weight: [f32; LIVINGS.len()],
    /// Hours on foot, where one can go all the way on foot.
    pub walks: Option<f32>,
}

/// The towns of which people here hear, those of which most is told at the head. Looked up once
/// a week for the whole town.
pub(crate) fn hears_of(ctx: &Ctx, town: TownId) -> Vec<Heard> {
    let (board, routes) = (ctx.look.board, ctx.look.board.routes.get(town));
    let ears = board.hearing.towns.get(town).map_or(&[][..], |l| &l.from);
    ears.iter()
        .filter(|e| ctx.faces.get(e.town.index()).is_some_and(|f| f.alive))
        .filter_map(|e| {
            let r = routes?.people.get(e.town)?.as_ref()?;
            Some(Heard { town: e.town, weight: e.share, walks: (r.hours as f64 <= ctx.given(&WALKS_FOR) && on_foot(ctx, r)).then_some(r.hours) })
        })
        .collect()
}

/// Pounds a year that a couple of this trade would earn in a town.
fn earns(ctx: &Ctx, face: &Face, trade: Option<TradeId>) -> f64 {
    let kit: &Kit = ctx.kit;
    let pay = |t: Option<TradeId>, sex: usize| t.and_then(|t| face.pay.get(t.index())).map_or(0.0, |p| p[sex]);
    // Whoever finds no place in their own trade does what anybody can, or breaks new ground.
    let anybody = |sex: usize| f64::max(pay(kit.common, sex), pay(kit.field, sex));
    let his = pay(trade, MEN).max(anybody(MEN) * ctx.given(&STRANGE_WORK)).max(face.land);
    his + anybody(WOMEN) * ctx.given(&HER_PART)
}

/// Pounds a year for a bare living of a home in a town: two grown people and a child or two, in a
/// room and a half where they would have their work.
fn bare_home(ctx: &Ctx, face: &Face, at: [f64; 2]) -> f64 { (face.bare * ctx.given(&HOME_EATS) + where_they_work(face.rooms, at, f64::min) * ctx.given(&HOME_ROOMS)).max(1e-9) }

/// What holds of the streets and what holds of the lanes, for people of whom such a part has its work in each ([`crate::near`]). The others can
/// live in whichever is better for them.
fn where_they_work(of: [f64; 2], at: [f64; 2], better: fn(f64, f64) -> f64) -> f64 { of[0] * at[0] + of[1] * at[1] + better(of[0], of[1]) * (1.0 - at[0] - at[1]).max(0.0) }

/// What a group's own basket costs there beside here. What cannot be had in one of the two
/// towns is left out: nobody knows what it would cost.
fn dearer(g: &Group, here: &Face, there: &Face) -> f64 {
    let (mut now, mut then) = (0.0, 0.0);
    for (want, (a, b)) in g.sums.wants.iter().zip(here.more.iter().zip(&there.more)) {
        if *a > 0.0 && *b > 0.0 {
            now += want.plan as f64 * a;
            then += want.plan as f64 * b;
        }
    }
    if now > 0.0 && then > 0.0 { then / now } else { 1.0 }
}

/// People of a town who live in another, and people from there who live here: whoever thinks of
/// going there has them for kin. As a share of the people at home.
fn kin(town: &Town, there: TownId) -> f64 {
    let of = |list: &[(TownId, f64)]| list.iter().find(|k| k.0 == there).map_or(0.0, |k| k.1);
    (of(&town.kin) + of(&town.roots)) / town.face.people.max(1.0)
}

/// How a town keeps people away by what one hears of it.
fn well(ctx: &Ctx, face: &Face) -> f64 { 1.0 / (1.0 + ctx.given(&SHUNS_FEVER) * face.fever + ctx.given(&SHUNS_HUNGER) * face.hungry) }

/// The best town that somebody of this group would go to with this trade, and how strongly it draws
/// him: the gain, as a share of what a home has here (`now`), less all that holds him back.
fn best(ctx: &Ctx, town: &Town, g: &Group, trade: Option<TradeId>, owned: f64, now: f64, luck: Chance) -> Option<(TownId, f64)> {
    let here = ctx.faces.get(town.id.index()).filter(|f| f.bare > 0.0)?;
    // Somebody who does there what he does here has his work in the same place, a farmhand out on the land and a clerk in the town.
    let at = if trade == g.kind.trade { g.means.near.map(|n| n as f64) } else if ctx.kit.lives(trade) == LivesOn::Land { [0.0, 1.0] } else { [0.0; 2] };
    let now = now.max(0.05 * bare_home(ctx, here, at));
    let routes = ctx.look.board.routes.get(town.id)?;
    // Whom they know, and whom they have heard of.
    let mut look_at: Vec<TownId> = Vec::with_capacity(6);
    let mut known: Vec<(TownId, f64)> = town.kin.clone();
    for r in &town.roots {
        match known.iter_mut().find(|k| k.0 == r.0) {
            Some(k) => k.1 += r.1,
            None => known.push(*r),
        }
    }
    let mut weights: Vec<f64> = known.iter().map(|k| k.1).collect();
    for n in 0..LOOKS_AT_KIN {
        if let Some(i) = luck.nth(n).pick(&weights) {
            look_at.push(known[i].0);
            weights[i] = 0.0;
        }
    }
    let mut heard: Vec<f64> = town.heard.iter().map(|h| if look_at.contains(&h.town) { 0.0 } else { h.weight[g.kind.lives as usize] as f64 }).collect();
    for n in LOOKS_AT_KIN..LOOKS_AT_KIN + LOOKS_AT_OTHERS {
        if let Some(i) = luck.nth(n).pick(&heard) {
            look_at.push(town.heard[i].town);
            heard[i] = 0.0;
        }
    }

    // The best of what it has looked at, by its own reckoning.
    let mut best: Option<(TownId, f64)> = None;
    for id in look_at {
        let Some(face) = ctx.heard(town.id, g.kind.lives, id).filter(|f| f.bare > 0.0) else { continue };
        let Some(Some(route)) = routes.people.get(id) else { continue };
        let errs = ctx.given(&HEARSAY);
        let there = (earns(ctx, face, trade) + owned) * luck.nth(20 + id.0 as i64).between(1.0 - errs, 1.0 + errs) / dearer(g, here, face);
        // Water at the door, a school, a park and lit streets are a part of what one lives on, and
        // nobody has to pay for them over a counter.
        let there = there * (1.0 + face.kept) / (1.0 + here.kept);
        // The journey of two, and some weeks of living before the first wage, spread over the
        // years that people think ahead when they pack.
        let packing = 2.0 * route.tonne + bare_home(ctx, face, at) * ctx.given(&SETTLING_WEEKS) / 52.0;
        let journey = packing / maths::annuity(g.temper.patience().max(0.01), ctx.given(&cost::given::PACKS_YEARS));
        let gain = (there - journey) / now - 1.0;
        // Kin make a strange town less strange: by the root of how many they are among those at home.
        let friends = maths::sqrt(kin(town, id) / ctx.given(&KIN_ENOUGH)).min(1.0);
        let known = ctx.given(&STRANGER) + (1.0 - ctx.given(&STRANGER)) * friends;
        let lodged = ctx.given(&NO_ROOMS);
        // Whoever goes for ground of his own can put a house on it, if there is time before the frost.
        let builds = (g.kind.lives == LivesOn::Land && face.builds) as u8 as f64;
        let empty = maths::ease(0.0, ctx.given(&ROOMS_ENOUGH), where_they_work(face.empties, at, f64::max));
        let rooms = lodged + (1.0 - lodged) * empty.max(builds);
        // Whoever has no roof here thinks of a place where rooms are to be had, and most of all when it freezes.
        let gain = gain + g.sums.roofs.out as f64 / g.heads().max(1) as f64 * empty * ctx.given(&A_ROOF_DRAWS);
        let pull = gain * known * rooms * well(ctx, face);
        if gain > 0.0 && best.is_none_or(|b| pull > b.1) {
            best = Some((id, pull));
        }
    }
    best
}

/// Where a child who leaves home with this trade would go rather than stay in the town, and how
/// strongly it is drawn there. What it leaves behind is what the trade pays here.
pub(crate) fn for_the_young(ctx: &Ctx, town: &Town, g: &Group, trade: TradeId) -> Option<(TownId, f64)> {
    let here = ctx.faces.get(town.id.index()).filter(|f| f.bare > 0.0)?;
    best(ctx, town, g, Some(trade), 0.0, earns(ctx, here, Some(trade)), ctx.luck(g.key, "where the young go").nth(trade.0 as i64))
}

pub(crate) fn look_round(ctx: &Ctx, town: &Town, g: &mut Group, out: &mut Out) {
    let years = (ctx.day - g.days.looked_round).max(1) as f64 / calendar::DAYS_IN_YEAR as f64;
    g.days.looked_round = ctx.day;
    if g.kind.lives == LivesOn::Study { return; }
    let Some(here) = ctx.faces.get(town.id.index()).filter(|f| f.bare > 0.0) else { return };
    let homes = g.homes().max(1e-6);
    let owned = g.unearned() / homes;
    // What it has here is what it really has, and not only what the trade is said to pay.
    let now = 0.5 * (earns(ctx, here, g.kind.trade) + owned + g.yearly() / homes);

    // Those who own ground or a mill here stay by it.
    let rooted = match g.kind.lives {
        LivesOn::Property | LivesOn::Business => ctx.given(&OWNERS_LEAVE),
        LivesOn::Savings => ctx.given(&OLD_LEAVE),
        LivesOn::Land if g.kind.trade.is_none() => ctx.given(&OWNERS_LEAVE),
        LivesOn::Land | LivesOn::Shopwork | LivesOn::Office | LivesOn::Study => 1.0,
    };
    let late = ctx.given(&LATE_LEAVE);
    if let Some((to, pull)) = best(ctx, town, g, g.kind.trade, owned, now, ctx.luck(g.key, "look round")) {
        let a_year = ctx.given(&MOVES) * pull / (1.0 + 0.5 * pull) * rooted * years;
        go(ctx, g, to, |age| leaves(late, age) * a_year / (1.0 + a_year), PassWhy::MovedAway, "go", out);
    }
    home_again(ctx, town, g, rooted, years, out);
    in_need(ctx, town, g, years, out);
    g.tidy();
}

/// Some of those who came from elsewhere go home. They miss it, a parent is old, or there is no work
/// here. Nobody goes home to a town that starves.
fn home_again(ctx: &Ctx, town: &Town, g: &mut Group, rooted: f64, years: f64, out: &mut Out) {
    let came: f64 = town.roots.iter().map(|r| r.1).sum();
    if came < 1.0 { return; }
    let from_there = (came / town.face.people.max(1.0)).min(1.0);
    let able = (g.sums.able.own + g.sums.able.other) as f64;
    let idle = if able > 0.0 { g.idle() / able } else { 0.0 };
    let luck = ctx.luck(g.key, "home again");
    let reached = |t: TownId| ctx.look.board.routes.get(town.id).is_some_and(|r| matches!(r.people.get(t), Some(Some(_))));
    let draws: Vec<f64> = town.roots.iter().map(|r| ctx.heard(town.id, g.kind.lives, r.0).filter(|_| reached(r.0)).map_or(0.0, |f| r.1 * well(ctx, f))).collect();
    let Some(i) = luck.nth(0).pick(&draws) else { return };
    // Of all who would go to one of these towns, as many as it is well spoken of.
    let well = draws.iter().sum::<f64>() / came;
    let a_year = ctx.given(&TURNS_BACK) * from_there * well * (1.0 + idle) * rooted * years;
    // Whoever came out to clear ground and has no house on it by the first frost goes back for the winter.
    let a_year = a_year + ctx.given(&WINTERS_AT_HOME) * crate::roofs::winter_finds(ctx, town, g) * from_there * well * years;
    go(ctx, g, town.roots[i].0, |_| a_year / (1.0 + a_year), PassWhy::WentHome, "goes home", out);
}

/// With nothing left to hope for, people go while they can still walk: when they live far worse than
/// people do beyond the sea, or have eaten less than they need for a month. By the nearest port,
/// whether or not anybody comes in through it, if they have the price of a passage. On foot to
/// another town if they have not, and have less than a body needs.
fn in_need(ctx: &Ctx, town: &Town, g: &mut Group, years: f64, out: &mut Out) {
    let hopeless = ctx.given(&HOPELESS) * abroad(&ctx.look, ctx.now);
    let lives = (g.means.life as f64).min(g.means.body as f64).max(0.05);
    if lives >= hopeless && g.means.hungry_months <= 1.0 { return; }
    let Some(routes) = ctx.look.board.routes.get(town.id) else { return };
    let luck = ctx.luck(g.key, "in need");
    // How much less they have than somebody who still hopes. Beyond the sea people live better from
    // year to year, and by that alone nobody here is any hungrier: for the road it is asked how much less
    // they have than a body needs.
    let lack = (hopeless.max(1.0) / lives - 1.0).max(0.0);
    let hungry = (1.0 / lives - 1.0).max(0.0);
    if lack <= 0.0 { return; }
    let late = ctx.given(&LATE_LEAVE);
    // Whoever has no coin for a seat walks to the port. What the board says of a way counts the hours
    // on it, and nobody pays for those: only for a boat has he to have the fare.
    let each = g.sums.last_coin.to_f64() / g.heads().max(1) as f64;
    let port = ctx.faces.iter().enumerate().any(|(t, f)| {
        f.alive && f.harbour && (t == town.id.index() || matches!(routes.people.get(TownId::new(t)), Some(Some(r)) if r.tonne < each || on_foot(ctx, r)))
    });
    // A passage costs so many months of a plain man's pay. Families of one group differ: where the
    // mean could just pay, half of them can.
    let fare = passage(ctx, town);
    let x = each / fare.max(1e-9);
    let pays = if port { x * x / (1.0 + x * x) } else { 0.0 };
    let heads = g.heads().max(1);
    let goes = |a_year: f64| a_year * years / (1.0 + a_year * years);
    let by_ship = goes(ctx.given(&HUNGRY_LEAVE) * lack) * pays;
    let (grown, kids) = g.take(ctx.now, |age| leaves(late, age) * by_ship, true, luck.nth(50));
    let sail = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() + kids.iter().map(|k| k.n[0] + k.n[1]).sum::<u32>();
    if sail > 0 {
        out.sailed += sail;
        // The passage is paid for in coin that leaves the country with the ship, and so does what
        // they have beside it.
        let coin = Coin::from_f64(sail as f64 * each.max(fare)).min(g.sums.last_coin.at_least_none().share((2.0 * sail as f64 / heads as f64).min(1.0)));
        if let (Some(purse), true) = (g.purse, coin.is_some()) {
            g.sums.last_coin -= coin;
            // No bank's paper passes over the sea: what is lacking in silver is fetched for it first.
            let has = ctx.look.books.purse(purse);
            let lacks = (coin - has.metal()).min(has.coin - has.metal());
            if lacks.is_some() { out.tray.book(g.party(), TAG_KIN, BookAct::Cash { purse, of: None, most: lacks }); }
            out.tray.book(g.party(), TAG_KIN, BookAct::Coin { purse, coin: -coin });
        }
    }
    if hungry > 0.0 && let Some(to) = where_bread_is(ctx, town, g.kind.lives, luck.nth(60)) {
        let kind = Kind { town: to, lives: ctx.kit.lives(ctx.kit.common), trade: ctx.kit.common, born: g.kind.born };
        let on_foot = goes(ctx.given(&TAKE_THE_ROAD) * hungry) * (1.0 - pays);
        go_as(ctx, g, kind, |age| leaves(late, age) * on_foot, PassWhy::ByRoad, "takes to the road", out);
    }
}

/// Pounds for a place on a ship for one: some months of what a labourer lives on. It is a price of the
/// world outside, so a bad year here makes it no cheaper.
pub(crate) fn passage(ctx: &Ctx, town: &Town) -> f64 { ctx.given(&PASSAGE_MONTHS) / 12.0 * ctx.given(&SEA_LIFE) * town.plain_living() }

/// The town to which somebody walks who has nothing: where a day's work can be had that feeds him, where
/// few go hungry, by what is told of it here, and the sooner the more is told.
fn where_bread_is(ctx: &Ctx, town: &Town, lives: LivesOn, luck: Chance) -> Option<TownId> {
    let here = ctx.faces.get(town.id.index())?;
    let feeds = |f: &Face| ctx.kit.common.and_then(|t| f.pay.get(t.index())).map_or(0.0, |p| p[MEN]) / f.bare.max(1e-9) * (1.0 - f.hungry);
    let least = feeds(here);
    let draw = |h: &Heard| {
        let (Some(_), Some(f)) = (h.walks, ctx.heard(town.id, lives, h.town).filter(|f| f.bare > 0.0)) else { return 0.0 };
        (feeds(f) - least).max(0.0) * h.weight[lives as usize] as f64
    };
    let draws: Vec<f64> = town.heard.iter().map(draw).collect();
    luck.pick(&draws).map(|i| town.heard[i].town)
}

/// Is it a way that somebody can walk from end to end?
fn on_foot(ctx: &Ctx, route: &ways::Route) -> bool {
    let kind = |link: LinkId| ctx.look.ways.links.get(link).map(|l| ctx.look.facts.way_kinds[l.kind].medium);
    route.links.iter().all(|(link, _)| !matches!(kind(*link), None | Some(Medium::River | Medium::Canal | Medium::Sea | Medium::Air)))
}

/// How readily somebody goes at an age. Most who move are between fifteen and thirty-five
/// (design page 9); `late` is how many of the others do beside them.
pub(crate) fn leaves(late: f64, age: f64) -> f64 {
    late + (1.0 - late) * maths::ease(14.0, 20.0, age) * (1.0 - maths::ease(28.0, 45.0, age))
}

fn go(ctx: &Ctx, g: &mut Group, to: TownId, share: impl Fn(f64) -> f64, why: PassWhy, said: &str, out: &mut Out) {
    let to = Kind { town: to, ..g.kind };
    go_as(ctx, g, to, share, why, said, out);
}

/// So large a part of each age goes to live elsewhere, as another kind of household if need be.
fn go_as(ctx: &Ctx, g: &mut Group, to: Kind, share: impl Fn(f64) -> f64, why: PassWhy, said: &str, out: &mut Out) {
    let before = g.grown_ups();
    let (grown, kids) = g.take(ctx.now, share, true, ctx.luck(g.key, said));
    if grown.is_empty() {
        return;
    }
    let share = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64 / before.max(1) as f64;
    // They take their savings along, and what they are used to live on.
    let coin = g.sums.last_coin.at_least_none().share(share);
    g.sums.last_coin -= coin;
    // Nobody takes a field to another town. His neighbours give him what they have for it.
    let coin = coin + crate::farms::leaves(ctx, g, share, false).0;
    let same = to.trade == g.kind.trade;
    let (income, rent) = (g.sums.part_income(&EARNED, share), g.sums.rent * share as f32);
    let mut p = Pass { grown, kids, coin, income, rent, ..Pass::from(g, to, why) };
    // Whoever comes with nothing but his hands does what anybody can.
    if !same { (p.skill, p.learnt) = (1.0, [1.0; 2]); }
    out.passes.push(p);
}
