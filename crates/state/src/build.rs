//! What a hall has built with public money: whether, what first, how large, and where.
//!
//! What the law asks for is built because it has to be. Anything else is built where the
//! people of the place would give more for it, year by year, than it costs them. So water
//! comes to a large town before a small one, and to a rich one before a poor one, and no
//! rate can climb further than what people get for it.
//!
//! A public body waits for less than others do, so it builds of what is cheapest to own in
//! the long run: its halls are of stone where a contractor's are of timber.
//!
//! Each hall thinks of building on one day of the year, wishes for one thing at a time,
//! saves up a part of the bill first, and has one thing rising at a time. That is what
//! keeps a new school act from emptying the brickyards in one spring.
//!
//! A wish is worth what it costs today and not what it once was thought to cost. On that day of each year, and whenever the
//! mason names another sum, it is weighed anew by the measure by which it was chosen ([`sum_of`]). What is not worth its cost
//! any more is dropped, and the rate falls by what was laid by for it. Only what the law has ordered stays ordered.

use crate::{
    State,
    chores::{self, Reach},
    given::*,
    hall::{Hall, Place, Wish, Wished},
    laws::InForce,
    services::{self, SERVICES, Service, Size},
    slips::Asked,
};
use base::*;
use board::{Call, Look, Plan, ProjectState, ProjectWhat, Tray};
use land::{GroundAct, Plot, PlotWant, SiteUse};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// Pounds a year that a bill of public money comes to: waiting, and paying it back.
pub(crate) fn by_the_year(look: &Look, bill: f64) -> f64 {
    bill / maths::annuity(look.given(&cost::PUBLIC_WAITS), look.given(&PAYS_BACK)).max(1e-6)
}

/// What something costs to build, of the materials that a public body would choose.
pub(crate) fn bill(look: &Look, town: TownId, build: BuildId, size: f64) -> Option<cost::Bill> {
    cost::build_by(look, town, build, size, look.given(&cost::PUBLIC_WAITS))
}

/// What a hall wishes for, or might, as it stands today.
struct Sum {
    what: Wished,
    /// Pounds a year that the town would give for having it.
    worth: f64,
    /// The bill at the prices of today, and pounds a year that go to it when that is paid.
    cost: f64,
    keeps: f64,
}

impl Sum {
    /// How many times what it takes from the town by the year it is worth, if it costs so much to build.
    fn times(&self, look: &Look, cost: f64) -> f64 { self.worth / (by_the_year(look, cost) + self.keeps).max(1e-9) }
    /// The law does not ask whether it pays. Everything else has to.
    fn holds(&self, look: &Look, wish: &Wish, cost: f64) -> bool { wish.paid > 0.0 || self.times(look, cost) > 1.0 }
}

/// Pounds a year that all of a service is worth to those a hall serves, with what they know of what it does for their health.
fn whole_worth(look: &Look, town: TownId, s: &Service, reach: &Reach) -> f64 {
    let why = if s.healthy { 1.0 + look.given(&KNOWS_WHY) * reach.know_why } else { 1.0 };
    s.is_worth(look, town, reach) * why
}

/// The one measure by which something is wished for, and by which the wish is held or dropped. None where nobody can say today what it would cost.
fn sum_of(hall: &Hall, look: &Look, town: TownId, force: &InForce, reach: &Reach, what: Wished) -> Option<Sum> {
    match what {
        Wished::House { service, build, size } => {
            let s = &SERVICES[service as usize];
            let enough = chores::enough(look, hall, s, force, reach);
            let house = bill(look, town, build, size)?;
            // The pipes for its share of the streets are on the same bill in the mind of
            // whoever decides, though they are laid afterwards.
            let pipes = s.net.and_then(|p| look.facts.build(p)).filter(|p| known(look, town, *p));
            let net = pipes.and_then(|p| bill(look, town, p, reach.streets_m * size / enough)).map_or(0.0, |b| by_the_year(look, b.coin) + b.upkeep.0);
            // What stands by now is not wanted twice.
            let helps = size.min((enough - hall.has(service as usize)).max(0.0));
            // Whoever minds the house is in its upkeep ([`cost::Bill::upkeep`]).
            Some(Sum { what, worth: if enough > 0.0 { whole_worth(look, town, s, reach) * helps / enough } else { 0.0 }, cost: house.coin, keeps: house.upkeep.0 + net })
        }
        Wished::Net { service, build, metres } => {
            let s = &SERVICES[service as usize];
            let (feeds, lies) = fed_and_lies(hall, look, town, service as usize, chores::enough(look, hall, s, force, reach), build);
            let bill = bill(look, town, build, metres)?;
            let helps = (metres / reach.streets_m.max(1e-9)).min((feeds - lies).max(0.0));
            Some(Sum { what, worth: whole_worth(look, town, s, reach) * helps, cost: bill.coin, keeps: bill.upkeep.0 })
        }
        Wished::Lake { service, .. } => lake(hall, look, town, reach, service as usize),
        Wished::Work { what } => of_work(look, town, what),
    }
}

/// For how large a part of the streets the works have water, and in how large a part a pipe lies.
fn fed_and_lies(hall: &Hall, look: &Look, town: TownId, service: usize, enough: f64, pipe: BuildId) -> (f64, f64) { ((hall.has(service) / enough.max(1e-9)).min(1.0), lies_before(look, town, pipe)) }

/// A works on a river that has too little for it in the dry months wants a lake above the town. What is
/// lacking is that part of what water is worth, for as long as the streams are low. None where there is enough, or no valley.
fn lake(hall: &Hall, look: &Look, town: TownId, reach: &Reach, service: usize) -> Option<Sum> {
    let s = &SERVICES[service];
    let lifts = cost::lifts_m3_s(look, look.facts.build(s.build)?, hall.has(service));
    let drinks = if lifts > 0.0 { cost::town_drinks(look, town).counts_on() } else { f64::INFINITY };
    if drinks >= lifts * 0.95 { return None; }
    let l = cost::town_lake(look, town, hall.who, lifts - drinks)?;
    let what = Wished::Lake { service: service as u8, build: l.build, reach: l.site.reach, along_m: l.site.along_m, high_m: l.site.high_m, main_m: l.main_m, has: drinks / lifts };
    let worth = whole_worth(look, town, s, reach) * (1.0 - drinks / lifts) * look.given(&cost::given::DRY_DAYS) / rate::YEAR;
    Some(Sum { what, worth, cost: l.coin, keeps: l.upkeep.0 })
}

/// What whoever builds has drawn up for the town, by his own sums of this season.
fn of_work(look: &Look, town: TownId, what: board::TownWorkWhat) -> Option<Sum> {
    let w = look.board.town_works.iter().find(|w| w.town == town && w.what == what)?;
    Some(Sum { what: Wished::Work { what }, worth: w.gains.to_f64().0, cost: w.cost.to_f64(), keeps: 0.0 })
}

/// It wishes for that no more. What was laid by for it is there for the needs of the day, and the rate falls by it. (What the government has laid by is for the houses
/// that the law has ordered of the towns, and not for one of its own.)
fn drops_wish(hall: &mut Hall) {
    hall.wish = None;
    if hall.who != Party::State { hall.laid_by = 0.0; }
}

/// Tells that a town or the government has given up what it had saved for, because it costs more than it is worth.
fn tell_dropped(look: &Look, tray: &mut Tray, town: TownId, hall_of_state: bool, wish: &Wish, cost: f64) {
    let (Wished::House { build, .. } | Wished::Net { build, .. } | Wished::Lake { build, .. }) = wish.what else { return };
    tray.tell(board::Happening {
        day: look.day,
        what: board::What::LawChanged,
        of: vec![board::Thing::Town(town)],
        at: look.board.towns.get(town).map(|l| l.middle),
        said: Said::new(if hall_of_state { "state.drops" } else { "state.drops.town" }).with(Arg::Town(town)).with(Arg::Build(build)),
        because: Some(Said::new("state.because.too_dear").with(Arg::Coin(Coin::from_f64(cost))).with(Arg::Coin(Coin::from_f64(wish.cost)))),
        weight: 0.4,
    });
}

/// Once a year it asks anew what its wishes cost today, and whether they are worth that.
fn asks_again(hall: &mut Hall, look: &Look, town: TownId, force: &InForce, reach: &Reach) {
    let anew = |w: &Option<Wish>| {
        let w = w.as_ref()?;
        match sum_of(hall, look, town, force, reach, w.what) {
            Some(sum) => Some(sum.holds(look, w, sum.cost).then_some((sum.what, sum.cost))),
            // The river gives enough by now, or there is no valley any more.
            None if matches!(w.what, Wished::Lake { .. }) => Some(None),
            None => None,
        }
    };
    let (wish, own) = (anew(&hall.wish), anew(&hall.own));
    match (wish, &mut hall.wish) {
        (Some(None), _) => drops_wish(hall),
        (Some(Some(now)), Some(w)) => (w.what, w.cost) = now,
        _ => {}
    }
    match (own, &mut hall.own) {
        (Some(None), _) => (hall.own, hall.own_laid) = (None, 0.0),
        (Some(Some(now)), Some(w)) => (w.what, w.cost) = now,
        _ => {}
    }
}

/// Once a year: what is lacking most?
pub(crate) fn think(hall: &mut Hall, look: &Look, force: &InForce, reach: &Reach) {
    let Some(town) = hall.town else { return };
    // A wish it could not save for in twice the time it had meant to is given up.
    let saves = |w: &Option<Wish>| w.as_ref().is_some_and(|w| look.day.years_since(w.since) < 2.0 * look.given(&SAVES_FOR));
    // And what whoever builds has drawn up is saved for as long as it stands on his list: he takes it off when it was begun without the hall, or would not pay any more.
    let is_off = |w: &Option<Wish>| matches!(w, Some(Wish { what: Wished::Work { what }, .. }) if !look.board.town_works.iter().any(|x| x.town == town && x.what == *what));
    if !saves(&hall.own) || is_off(&hall.own) { (hall.own, hall.own_laid) = (None, 0.0); }
    if is_off(&hall.wish) { drops_wish(hall); }
    asks_again(hall, look, town, force, reach);
    let waits = hall.rising.is_some() || saves(&hall.wish);
    // What is on its way for the law, or wished for by it, is paid by everybody. Beside that the town may wish for one thing of its own.
    let by_law = hall.rising.as_ref().map(|r| &r.0).or(hall.wish.as_ref()).is_some_and(|w| w.paid > 0.0);
    if waits && (!by_law || hall.own.is_some()) { return; }
    if !waits { hall.wish = None; }
    // How much more a year it is worth than it costs, in times of the cost. The law's own
    // wishes come before all others.
    let (mut best, mut own): (Option<(f64, Wish)>, Option<(f64, Wish)>) = (None, None);
    // Its own wish outlives the law's house beside which it was made. Nobody wishes for the same quay or the same lake a second time.
    let had = hall.own.as_ref().map(|w| w.what);
    let twice = |w: &Wished| match (&had, w) {
        (Some(Wished::Lake { .. }), Wished::Lake { .. }) => true,
        (Some(Wished::Work { what: a }), Wished::Work { what: b }) => a == b,
        _ => false,
    };
    let mut offer = |times: f64, sum: Sum, paid: f64| {
        let wish = Wish { what: sum.what, cost: sum.cost, paid, since: look.day };
        if twice(&wish.what) { return; }
        // Whoever builds draws up the one, and the other is a wall in the hills. Neither has a place in the hall's own list of what is going up.
        let alone = wish.paid <= 0.0 && matches!(wish.what, Wished::Work { .. } | Wished::Lake { .. });
        if alone && own.as_ref().is_none_or(|b| times > b.0) { own = Some((times, wish.clone())); }
        if best.as_ref().is_none_or(|b| times > b.0) { best = Some((times, wish)); }
    };
    let at_a_lake = look.board.projects_alive().any(|(_, p)| p.for_whom == hall.who && matches!(p.what, ProjectWhat::Dam { .. }));
    for (n, s) in SERVICES.iter().enumerate() {
        if !chores::is_ours(hall, s) { continue; }
        let Some(build) = look.facts.build(s.build) else { continue };
        let b = &look.facts.builds[build];
        let enough = chores::enough(look, hall, s, force, reach);
        let paid = s.paid(force);
        let gap = enough - hall.has(n);
        // Somebody pays for pupils only where the law says so.
        if enough <= 0.0 || (paid <= 0.0 && s.worth.is_none()) { continue; }

        if !at_a_lake && let Some(sum) = lake(hall, look, town, reach, n) {
            let times = sum.times(look, sum.cost);
            if times > 1.0 { offer(times, sum, paid); }
        }

        // Pipes first, where the works could feed more streets than it reaches.
        let pipes = s.net.and_then(|p| look.facts.build(p)).filter(|p| known(look, town, *p));
        if s.net.is_some() && pipes.is_none() { continue; }
        if let Some(p) = pipes {
            let (feeds, lies) = fed_and_lies(hall, look, town, n, enough, p);
            if feeds > lies + 0.1 {
                let what = Wished::Net { service: n as u8, build: p, metres: (feeds - lies) * reach.streets_m };
                if let Some(sum) = sum_of(hall, look, town, force, reach, what) {
                    let times = sum.times(look, sum.cost);
                    if times > 1.0 { offer(times, sum, paid); }
                }
                continue;
            }
        }
        // A tenth too little is no cause to build.
        if gap <= enough * 0.1 || !known(look, town, build) { continue; }
        for part in [1.0, 0.5, 0.25] {
            let size = (gap * part).min(b.sizes[1]);
            if size < b.sizes[0] { break; }
            let Some(sum) = sum_of(hall, look, town, force, reach, Wished::House { service: n as u8, build, size }) else { break };
            if paid > 0.0 {
                // The law does not ask whether it pays. The larger need goes first.
                offer(1000.0 * (1.0 + gap / enough), sum, paid);
                break;
            }
            let times = sum.times(look, sum.cost);
            if times > 1.0 { offer(times, sum, paid); }
        }
    }
    // What whoever builds has drawn up for the town and nobody has the coin for: by the same measure as everything else.
    if hall.who == Party::Council(town) {
        for sum in look.board.town_works.iter().filter(|w| w.town == town).filter_map(|w| of_work(look, town, w.what)) {
            let times = sum.times(look, sum.cost);
            if times > 1.0 { offer(times, sum, 0.0); }
        }
    }
    if !waits { hall.wish = best.map(|b| b.1); }
    let by_law = waits || hall.wish.as_ref().is_some_and(|w| w.paid > 0.0);
    if by_law && hall.own.is_none() { hall.own = own.map(|o| o.1); }
}

/// The share of the homes in the town itself before whose door such a pipe lies.
pub(crate) fn lies_before(look: &Look, town: TownId, build: BuildId) -> f64 { look.board.led(town, build).map_or(0.0, |l| l.reach[0] as f64) }

fn known(look: &Look, town: TownId, build: BuildId) -> bool { look.facts.builds[build].knows.iter().all(|i| look.board.knows(town, *i)) }

/// Which service a wish is for. None for a quay or a road, which are nobody's service.
pub(crate) fn service_of(w: &Wish) -> Option<usize> {
    match w.what {
        Wished::House { service, .. } | Wished::Net { service, .. } | Wished::Lake { service, .. } => Some(service as usize),
        Wished::Work { .. } => None,
    }
}

/// Pounds a year it has to lay by for what it wishes for.
pub(crate) fn saving(hall: &Hall, look: &Look) -> f64 {
    let put_up = hall.wish.as_ref().map_or(0.0, |w| w.cost * look.given(&PUT_UP));
    put_up / look.given(&SAVES_FOR).max(0.1)
}

/// The same for what the town would have for itself beside the law's.
pub(crate) fn saving_for_itself(hall: &Hall, look: &Look) -> f64 { hall.own.as_ref().map_or(0.0, |w| w.cost * look.given(&PUT_UP)) / look.given(&SAVES_FOR).max(0.1) }

/// Has it laid by enough for that? Then it is begun, and the law's house waits no longer for it than before.
pub(crate) fn start_its_own(hall: &mut Hall, look: &Look, tray: &mut Tray) {
    let (Some(town), Some(purse)) = (hall.town, hall.purse) else { return };
    let laid = hall.own_laid.min(hall.coin(look) - hall.laid_by - hall.held);
    let Some(mut w) = hall.own.clone().filter(|w| laid >= w.cost * look.given(&PUT_UP)) else { return };
    // Whoever has drawn it up names the sum of today.
    if let Wished::Work { what } = w.what && let Some(sum) = of_work(look, town, what) {
        w.cost = sum.cost;
        if !sum.holds(look, &w, sum.cost) { (hall.own, hall.own_laid) = (None, 0.0); return; }
        if laid < w.cost * look.given(&PUT_UP) { hall.own = Some(w); return; }
    }
    match w.what {
        Wished::Work { what } => tray.call(Call::GoAhead { town, what, own: Coin::from_f64(laid.min(w.cost)) }),
        Wished::Lake { build, reach, along_m, high_m, main_m, has, .. } => {
            let what = ProjectWhat::Dam { build, reach, along_m: along_m as f32, high_m: high_m as f32, main_m: main_m as f32 };
            let why = Said::new("state.why.lake").with(Arg::Build(build)).with(Arg::Number(has, Unit::Share));
            tray.call(Call::Build(Box::new(Plan { for_whom: hall.who, purse, town, what, plot: None, cost: Coin::from_f64(w.cost), a_year: ByYear::of(by_the_year(look, w.cost)).kept(), own: Coin::from_f64(laid.min(w.cost)), why })));
        }
        _ => {}
    }
    (hall.own, hall.own_laid) = (None, 0.0);
}

/// A law that is no more pays for nothing that was ordered while it stood: what is only wished for is wished for no
/// more, unless it is worth its cost, and what is going up is the town's own to finish.
pub(crate) fn as_the_law_stands(hall: &mut Hall, force: &InForce) {
    let of = |w: &Wish| service_of(w).map(|s| &SERVICES[s]);
    for w in hall.wish.iter_mut().chain(hall.rising.as_mut().map(|r| &mut r.0)) { w.paid = w.paid.min(of(w).map_or(0.0, |s| s.paid(force))); }
    if hall.wish.as_ref().is_some_and(|w| w.paid <= 0.0 && of(w).is_some_and(|s| s.worth.is_none())) { hall.wish = None; }
}

/// What the law asks for whole and nobody can pay for whole is begun with a half of it: when half of the years
/// have gone by in which the coin for it should have come together and it is not there, a school for
/// half as many children is wished for, and the rest when that one stands.
pub(crate) fn asks_for_less(hall: &mut Hall, look: &Look, held: f64) {
    let Some(town) = hall.town else { return };
    let Some(w) = hall.wish.as_mut().filter(|w| w.paid > 0.0 && held < w.cost * look.given(&PUT_UP) && look.day.years_since(w.since) > look.given(&SAVES_FOR) / 2.0) else { return };
    let Wished::House { build, size, .. } = &mut w.what else { return };
    let least = look.facts.builds[*build].sizes[0];
    if *size <= least { return; }
    let half = (*size / 2.0).max(least);
    let Some(bill) = bill(look, town, *build, half) else { return };
    *size = half;
    (w.cost, w.since) = (bill.coin, look.day);
}

/// What is still wanting for a house that the law has ordered and that is going up: pounds beyond what has
/// been paid for it and what lies in the builders' own purse, and which project it is. Its bill was drawn
/// up when it was begun, and by now it may be another.
pub(crate) fn wanting(hall: &Hall, look: &Look) -> Option<(ProjectId, f64)> {
    let (wish, _) = hall.rising.as_ref().filter(|r| r.0.paid > 0.0)?;
    let Wished::House { build, .. } = wish.what else { return None };
    let ours = |p: &board::ProjectLine| {
        p.for_whom == hall.who
            && matches!(p.state, ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped)
            && matches!(p.what, ProjectWhat::Public { build: b, .. } if b == build)
    };
    let (id, line) = look.board.projects.iter().find(|p| ours(p.1))?;
    let has: f64 = look.books.purses_of(Party::Project(id)).into_iter().map(|p| look.books.can_pay(p).to_f64()).sum();
    Some((id, (line.bill.to_f64() - line.spent.to_f64() - has).max(0.0)))
}

/// The mason has named his price, and `spare` is there for it: can it begin? If that is more than it was thought to be, it is asked again whether it is worth it. If it is not
/// nobody saves for it any longer. If it is, the town saves on, with the true sum in mind. A council once wrote such a sum down and asked nobody: its water works were to cost
/// 42 pounds and then 60,343, and for ten years it took nearly all the coin of a country for them.
fn hears(hall: &mut Hall, look: &Look, tray: &mut Tray, sum: Option<Sum>, cost: f64, spare: f64) -> bool {
    let (Some(town), Some(wish)) = (hall.town, hall.wish.clone()) else { return false };
    if cost > wish.cost && sum.is_some_and(|s| !s.holds(look, &wish, cost)) {
        drops_wish(hall);
        tell_dropped(look, tray, town, hall.who == Party::State, &wish, cost);
        return false;
    }
    if spare < cost * look.given(&PUT_UP) {
        if let Some(w) = &mut hall.wish { w.cost = cost; }
        return false;
    }
    true
}

/// Is there enough in the chest to begin, with what the government holds ready for it (`held`)? Then a place is
/// found and the work is handed on.
pub(crate) fn start(hall: &mut Hall, look: &Look, tray: &mut Tray, force: &InForce, reach: &Reach, held: f64) -> bool {
    let (Some(town), Some(purse)) = (hall.town, hall.purse) else { return false };
    let Some(wish) = hall.wish.clone().filter(|_| hall.rising.is_none()) else { return false };
    // What the next weeks need stays in the chest, but for what was laid by for this. What the government has
    // laid by is for the houses that the law has ordered of the towns, and not for one of its own.
    let weeks = hall.need / 12.0 * look.given(&IN_HAND) / 2.0;
    // Nor is what the town has laid by for a thing of its own ([`Hall::own`]) there for a school, nor what others have paid for papers
    // that it has not had written yet ([`Hall::held`]).
    let coin = (hall.coin(look) - hall.own_laid - hall.held).max(0.0);
    let there = if hall.who == Party::State { hall.at_hand(look) - weeks } else { (coin - weeks).max(hall.laid_by.min(coin)) };
    let spare = there.max(0.0) + held;
    if spare < wish.cost * look.given(&PUT_UP) { return false; }
    let begins = match wish.what {
        Wished::House { service, build, size } => {
            let Some((plot, ground)) = ground_for(hall, look, town, build, size, force) else { return false };
            let Some(bill) = bill(look, town, build, size) else { return false };
            let s = &SERVICES[service as usize];
            let met = (hall.has(service as usize) / chores::enough(look, hall, s, force, reach).max(1e-9)).min(1.0);
            let why = Said::new(if wish.paid > 0.0 { "state.why.law" } else { "state.why.worth" }).with(Arg::Build(build)).with(Arg::Number(met, Unit::Share));
            Some((ProjectWhat::Public { build, size: size as f32 }, Some(plot), bill.coin + ground, why))
        }
        Wished::Net { build, metres, .. } => {
            let Some(bill) = bill(look, town, build, metres) else { return false };
            Some((ProjectWhat::Net { build, km: (metres / 1000.0) as f32, streets: Vec::new() }, None, bill.coin, Said::new("state.why.pipes").with(Arg::Build(build))))
        }
        Wished::Lake { build, reach, along_m, high_m, main_m, has, .. } => {
            let what = ProjectWhat::Dam { build, reach, along_m: along_m as f32, high_m: high_m as f32, main_m: main_m as f32 };
            Some((what, None, wish.cost, Said::new("state.why.lake").with(Arg::Build(build)).with(Arg::Number(has, Unit::Share))))
        }
        Wished::Work { .. } => None,
    };
    let cost = match (&begins, wish.what) {
        (Some(b), _) => b.2,
        (None, Wished::Work { what }) => of_work(look, town, what).map_or(wish.cost, |s| s.cost),
        _ => wish.cost,
    };
    let sum = if cost > wish.cost { sum_of(hall, look, town, force, reach, wish.what) } else { None };
    if !hears(hall, look, tray, sum, cost, spare) { return false; }
    let Some((what, plot, cost, why)) = begins else {
        // Whoever drew it up begins it.
        if let Wished::Work { what } = wish.what { tray.call(Call::GoAhead { town, what, own: Coin::from_f64(spare.min(cost)) }); }
        hall.wish = None;
        hall.laid_by = 0.0;
        return true;
    };
    let own = spare.min(cost);
    let runs = match wish.what {
        Wished::House { service, build, size } if wish.paid > 0.0 => {
            let house = Place { service, build, site: SiteId(u32::MAX), size, built: look.day.year() as i16, cost, upkeep: 0.0, without: Vec::new(), recipe: chores::way_known(look, town, build) };
            chores::place(look, hall, usize::MAX, &house, town, force, reach).cost
        }
        _ => 0.0,
    };
    tray.call(Call::Build(Box::new(Plan {
        for_whom: hall.who,
        purse,
        town,
        what,
        plot,
        cost: Coin::from_f64(cost),
        // What the rate, or the law, sets aside for it each year from now on. The law pays its teachers too, so
        // to those who wrote it a week without the house is worth a week of all of that.
        a_year: ByYear::of(by_the_year(look, cost) + runs).kept(),
        own: Coin::from_f64(own),
        why,
    })));
    hall.rising = Some((Wish { cost, ..wish }, look.day));
    hall.wish = None;
    if hall.who != Party::State { hall.laid_by = 0.0; }
    true
}

/// Plots for a public building, looked for close to the middle first and further out only where
/// nothing is found: everybody walks there, some of them every week, so it stands among the
/// houses and not on whatever ground a quarter of an hour away is the most level. None of them
/// lies across a street.
fn plots_near(look: &Look, at: Spot, want: &PlotWant, chance: Chance) -> Vec<Plot> {
    const RINGS: [f64; 4] = [0.12, 0.25, 0.5, 1.0];
    for share in RINGS {
        let near = PlotWant { within_m: want.within_m * share, ..want.clone() };
        let found: Vec<Plot> = look.land.plots(at, &near, look.facts, chance).into_iter().filter(|p| !lies_across_a_street(look, &p.edge) && !lies_over_a_river(look, at, p.gate)).collect();
        if !found.is_empty() { return found; }
    }
    Vec::new()
}

/// Would one have to cross a river to get there? There may be no bridge.
fn lies_over_a_river(look: &Look, from: Spot, to: Spot) -> bool {
    /// One can step or wade over anything less.
    const WADED_M: f32 = 4.0;
    let way = base::geo::Bounds::of(&[from, to]);
    look.land.reaches.iter().filter(|(_, r)| r.wide_m > WADED_M && r.line.bounds().meets(&way)).any(|(_, r)| r.line.0.windows(2).any(|w| base::geo::cross(from, to, w[0], w[1])))
}

fn lies_across_a_street(look: &Look, edge: &Ring) -> bool {
    /// Half a street from wall to wall, and a step.
    const HALF_M: f64 = 7.0;
    let corners = &edge.0;
    let near = |s: Spot| edge.holds(s) || (0..corners.len()).any(|i| Line(vec![corners[i], corners[(i + 1) % corners.len()]]).nearest(s).is_some_and(|n| n.2 < HALF_M));
    look.land.streets_in(&edge.bounds().grown(HALF_M), look.day).into_iter().any(|s| {
        let line = &look.land.streets[s].line;
        let steps = (line.length_m() / 4.0).ceil().max(1.0) as usize;
        (0..=steps).filter_map(|k| line.at(line.length_m() * k as f64 / steps as f64)).any(|(s, _)| near(s))
    })
}

/// The cheapest ground near the middle of the town, with what it costs to have and level.
fn ground_for(hall: &Hall, look: &Look, town: TownId, build: BuildId, size: f64, force: &InForce) -> Option<(Plot, f64)> {
    let b = &look.facts.builds[build];
    let want = plot_want(b, size, look.given(&LOOKS_WITHIN), hall.who);
    let middle = look.board.towns.get(town)?.middle;
    plots_near(look, middle, &want, look.luck(hall.key, "a place for a public building"))
        .into_iter()
        .filter_map(|p| {
            let ground = cost::ground(look, town, &p.work).coin + cost::clearing_for(look, town, &p.work, hall.who, force.force_sale)?;
            Some((p, ground))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.gate.cmp(&b.0.gate)))
}

fn plot_want(b: &facts::Build, size: f64, within_m: f64, who: Party) -> PlotWant {
    PlotWant {
        floor_m2: b.floor_m2 * size,
        yard_m2: b.yard_m2 * size,
        steepest: b.steepest,
        weighs_t_m2: b.weighs_t_m2,
        on_water: None,
        over: None,
        within_m,
        mine: Some(who),
    }
}

/// Seats in the churches of a town's villages.
pub(crate) fn seats_in_villages(look: &Look, town: TownId, parish: &[(BuildId, SiteId, i16)]) -> f64 {
    let stands = parish.iter().filter_map(|(build, site, _)| Some((&look.facts.builds[*build], look.land.sites.get(*site).filter(|s| s.gone.is_none() && s.holder == Party::Council(town))?)));
    stands.map(|(b, s)| (s.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).clamp(b.sizes[0], b.sizes[1]) * b.rooms).sum()
}

/// Puts a finished house into the hall's care. One that nobody keeps for everybody, such as
/// a quay, is not on the list and has no chores.
pub(crate) fn add_place(hall: &mut Hall, look: &Look, build: BuildId, size: f64, site: SiteId, built: i16, cost: f64) {
    let Some(service) = Service::of_build(look.facts, build) else { return };
    if hall.places.iter().any(|p| p.site == site) { return; }
    let mut p = Place { service: service as u8, build, site, size, built, cost, upkeep: 0.0, recipe: None, without: Vec::new() };
    if let Some(t) = hall.town { look_after(&mut p, look, t); }
    hall.places.push(p);
}

/// Houses that somebody else had built and has given to the hall: the market hall of the founders of a
/// town. The churches of its villages (`parish`) are on a list of their own. Walls that were given up half built are the hall's too, and
/// no house: it goes on wishing for one, and whoever builds it goes on from them.
pub(crate) fn finds(hall: &mut Hall, look: &Look, parish: &[(BuildId, SiteId, i16)]) {
    let only_walls = |site: SiteId| look.board.projects.iter().rev().find(|(_, p)| p.site == Some(site)).is_some_and(|(_, p)| p.state == ProjectState::GivenUp);
    let given: Vec<(BuildId, f64, SiteId, i16)> = look
        .land
        .sites
        .iter()
        .filter(|(id, s)| s.gone.is_none() && s.holder == hall.who && !hall.places.iter().any(|p| p.site == *id) && !parish.iter().any(|p| p.1 == *id))
        .filter_map(|(id, s)| {
            let SiteUse::Public(build) = s.what else { return None };
            if only_walls(id) { return None; }
            let b = &look.facts.builds[build];
            Some((build, (s.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).clamp(b.sizes[0], b.sizes[1]), id, s.since.year() as i16))
        })
        .collect();
    for (build, size, site, built) in given { add_place(hall, look, build, size, site, built, 0.0); }
}

/// Once a year: what a house costs to keep now, and the best way to do in it what it is for.
pub(crate) fn look_after(p: &mut Place, look: &Look, town: TownId) {
    // A town of which nobody has written down a price yet cannot be reckoned with.
    if town.index() >= look.board.wares.rows() || town.index() >= look.board.known.rows() { return; }
    if let Some(bill) = bill(look, town, p.build, p.size) {
        // Whoever minds it the hall hires itself, among its chores.
        p.upkeep = (bill.upkeep - bill.minding).0;
        if p.cost <= 0.0 { p.cost = bill.coin; }
    }
    // Somebody may sell this year what nobody had in the last.
    p.without.clear();
    p.recipe = chores::way_known(look, town, p.build);
}

/// Lets go of what this hall is waiting for, if that is what is spoken of. It can be a road as
/// well, or something that the player put there.
fn no_longer_waits(hall: &mut Hall, what: &ProjectWhat) {
    let (ProjectWhat::Public { build: of, .. } | ProjectWhat::Net { build: of, .. } | ProjectWhat::Dam { build: of, .. }) = what else { return };
    let waited = hall.rising.as_ref().is_some_and(|r| matches!(r.0.what, Wished::House { build, .. } | Wished::Net { build, .. } | Wished::Lake { build, .. } if build == *of));
    if waited { hall.rising = None; }
}

/// A project for this hall is given up. If it was the house it waits for, it is free to wish
/// for one again; `building` has told why.
pub(crate) fn given_up(hall: &mut Hall, what: &ProjectWhat) { no_longer_waits(hall, what); }

/// A project for this hall is finished. `building` has told the news of it.
pub(crate) fn built(hall: &mut Hall, look: &Look, what: &ProjectWhat, site: Option<SiteId>, cost: Coin) {
    no_longer_waits(hall, what);
    match what {
        ProjectWhat::Public { build, size } => {
            if let Some(site) = site { add_place(hall, look, *build, *size as f64, site, look.day.year() as i16, cost.to_f64()); }
        }
        // Pipes lie in the streets, and `building` keeps the list of those.
        _ => {}
    }
}

/// What stood in an old town before anybody can remember: whose it is, the middle of the town,
/// which services, and for how many people and students.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct OfOld {
    whose: Party,
    at: Spot,
    keys: Vec<String>,
    people: f64,
    students: f64,
    /// Ground that was kept for some of them when the streets were laid.
    kept: Vec<board::OldYard>,
}

impl OfOld {
    pub fn new(whose: Party, town: &board::FirstTown, keys: &[&str], people: f64, students: f64) -> OfOld {
        OfOld { whose, at: town.at, keys: keys.iter().map(|k| k.to_string()).collect(), people, students, kept: town.kept.clone() }
    }
}

/// Finds ground for the houses of old and puts them there without a bill. One stands when the
/// ground is had, and where there is none it never stood.
pub(crate) fn of_old(state: &mut State, look: &Look, tray: &mut Tray, old: &OfOld) {
    let key = match old.whose {
        Party::Council(t) => match state.councils.get(t) { Some(c) => c.hall.key, None => return },
        _ => state.hall.key,
    };
    let town = match old.whose { Party::Council(t) => Some(t), _ => state.hall.town };
    let mut taken: Vec<Ring> = Vec::new();
    for service in &old.keys {
        let Some(n) = Service::find(service) else { continue };
        let s = &SERVICES[n];
        let Some(build) = look.facts.build(s.build) else { continue };
        let b = &look.facts.builds[build];
        // Where ground was kept for it, it stands there, and as large as the ground is.
        let mut stood = false;
        for k in old.kept.iter().filter(|k| k.what == build) {
            let size = (k.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).clamp(b.sizes[0], b.sizes[1]);
            let level_m = look.land.ground_work(&k.edge, b.weighs_t_m2, look.facts).level_m;
            let tag = state.slips.write(look.day, Asked::Ground { whose: old.whose, build, size, built: k.built as i16 });
            tray.ground(old.whose, tag, GroundAct::Take { holder: old.whose, what: SiteUse::Public(build), edge: k.edge.clone(), gate: k.gate, level_m, town });
            taken.push(k.edge.clone());
            stood = true;
        }
        if stood { continue; }
        let rooms = if b.rooms > 0.0 { b.rooms } else { 1.0 };
        let size = match s.size {
            Size::Heads(each) => look.given(each) * old.people / 1000.0 / rooms,
            Size::Students => old.students / rooms,
            _ => b.sizes[0],
        };
        let size = size.clamp(b.sizes[0], b.sizes[1]);
        let luck = look.chance.who(key).why("built before the game").who(b.key);
        // Between the oldest church and yesterday, each somewhen.
        let built = luck.between(1150.0, look.day.year() as f64) as i16;
        let want = plot_want(b, size, look.given(&LOOKS_WITHIN), old.whose);
        let mut plots = plots_near(look, old.at, &want, look.luck(key, "ground of old").who(b.key));
        // Two asked for on one evening do not know of each other.
        plots.retain(|p| taken.iter().all(|t| !t.bounds().grown(4.0).meets(&p.edge.bounds())));
        let Some(plot) = plots.into_iter().min_by(|a, b| a.gate.far(old.at).total_cmp(&b.gate.far(old.at)).then(a.gate.cmp(&b.gate))) else { continue };
        taken.push(plot.edge.clone());
        let tag = state.slips.write(look.day, Asked::Ground { whose: old.whose, build, size, built });
        let act = GroundAct::Take { holder: old.whose, what: SiteUse::Public(build), edge: plot.edge, gate: plot.gate, level_m: plot.work.level_m, town };
        tray.ground(old.whose, tag, act);
    }
}

/// A church in every village of the old country to which some hundreds belong, those on the farms round it among them. They have stood for
/// centuries and belong to the council, who is the parish as well: the menders ask it for their
/// keep. They are no part of what it plans for the town.
pub(crate) fn village_churches(state: &mut State, look: &Look, tray: &mut Tray) {
    let Some((service, build)) = Service::find("church").map(|n| &SERVICES[n]).and_then(|s| Some((s, look.facts.build(s.build)?))) else { return };
    let b = &look.facts.builds[build];
    let Size::Heads(seats) = service.size else { return };
    let from = look.given(&CHURCH_FROM);
    let villages: Vec<(TownId, &board::VillageLine)> = look
        .board
        .villages_alive()
        .filter(|(_, v)| v.everybody() as f64 >= from)
        .filter_map(|(_, v)| Some((v.town.filter(|t| look.board.towns.get(*t).is_some_and(|t| t.is_town()))?, v)))
        .collect();
    let plots: Vec<Option<Plot>> = villages
        .par_iter()
        .map(|(town, v)| {
            let size = (look.given(seats) * v.everybody() as f64 / 1000.0 / b.rooms.max(1.0)).clamp(b.sizes[0], b.sizes[1]);
            let want = plot_want(b, size, look.given(&LOOKS_WITHIN) / 2.0, Party::Council(*town));
            let plots = plots_near(look, v.at, &want, look.luck(v.key, "where the church stands"));
            plots.into_iter().min_by(|a, b| a.gate.far(v.at).total_cmp(&b.gate.far(v.at)).then(a.gate.cmp(&b.gate)))
        })
        .collect();
    for ((town, v), plot) in villages.iter().zip(plots) {
        let Some(plot) = plot else { continue };
        let built = look.chance.who(v.key).why("when its church was built").between(1100.0, look.day.year() as f64) as i16;
        let tag = state.slips.write(look.day, Asked::Church { build, built });
        tray.ground(Party::Council(*town), tag, GroundAct::Take { holder: Party::Council(*town), what: SiteUse::Public(build), edge: plot.edge, gate: plot.gate, level_m: plot.work.level_m, town: Some(*town) });
    }
}

/// What a service is called where it is spoken of.
pub(crate) fn word(service: usize) -> Word { Word::from(format!("state.service.{}", SERVICES[service].key)) }

/// Whether the facts still name everything in the list: asked by the monthly check.
pub(crate) fn unknown(look: &Look) -> Vec<&'static str> {
    let named = [services::SILVER, services::LIGHT, services::ROOM, services::CARE];
    let mut out: Vec<&'static str> = SERVICES.iter().flat_map(|s| [Some(s.build), s.net]).flatten().filter(|b| look.facts.build(b).is_none()).collect();
    if look.facts.good(named[0]).is_none() { out.push(named[0]); }
    out.extend(named[1..].iter().filter(|w| look.facts.want(w).is_none()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use board::{Board, TownWork, TownWorkWhat};
    use books::Books;

    #[derive(Default)]
    struct Small { facts: facts::Catalogue, givens: Givens, board: Board, books: Books, land: land::Land, ways: ways::Ways }

    impl Small {
        fn look(&self) -> Look<'_> { Look { day: Day(0), facts: &self.facts, givens: &self.givens, board: &self.board, books: &self.books, land: &self.land, ways: &self.ways, chance: Chance::new(1) } }
    }

    const TOWN: TownId = TownId(0);

    /// A hall that wishes for a house of 42 pounds, has laid by for it, and would give four pounds a year for having it.
    fn wishes(paid: f64) -> (Hall, Sum) {
        let what = Wished::House { service: 0, build: BuildId(0), size: 1.0 };
        let hall = Hall { wish: Some(Wish { what, cost: 42.0, paid, since: Day(0) }), laid_by: 12.6, ..Hall::new(Party::Council(TOWN), Key(1), TOWN) };
        (hall, Sum { what, worth: 4.0, cost: 42.0, keeps: 1.0 })
    }

    #[test]
    fn a_wish_that_costs_a_thousand_times_as_much_is_gone_the_same_day() {
        let (small, mut tray) = (Small::default(), Tray::new());
        let look = small.look();
        let (mut hall, sum) = wishes(0.0);
        let laid_by_in_a_year = saving(&hall, &look);
        assert!(laid_by_in_a_year > 0.0);
        assert!(!hears(&mut hall, &look, &mut tray, Some(sum), 42_000.0, 12.6));
        assert!(hall.wish.is_none());
        // The rate is what is laid by for it and what the chest has too little: both are less.
        assert_eq!((saving(&hall, &look), hall.laid_by), (0.0, 0.0));
        assert_eq!(tray.tells.len(), 1);
    }

    #[test]
    fn a_wish_that_is_a_little_dearer_is_saved_for_with_the_true_sum() {
        let (small, mut tray) = (Small::default(), Tray::new());
        let (mut hall, sum) = wishes(0.0);
        assert!(!hears(&mut hall, &small.look(), &mut tray, Some(sum), 45.0, 12.6));
        assert_eq!((hall.wish.as_ref().map(|w| w.cost), hall.laid_by), (Some(45.0), 12.6));
        let (_, sum) = wishes(0.0);
        assert!(hears(&mut hall, &small.look(), &mut tray, Some(sum), 45.0, 14.0));
    }

    #[test]
    fn what_the_law_orders_stays_ordered() {
        let (small, mut tray) = (Small::default(), Tray::new());
        let (mut hall, sum) = wishes(1.0);
        assert!(!hears(&mut hall, &small.look(), &mut tray, Some(sum), 42_000.0, 12.6));
        assert_eq!(hall.wish.map(|w| w.cost), Some(42_000.0));
    }

    #[test]
    fn a_quay_that_has_become_dear_is_dropped_when_the_hall_thinks_again() {
        let mut small = Small::default();
        let quay = |cost: f64| TownWork { town: TOWN, what: TownWorkWhat::Quay, cost: Coin::from_f64(cost), gains: ByYear::of(Coin::from_f64(100.0)), since: Day(0) };
        let mut hall = Hall::new(Party::Council(TOWN), Key(1), TOWN);
        for (cost, wished) in [(500.0, true), (800.0, true), (500_000.0, false), (500.0, true)] {
            small.board.town_works = vec![quay(cost)];
            think(&mut hall, &small.look(), &InForce::default(), &Reach::default());
            assert_eq!(hall.wish.as_ref().map(|w| w.cost), wished.then_some(cost), "at {cost} pounds");
            if wished { hall.laid_by = 100.0; } else { assert_eq!(hall.laid_by, 0.0); }
        }
    }
}
