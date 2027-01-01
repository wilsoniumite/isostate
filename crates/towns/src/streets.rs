//! What becomes of a street in a year: its houses wear and are mended or fall, old ones make way for better ones, and new ones
//! are built on what is free.
//!
//! Who puts up the houses and mends them for their owners is `building`. Who builds, and where, stands in `purses`: whoever has
//! coin for it looks once a year at all the places he knows. Here is what holds of a place: which plots are free in a street, what a room
//! there would let for, what a house is hoped to bring, and along which line a new street would lie.
//!
//! Every street has one day a year of its own. On it the weather is let at its houses (`wear`), and their owners ask whether something better
//! could stand where an old house stands (`replace`).
//!
//! This is what keeps building from swinging. Rooms take a year to build and stand for a
//! hundred, and a trade like that swings if everybody answers the same dear summer. Here
//! few decide on any day, they see what the others have begun, and nobody counts on a rent
//! higher than there has been.
//!
//! And it is what keeps half-built rows out of the streets. That a room lets for more than it costs is not
//! enough while doors are short. Whoever would build asks the joiner when he could have his, and goes by how long
//! the last houses here have taken; if he would have to wait he keeps his coin and asks again
//! on the next market day. So no more is begun than can be finished, and what is short decides how much a town grows, though rents say that
//! it should grow faster.
//!
//! It also gives a town its shape with one rule. Ground costs what the curve in `worth.rs`
//! says. Where it is dear the best house is a tall one, because its cost is shared by more
//! rooms; where it is cheap it is whatever costs least to build and warm.

use crate::Towns;
use crate::given::*;
use crate::homes::{self, Home};
use crate::layout::{self, Laid, Room, Wanted};
use crate::memory::*;
use crate::purses::{Builder, Ordered, Reckons, as_builder};
use crate::today::{self, Today};
use crate::wear;
use base::*;
use board::{Call, Look, Plan, ProjectWhat, Tray};
use cost::Hope;
use land::{GroundAct, GroundWork, StreetPlan};

#[derive(Default)]
pub(crate) struct Deed {
    pub tray: Tray,
    /// Streets to be laid out: by whom, and along which line.
    pub lay: Vec<(Party, Line, NewStreet)>,
    pub called: Vec<Called>,
    pub clearing: Option<Clearing>,
    /// Old works whose walls somebody has bought to live in.
    pub walls: Vec<WorksId>,
}

/// Ground to build on, as whoever walks over it sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ground {
    /// How it leans, and pounds to dig a cubic metre of it.
    pub slope: f64,
    pub digs: f64,
    /// Pounds a year that a room here saves in journeys, and that a square metre brings in
    /// from the shops on its ground floor.
    pub saves: f64,
    pub shops: f64,
    /// Metres of front on which nobody has built, and how far the plots behind it reach.
    pub free_m: f64,
    pub deep_m: f64,
    /// Pounds to buy a square metre, and to clear it of what stands there.
    pub price_m2: f64,
    pub clears: f64,
    /// Out on the land, where rooms have a rent of their own.
    pub lane: bool,
}

impl Ground {
    /// Of a place at which somebody stands: how it leans, and what lies under it.
    fn on(self, look: &Look, town: TownId, at: Spot) -> Option<Ground> {
        let under = look.land.under(at)?;
        let digs = cost::ground(look, town, &GroundWork { cut_m3: vec![(under.rock, 100.0)], fill_m3: 100.0, carried_m: 15.0, ..GroundWork::default() }).coin / 100.0;
        Some(Ground { slope: under.slope as f64, digs, ..self })
    }
}

/// Houses that somebody would put up: pounds for all of them, what they would bring in a year and what that is worth to him, and
/// what a pound of it brings; and the half-built row on which he goes on, if it is one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pick { pub home: Home, pub count: u32, pub outlay: f64, pub a_year: f64, pub worth: f64, pub brings: f64, pub walls: Option<ProjectId> }

impl Pick {
    /// And no more than so many of them.
    pub fn at_most(self, count: u32) -> Pick {
        let count = count.min(self.count);
        let part = count as f64 / self.count.max(1) as f64;
        Pick { count, outlay: self.outlay * part, a_year: self.a_year * part, worth: self.worth * part, ..self }
    }
    pub fn rooms(&self) -> f64 { self.count as f64 * self.home.rooms as f64 }
}

/// The call to the builders, and what is remembered until it stands on their page.
pub(crate) fn call(look: &Look, town: TownId, street: StreetId, plan: StreetPlan, w: &Wish) -> (Call, Called) {
    let b = look.facts.builds.get(w.build);
    let called = Called {
        since: look.day,
        town,
        street,
        rooms: (homes::rooms_in(look.facts, w.build, w.storeys) * w.count as f64) as f32,
        front_m: (b.map_or(0.0, homes::front_of) * w.count as f64) as f32,
    };
    let plan = Plan {
        for_whom: w.who,
        purse: w.purse,
        town,
        what: ProjectWhat::Homes { build: w.build, street: Some(street), plan, count: w.count, storeys: w.storeys },
        plot: None,
        cost: Coin::from_f64(w.cost),
        a_year: ByYear::of(w.a_year).kept(),
        own: Coin::from_f64(w.own),
        why: w.why.clone(),
    };
    (Call::Build(Box::new(plan)), called)
}

/// A street's own day: a year of weather, an end where nobody has lived for long, and what its owners would rather have where their old houses stand.
pub(crate) fn turn(me: &Towns, look: &Look, today: &Today, sid: StreetId) -> Deed {
    let mut deed = Deed::default();
    let Some(a) = me.streets.get(sid).and_then(|a| a.as_ref()) else { return deed };
    let t = &me.towns[a.town];
    let Some(s) = look.land.streets.get(sid) else { return deed };
    if s.gone.is_some() { return deed; }
    let fell = wear::a_year(look, a, t, sid, s, look.luck(s.key, "a street's wear"), &mut deed.tray);
    if !t.stands() || !today::posted(look, a.town) { return deed; }
    let rent = rent_of_a_room(look, today, a.town, t, a.village.is_some());
    if a.clearing.is_none() { deed.clearing = better_there(me, look, today, (sid, a, s), &fell, rent, &mut deed.tray); }
    if let Some(rent) = rent { wear::mend(look, today, a, t, sid, s, rent, &fell, a.clearing.as_ref().or(deed.clearing.as_ref()), &mut deed.tray); }
    deed
}

/// The houses of a street that make way for something better from today. A street in which nobody has lived for long ends here.
fn better_there(me: &Towns, look: &Look, today: &Today, (sid, a, s): (StreetId, &Along, &land::Street), fell: &[u32], rent: Option<f64>, tray: &mut Tray) -> Option<Clearing> {
    let t = &me.towns[a.town];
    if t.homes.is_empty() { return None; }
    let hour = today.hour(look, a.town)?;
    // Since the last house fell, or was pulled down or washed away, for those leave no walls behind by which one could tell.
    let since = s.fallen.iter().map(|f| f.fell).chain(a.empty_since).fold(s.laid, Day::max);
    // While the walls stand in the grass one still sees that there was a street between them.
    let lasts = if s.fallen.is_empty() { look.given(&GROWN_OVER) } else { land::walls_stand() };
    // Until the next market day for rooms it still says since when one of the houses stood empty that were there.
    if s.houses.is_empty() && a.rooms <= 0.0 && walls(look, sid).is_empty() && look.day.years_since(since) > lasts && !today.on_street.contains_key(&sid) {
        tray.ground(Party::Council(a.town), NO_ANSWER, GroundAct::EndStreet { street: sid });
        return None;
    }
    // Nobody pulls a house down for the sake of its plot while there is one beside it.
    let ground = plots(me, look, today, sid, &Ordered::default()).filter(|g| g.free_m < least_front(t))?;
    replace(look, today, t, a, s, fell, &ground, rent?, hour, today.rate(look, a.town))
}

/// Rows that somebody left half built in a street. The walls stand on plots of their own.
pub(crate) fn walls<'a>(look: &Look<'a>, sid: StreetId) -> &'a [board::HalfLine] {
    let all = &look.board.half_built;
    let from = all.partition_point(|w| w.street < sid);
    &all[from..from + all[from..].partition_point(|w| w.street == sid)]
}

/// Metres of street that the narrowest house takes which is built here.
pub(crate) fn least_front(t: &Town) -> f64 { t.homes.iter().map(|h| h.front_m()).fold(f64::INFINITY, f64::min) }

/// The plots along a street on which nobody has built, as somebody knows them who has lived here for years: he knows what stands there and what the
/// ground is worth, and not which yard has taken the corner.
pub(crate) fn from_afar(me: &Towns, look: &Look, today: &Today, sid: StreetId, o: &Ordered) -> Option<Ground> {
    let a = me.streets.get(sid)?.as_ref().filter(|a| a.clearing.is_none())?;
    let s = look.land.streets.get(sid).filter(|s| s.gone.is_none())?;
    let (t, saves) = (&me.towns[a.town], a.saves as f64);
    let free_m = front_left(look, today, t, sid, s, saves) - o.fronts.get(&sid).copied().unwrap_or(0.0);
    Some(Ground { slope: 0.0, digs: 0.0, saves, shops: shops_at(t, saves), free_m, deep_m: s.deep_m as f64, price_m2: t.curve.ground(saves) / today.rate(look, a.town), clears: 0.0, lane: a.village.is_some() })
}

/// The same as he finds them when he goes there.
pub(crate) fn plots(me: &Towns, look: &Look, today: &Today, sid: StreetId, o: &Ordered) -> Option<Ground> {
    let afar = from_afar(me, look, today, sid, o)?;
    let (s, town) = (&look.land.streets[sid], me.streets[sid].as_ref()?.town);
    let taken = if afar.free_m > 0.0 { yards(look, s) * courts(&me.towns[town], s, afar.saves) } else { 0.0 };
    Ground { free_m: afar.free_m - taken, ..afar }.on(look, town, s.line.at(s.line.length_m() / 2.0)?.0)
}

/// The ground on which another street would lie that leaves this one. Its place is not known yet: about as far out as this one ends.
pub(crate) fn beyond(me: &Towns, look: &Look, today: &Today, sid: StreetId) -> Option<Ground> {
    let a = me.streets.get(sid)?.as_ref()?;
    let t = &me.towns[a.town];
    let end = look.land.streets.get(sid)?.line.0.last().copied().unwrap_or(t.at);
    let lane = a.village.is_some();
    let saves = if lane { 0.0 } else { t.saves(end, look.given(&WINDS)) };
    Some(Ground { slope: 0.0, digs: 0.0, saves, shops: shops_at(t, saves), free_m: 2.0 * look.given(&STREET_MOST_M), deep_m: 75.0, price_m2: t.curve.ground(saves) / today.rate(look, a.town), clears: 0.0, lane })
}

/// The same as whoever goes there finds it.
pub(crate) fn at_its_end(look: &Look, town: TownId, sid: StreetId, afar: Ground) -> Option<Ground> { afar.on(look, town, look.land.streets.get(sid)?.line.0.last().copied()?) }

/// Ground at the edge of a town, or in the lanes on its land, as whoever has not been there reckons with it: a plot costs what a field is worth.
pub(crate) fn out_there(look: &Look, today: &Today, town: TownId, t: &Town, lane: bool) -> Ground {
    Ground { slope: 0.0, digs: 0.0, saves: 0.0, shops: 0.0, free_m: 2.0 * look.given(&STREET_MOST_M), deep_m: 75.0, price_m2: t.curve.ground(0.0) / today.rate(look, town), clears: 0.0, lane }
}

/// He has so many houses built along a street, and buys the plots from whoever has them.
#[allow(clippy::too_many_arguments)]
pub(crate) fn orders(look: &Look, town: TownId, sid: StreetId, who: &Builder, ground: &Ground, rent: f64, p: &Pick, deed: &mut Deed) {
    let s = &look.land.streets[sid];
    let why = Said::new("towns.build.rooms_wanted").with(Arg::Town(town)).with(Arg::Price(Price::from_f64(rent / 12.0)));
    let m2 = p.count as f64 * p.home.plot_m2 as f64;
    let (c, called) = call(look, town, sid, s.plan, &wish(who, p, m2 * ground.price_m2, true, why));
    deed.tray.call(c);
    deed.called.push(called);
    buy_plots(look, s, who, m2, ground.price_m2, &mut deed.tray);
}

/// What a pick comes to for the builders. The ground is paid for by itself, to whoever had
/// it; `bought` says whether that has still to come out of the same purse.
fn wish(who: &Builder, p: &Pick, ground: f64, bought: bool, why: Said) -> Wish {
    let cost = (p.outlay - ground).max(0.0);
    let spare = if bought { who.spare - ground } else { who.spare };
    Wish {
        who: who.who,
        purse: who.purse,
        build: p.home.build,
        storeys: p.home.storeys,
        count: p.count,
        cost,
        a_year: p.a_year,
        // The more of one's own, the less is asked for by the bank.
        own: (cost * who.own_share).max(cost.min(spare)).max(0.0),
        why,
    }
}

/// Pounds a year that shops add to a square metre, where the shops are.
fn shops_at(t: &Town, saves: f64) -> f64 { if t.curve.shops_add > 0.0 && saves >= t.curve.shops_from as f64 { t.curve.shops_add as f64 } else { 0.0 } }

/// Pounds a year for the usual room in the streets of a town, or in the lanes on its land. Where none was ever let, what whoever went
/// without offered; and where nobody has asked yet, what one costs.
pub(crate) fn rent_of_a_room(look: &Look, today: &Today, town: TownId, t: &Town, lane: bool) -> Option<f64> {
    let ware = today.wares.rooms(lane);
    let usual = today.room_year(look, town, ware);
    let offered = || look.board.wares[(town, ware)].would_pay().map(|p| p * 12.0);
    let cost = || (t.curve.edge_room > 0.0 && t.people > 0 && t.stock(lane)[0] < 1.0).then_some((t.curve.edge_room - if lane { t.lane_warm } else { t.usual_warm }) as f64 * 1.1);
    usual.or_else(offered).or_else(cost).filter(|r| *r > 0.0)
}

/// Metres of front in a street on which another house could stand, both sides together, but for the yards of works that have a part of it ([`yards`]). What
/// stands, half built or whole, and what is rising takes its own; a corner and a church take some as well.
fn front_left(look: &Look, today: &Today, t: &Town, sid: StreetId, s: &land::Street, saves: f64) -> f64 {
    const CORNERS: f64 = 0.92;
    let rows = s.houses.iter().map(|h| (h.build, h.count)).chain(walls(look, sid).iter().map(|w| (w.build, w.count)));
    let used: f64 = rows.filter_map(|(build, n)| Some(homes::front_of(look.facts.builds.get(build)?) * n as f64)).sum();
    let rising = today.on_street.get(&sid).copied().unwrap_or(0.0);
    let whole = s.line.length_m() * s.plan.sides() as f64 * CORNERS;
    whole * courts(t, s, saves) - used - rising
}

/// How many times as many houses stand along a street as have their front on it: behind the
/// deep plots of the old roads, where ground is dear, courts are built on as if they were front.
fn courts(t: &Town, s: &land::Street, saves: f64) -> f64 {
    const COURTS_FROM_M: f32 = 40.0;
    let far = t.curve.far as f64;
    1.0 + if s.deep_m >= COURTS_FROM_M && far > 0.0 { 0.8 * maths::ease(0.45, 0.9, saves / far) } else { 0.0 }
}

/// Metres of the front of a street that belong to the yard of some works or public building.
fn yards(look: &Look, s: &land::Street) -> f64 {
    let laid = [Laid::of(s)];
    let room = Room { land: look.land, day: look.day, laid: &laid, kept: &[], barriers: &[], near: None };
    let around = s.line.bounds().grown((s.half_m + s.deep_m) as f64);
    let on = look.land.sites_in(&around, look.day).into_iter().map(|id| &look.land.sites[id]).filter(|x| !matches!(x.what, land::SiteUse::Way(_)));
    on.flat_map(|x| room.takes_front(&x.edge)).map(|x| x.1).sum()
}

/// Rooms that were lacking at the old rents. Once a rent has climbed the last who go
/// without are few, so it is not they who are counted (treaty 4); where nobody lets any
/// they are all there is. As many as at one market: orders that were not filled are given again every week.
pub(crate) fn lacking(look: &Look, town: TownId, today: &Today, lane: bool) -> f64 {
    let line = &look.board.wares[(town, today.wares.rooms(lane))];
    line.lacking().a_week().0
}

// ---------------------------------------------------------------- what to build

/// Pounds a year for a room here once so many more are let. One more room is worth the less the
/// more rooms people have: the want itself says by how much.
pub(crate) fn rooms_after(look: &Look, today: &Today, town: TownId, t: &Town, lane: bool, rent: f64, rooms: f64) -> f64 {
    let [all, empty] = t.stock(lane);
    let wanted = (all - empty).max(0.0) as f64 + lacking(look, town, today, lane);
    let there = all as f64 * (1.0 - look.given(&EMPTY_USUAL)) + today.rising.get(town.index()).map_or(0.0, |r| r[lane as usize]);
    let sates = look.facts.want("room").map_or(1.0, |w| look.facts.wants[w].sates.max(0.1));
    if wanted <= 0.0 { if all < 1.0 { rent } else { 0.0 } } else { rent * maths::pow((wanted / (there + rooms).max(1e-9)).min(1.0), sates) }
}

/// What one house is hoped to bring to somebody with such patience, where it takes so many months to build, a room
/// of it lets for so many pounds a year, and shops give so much for a square metre of its plot, which cost so much.
pub(crate) fn hope(g: &Givens, h: &Home, months: f64, room: f64, shops: f64, price_m2: f64, patience: f64) -> Hope {
    let plot = h.plot_m2 as f64;
    Hope {
        a_year: ByYear::of(room * h.rooms as f64 * (1.0 - g.get(&EMPTY_USUAL)) + shops * plot - h.keep as f64),
        grows: 0.0,
        years: h.years as f64,
        wait: months / 12.0,
        // The ground is still there when the walls are gone.
        scrap: price_m2 * plot,
        patience,
    }
}

/// Could somebody who begins so many houses today have all that goes into them in time? Those who build here already
/// want theirs before him, also what they have not asked for yet. He is content if it comes within a season, or
/// while the walls go up.
///
/// That he does not begin takes no work from the joiner: the rows that stand open and the menders ask at every
/// market for more than he makes. (Tried, 25 December 2026: he orders all the same, as long as a joiner who only
/// replaces what falls could serve the line in a season. A tenth to seven tenths as many houses were finished, for
/// with so many orders at the market no line was ever short enough for anybody to begin.)
///
/// `takes` is what goes into one of them, `months` how long the walls take, and `o` what others have ordered since the morning.
#[allow(clippy::too_many_arguments)]
pub(crate) fn would_come(look: &Look, today: &Today, town: TownId, takes: &[(GoodId, f64)], months: f64, lane: bool, houses: f64, o: &Ordered) -> bool {
    let content = content_to_wait(look, months);
    let before = |g: GoodId| today.still_take(look, town, g, lane) + o.goods.get(&g).copied().unwrap_or(0.0);
    takes.iter().all(|(g, each)| cost::months_to_have(look, town, *g, each * houses, before(*g)) <= content)
}

/// Months for which a builder is content to wait for the last load of a house that takes him so many.
pub(crate) fn content_to_wait(look: &Look, months: f64) -> f64 { look.given(&cost::SEASON_MONTHS).max(months) }

/// The good for which whoever would build one such house today would wait longest, and for how many months, if that
/// is longer than he would: the reason why nobody begins one here though it seems to pay.
pub(crate) fn waits_for(look: &Look, today: &Today, town: TownId, h: &Home, lane: bool) -> Option<(GoodId, f64)> {
    let takes = today.takes(look, town, h.build, h.storeys);
    let waits = takes.iter().map(|&(g, each)| (g, cost::months_to_have(look, town, g, each, today.still_take(look, town, g, lane))));
    waits.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).filter(|w| w.1 > content_to_wait(look, h.months as f64))
}

/// Pays whoever holds the plots along a street for so many square metres, unless they are
/// one's own.
fn buy_plots(look: &Look, s: &land::Street, who: &Builder, m2: f64, price_m2: f64, tray: &mut Tray) {
    // Looked at a little way behind the houses, where the ground is surely the street's.
    const BEHIND_M: f64 = 30.0;
    let mut left = m2 as i64;
    for (tract, _) in layout::ground_under(look.land, &s.line, s.half_m as f64, BEHIND_M, s.plan.sides()) {
        for h in &look.land.tracts[tract].held {
            if left <= 0 { return; }
            if h.what != land::Use::Town || h.holder == who.who { continue; }
            let n = left.min(h.m2);
            tray.ground(who.who, NO_ANSWER, GroundAct::Turn { tract, from: (h.what, h.holder), to: (land::Use::Town, who.who), m2: n });
            crate::ground::pay(look, tray, who.who, who.purse, h.holder, n as f64 * price_m2);
            left -= n;
        }
    }
}

// ---------------------------------------------------------------- what goes

/// Is some row of houses worth less than what could stand in its place? The owner reckons
/// it for their own houses: what the new ones are worth less all they cost, pulling down
/// and all, against what the old ones will still bring. So many of each row fall today by themselves.
#[allow(clippy::too_many_arguments)]
fn replace(look: &Look, today: &Today, t: &Town, a: &Along, s: &land::Street, fell: &[u32], ground: &Ground, rent: f64, hour: f64, typical: f64) -> Option<Clearing> {
    let guarded = look.board.effects.to(Some(a.town), "law.old_buildings", None).filter(|years| *years >= 1.0);
    let let_out = 1.0 - look.given(&EMPTY_USUAL);
    let mut best_one: Option<(f64, Clearing)> = None;
    // Many a landlord has several rows in a street, and the joiner says the same to all of them.
    let (told, mut owners): (Ordered, Vec<(Party, Option<Reckons>)>) = Default::default();
    // Nobody pulls the house down in which its owner lives.
    for (h, fell) in s.houses.iter().zip(fell).filter(|(h, _)| h.own == 0) {
        let age = look.day.year() - h.built;
        if guarded.is_some_and(|years| age as f64 >= years) { continue; }
        // Flats in old walls have no plot in the street on which anything else could stand.
        let Some(b) = look.facts.builds.get(h.build).filter(|b| !b.within) else { continue };
        let plot = (b.floor_m2 + b.yard_m2).max(1.0);
        let rooms = homes::rooms_in(look.facts, h.build, h.storeys);
        let lane = a.village.is_some();
        let old = homes::standing(look, a.town, t, h.build, h.storeys, lane);
        let (keep, warm) = old.map_or((0.0, if lane { t.lane_warm } else { t.usual_warm }), |x| (x.keep as f64 * rooms / (x.rooms as f64).max(0.1), x.warm));
        let better = t.better(lane, warm as f64, a.saves as f64);
        // Its walls have so many years left, fewer where nobody has mended it; then it is worth its
        // ground.
        let gone = (h.worn[0] as f64 * (h.count - h.empty.min(h.count)) as f64 + h.worn[1] as f64 * h.empty as f64) / 1000.0 / h.count.max(1) as f64;
        let left = ((homes::walls_last(look.facts, b, h.material) - age as f64) * (1.0 - gone.min(1.0))).max(5.0);
        let stands = Hope { a_year: ByYear::of((rent + better) * rooms * let_out + ground.shops * plot - keep), grows: 0.0, years: left, wait: 0.0, scrap: ground.price_m2 * plot, patience: typical }.worth().max(0.0);
        let owner = owners.iter().position(|o| o.0 == h.owner).unwrap_or_else(|| {
            let purse = today::purse_in(look, h.owner, a.town);
            let who = purse.and_then(|p| as_builder(look, today, a.town, h.owner, look.books.can_pay(p).to_f64() * look.given(&PUTS_AGAIN)));
            owners.push((h.owner, who.map(|who| Reckons::of(look, today, a.town, t, who))));
            owners.len() - 1
        });
        let Some(he) = &owners[owner].1 else { continue };
        let floors = b.floor_m2 * h.storeys.max(1) as f64;
        let down = floors * look.given(&DOWN_HOURS_M2) * hour / plot;
        // The ground is theirs already, so it costs them nothing more; but it is what the
        // old house stood on, and is counted in its worth.
        let here = Ground { free_m: land::plot_of(b).front_m * h.count as f64, clears: down, ..*ground };
        let Some(p) = he.best(&told, &here, rent, &[], 1.0) else { continue };
        let new_m2 = p.count as f64 * p.home.plot_m2 as f64;
        let clears = (new_m2 / plot).ceil().min(h.count as f64);
        // What the new houses are worth beyond their cost and their ground, and the ground
        // itself, against the old houses with theirs.
        let gain = p.worth - p.outlay + ground.price_m2 * new_m2 - stands * clears;
        if gain <= 0.0 || best_one.as_ref().is_some_and(|x| gain <= x.0) { continue; }
        let more = p.home.rooms as f64 * p.count as f64 > rooms * clears;
        let why = Said::new(if more { "towns.build.ground_dearer" } else { "towns.build.old_worn" }).with(Arg::Build(h.build)).with(Arg::Year(h.built));
        let w = wish(&he.who, &p, ground.price_m2 * new_m2, false, why);
        // What falls today leaves its plot free, and nobody has to pull it down.
        let count = (clears as u32).min(h.count.saturating_sub(*fell));
        best_one = Some((gain, Clearing { build: h.build, built: h.built, count, rooms_each: rooms as f32, since: look.day, then: w }));
    }
    best_one.map(|b| b.1)
}

// ---------------------------------------------------------------- a new street

/// Which pattern a street gets. Nobody names a year: rows are cheap where one builder puts
/// up many small houses at once, gardens and curves pay where people have wheels.
pub(crate) fn plan_for(g: &Givens, on_wheels: bool, home: &Home, count: u32, slope: f64, surveyed: bool, luck: Chance) -> StreetPlan {
    let gardens = home.plot_m2 > 4.0 * home.floor_m2;
    let level = slope <= g.get(&EVEN_SLOPE);
    if on_wheels && gardens {
        return if luck.why("a street that leads nowhere").happens(g.get(&LEADS_NOWHERE)) { StreetPlan::Close } else { StreetPlan::Curve };
    }
    // So many at once are one builder's work, and one builder has one string.
    if count as f64 >= g.get(&ROW_FROM) && level {
        let laid_out = surveyed || luck.why("a surveyor").happens((count as f64 / g.get(&SURVEYED_FROM).max(1.0)).min(g.get(&SURVEYED_MOST)));
        return if laid_out { StreetPlan::Grid } else { StreetPlan::Row };
    }
    StreetPlan::Lane
}

/// Another street that goes on from one or leaves it, with so many houses as fit along it and pay there. None where no line can be found for it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn onward(me: &Towns, look: &Look, sid: StreetId, he: &Reckons, ground: &Ground, rent: f64, p: Pick, luck: Chance, o: &Ordered, deed: &mut Deed) -> Option<Pick> {
    let a = me.streets.get(sid)?.as_ref()?;
    let (t, s, who) = (&me.towns[a.town], &look.land.streets[sid], &he.who);
    let winds = look.given(&WINDS);
    let end = s.line.0.last().copied().unwrap_or(t.at);
    let young = look.day.years_since(t.founded) < look.given(&YOUNG_YEARS);
    let on_wheels = t.pace.iter().filter(|p| (**p as f64) < 1.0 / look.given(&WHEELED)).count() * 2 >= t.pace.len();
    let plan = plan_for(look.givens, on_wheels, &p.home, p.count, ground.slope, young, luck);
    let deep_m = p.home.deep_m();
    // With room for a few more than are built at once, and long enough to be worth paving.
    let long_m = (p.count as f64 * p.home.front_m() / 2.0 * 1.15 + s.half_m as f64 + s.deep_m as f64).clamp(2.0 * look.given(&STREET_LEAST_M), look.given(&STREET_MOST_M));

    let around = s.line.bounds().grown(long_m + 150.0);
    let mut laid: Vec<Laid> = vec![Laid::of(s)];
    laid.extend(look.land.streets_in(&around, look.day).into_iter().filter(|o| *o != sid).map(|o| Laid::of(&look.land.streets[o])));
    // And those that somebody has had staked out since the morning.
    laid.extend(o.laid.iter().cloned());
    let barriers = layout::barriers(look, &around);
    let room = Room { land: look.land, day: look.day, laid: &laid, kept: &[], barriers: &barriers, near: None };

    // Along a road that is there already, if one goes on from here; else off to the side.
    let mut found: Option<(layout::Fitted, StreetPlan)> = None;
    for l in look.ways.links_in(&base::geo::Bounds::of(&[end]).grown(80.0), look.day) {
        let link = &look.ways.links[l];
        if link.closed.is_some() || look.facts.way_kinds[link.kind].medium != facts::Medium::Road { continue; }
        let Some(line) = layout::onward(&link.line, end, t.at, long_m) else { continue };
        let wanted = Wanted { plan: StreetPlan::OldRoad, long_m, half_m: StreetPlan::OldRoad.half_m() as f64, deep_m, front_m: p.home.front_m() };
        if let Some(f) = room.may_lie(Some(0), line, &wanted) {
            found = Some((f, StreetPlan::OldRoad));
            break;
        }
    }
    // Rooms further in save more; a street up a hill costs every load that goes there.
    let near = |at: Spot| if a.village.is_some() { -at.far(end) / 1000.0 } else { t.saves(at, winds) - at.far(t.at) / 1.0e6 };
    if found.is_none() {
        let wanted = Wanted { plan, long_m, half_m: plan.half_m() as f64, deep_m, front_m: p.home.front_m() };
        found = room.branch(0, &wanted, &near, 2.0 * t.a_km as f64, luck).map(|l| (l.1, plan));
    }
    let (fitted, plan) = found?;
    let line = fitted.line;
    let (middle, _) = line.at(line.length_m() / 2.0)?;
    let saves = if a.village.is_some() { 0.0 } else { t.saves(middle, winds) };
    let half_m = plan.half_m();
    let part = p.at_most((fitted.front_m / p.home.front_m()) as u32);
    if part.count == 0 { return None; }
    let why = Said::new("towns.build.new_street").with(Arg::Town(a.town)).with(Arg::Price(Price::from_f64(rent / 12.0)));
    let price_m2 = ground.price_m2;
    let ground = layout::ground_under(look.land, &line, half_m as f64, deep_m, plan.sides());
    let w = wish(who, &part, part.count as f64 * p.home.plot_m2 as f64 * price_m2, true, why);
    let new = NewStreet { town: a.town, plan, half_m, deep_m: deep_m as f32, belongs: a.village.map_or(Belongs::Town, Belongs::Village), saves: saves as f32, first: Vec::new(), ground, price_m2, wish: Some(w) };
    deed.lay.push((who.who, line, new));
    Some(part)
}

/// A street through open ground beside the town, as near to its market place as one can lie, with so many houses as pay there: along a road that leads out of the town, or
/// across a field to the nearest street. Whoever holds the ground is paid what plots there are worth, or what it is worth as a field if that is more. As far as
/// anybody lives who goes to the town every day: beyond that it is a village. `p` is what he would build at the edge of the town.
#[allow(clippy::too_many_arguments)]
pub(crate) fn through_a_field(me: &Towns, look: &Look, today: &Today, town: TownId, he: &Reckons, rent: f64, p: &Pick, elsewhere: f64, luck: Chance, o: &mut Ordered, deed: &mut Deed) -> Option<Pick> {
    /// From one ring round the market place to the next, and places on each from which somebody walks in to the town.
    const RING_M: f64 = 70.0;
    const WAYS: i64 = 16;
    let (t, land, winds, most, least) = (&me.towns[town], look.land, look.given(&WINDS), look.given(&STREET_MOST_M), look.given(&STREET_LEAST_M));
    let deep_m = p.home.deep_m();
    let long_m = (p.count as f64 * p.home.front_m() / 2.0 * 1.15 + deep_m).clamp(2.0 * least, most);
    // Half of the way out to the usual edge there is nothing but houses and gardens.
    let built_m = maths::sqrt(t.built_m2.max(0) as f64 / maths::PI);
    let rings = |ring: i64| ring as f64 * RING_M;
    let first = (built_m / 2.0 / RING_M) as i64 + 1;
    let last = (first..).find(|r| t.is_out(t.at.step(0.0, rings(*r)))).unwrap_or(first);
    let around = base::geo::Bounds::of(&[t.at]).grown(rings(last) + most + 150.0);
    let laid: Vec<Laid> = land.streets_in(&around, look.day).into_iter().map(|s| Laid::of(&land.streets[s])).chain(o.laid.iter().cloned()).collect();
    let barriers = layout::barriers(look, &around);
    let room = Room { land, day: look.day, laid: &laid, kept: &[], barriers: &barriers, near: None };
    // The roads out of the town, by how far each of their stones is from the market place.
    let roads: Vec<(i64, Spot, LinkId)> = look.ways.links_in(&around, look.day).into_iter().filter(|l| { let l = &look.ways.links[*l]; l.closed.is_none() && look.facts.way_kinds[l.kind].medium == facts::Medium::Road }).flat_map(|l| {
        let line = &look.ways.links[l].line;
        (0..(line.length_m() / RING_M) as i64).filter_map(move |n| line.at(n as f64 * RING_M)).map(move |(s, _)| ((s.far(t.at) / RING_M) as i64, s, l))
    }).collect();
    let wanted = |plan: StreetPlan, long_m: f64| Wanted { plan, long_m, half_m: plan.half_m() as f64, deep_m, front_m: p.home.front_m() };
    // Of any use only if it has houses on both sides for most of its length.
    let fits = |f: &layout::Fitted| f.front_m >= 0.8 * f.line.length_m() && f.front_m >= p.home.front_m();
    let turn = luck.why("which side of the town").between(0.0, maths::TAU);
    let (fitted, plan) = (first..last).find_map(|ring| {
        let along = roads.iter().filter(|r| r.0 == ring).find_map(|(_, s, l)| room.may_lie(None, layout::onward(&look.ways.links[*l].line, *s, t.at, long_m)?, &wanted(StreetPlan::OldRoad, long_m)).filter(fits));
        if let Some(f) = along { return Some((f, StreetPlan::OldRoad)); }
        // Somebody walks in from the field until he comes to a street: a new one that is joined to no other is of no use to anybody. It begins at that corner, and later ones go on from its other end.
        (0..WAYS).find_map(|k| {
            let way = turn + k as f64 * maths::TAU / WAYS as f64;
            let line = layout::road(land, t.at.step(way, rings(ring)), way + maths::PI, most, least, luck.nth(ring * WAYS + k))?;
            let mut f = room.may_lie(None, line, &wanted(StreetPlan::Lane, most)).filter(fits)?;
            let corner = *f.line.0.last()?;
            if !laid.iter().any(|l| l.line.nearest_within(corner, 1.0).is_some()) { return None; }
            f.line.0.reverse();
            Some((f, StreetPlan::Lane))
        })
    }).or_else(|| { o.no_field = true; None })?;
    let line = fitted.line;
    let (middle, _) = line.at(line.length_m() / 2.0)?;
    let (saves, typical) = (t.saves(middle, winds), today.rate(look, town));
    let field = land.tract_at(middle).and_then(|x| look.board.tracts.get(x)).map_or(0.0, |x| x.rent.at_least_none().to_f64().0 / 10_000.0);
    let price_m2 = t.curve.ground(saves).max(field) / typical;
    let there = Ground { slope: 0.0, digs: 0.0, saves, shops: shops_at(t, saves), free_m: fitted.front_m, deep_m, price_m2, clears: 0.0, lane: false }.on(look, town, middle)?;
    let p = he.best(o, &there, rent, &[], elsewhere)?;
    let why = Said::new("towns.build.new_street").with(Arg::Town(town)).with(Arg::Price(Price::from_f64(rent / 12.0)));
    let ground = layout::ground_under(land, &line, plan.half_m() as f64, deep_m, plan.sides());
    let w = wish(&he.who, &p, p.count as f64 * p.home.plot_m2 as f64 * price_m2, true, why);
    deed.lay.push((he.who.who, line, NewStreet { town, plan, half_m: plan.half_m(), deep_m: deep_m as f32, belongs: Belongs::Town, saves: saves as f32, first: Vec::new(), ground, price_m2, wish: Some(w) }));
    Some(p)
}

/// Where somebody asks him for rooms who has work for hands out on the land: along the lane that is nearest to it, or where the next rooms are too far for a walk
/// every morning, in a new one out there, with no more rooms than those hands would fill.
///
/// Whoever builds there to let is paid what a room in the villages lets for, and nothing for the walk to the fields: all rooms on the land of a town go
/// at one price, and no tenant gives more for one near his field. So one place is as good as another for him, and he goes where he is asked.
pub(crate) enum AskedAt<'a> { Along(StreetId), OutThere(&'a land::Tract, f64, f64) }

pub(crate) fn asked_for<'a>(me: &Towns, look: &Look<'a>, today: &Today, town: TownId, luck: Chance) -> Option<AskedAt<'a>> {
    let (g, land) = (look.givens, look.land);
    let tracts = &me.towns[town].tracts;
    // Those of a pit or a mill out here as well as those of the fields.
    let live = |t: &TractId| today.work_for.get(*t).map_or(0.0, |l| l.iter().map(|h| *h as f64).sum::<f64>());
    let none = &today.beds(me, town).none;
    let id = luck.pick(&none.iter().map(|n| n.1).collect::<Vec<f64>>()).map(|n| none[n].0).or_else(|| Some(tracts[luck.pick(&tracts.iter().map(live).collect::<Vec<f64>>())?]))?;
    let (tract, hands) = (&land.tracts[id], live(&id) / g.get(&HEADS_A_HAND));
    let at = tract.middle;
    const LOOKS_M: f64 = 3000.0;
    let round: Vec<(f64, StreetId)> = land.streets_in(&base::geo::Bounds::of(&[at]).grown(LOOKS_M), look.day).into_iter().filter_map(|s| Some((land.streets[s].line.nearest(at)?.2, s))).collect();
    let near = round.iter().map(|s| s.0).fold(me.towns[town].at.far(at).min(LOOKS_M * 2.0), f64::min);
    // Within a third of the way to the next village the hands live where they are.
    if near >= g.get(&VILLAGES_APART_KM) * 1000.0 / 3.0 && hands >= 1.0 { return Some(AskedAt::OutThere(tract, near, hands)); }
    let lane = |s: &StreetId| me.streets.get(*s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_some() && a.town == town && a.clearing.is_none());
    round.into_iter().filter(|s| lane(&s.1)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|s| AskedAt::Along(s.1))
}

/// Houses somebody would put up out in the country, for so many hands who have so far to go to the
/// nearest room.
pub(crate) struct Row {
    pub at: Spot,
    /// Which way the lane may run from there, the best first.
    pub ways: Vec<f64>,
    pub near_m: f64,
    pub hands: f64,
    /// Hands whose shorter way is worth something to whoever builds: to a works all of its own, since it pays them
    /// less (`cottages`), and to a landlord none.
    pub walk: f64,
    pub why: Said,
}

/// A lane with as many houses as pay and as he can pay for.
#[allow(clippy::too_many_arguments)]
pub(crate) fn row_out_there(look: &Look, today: &Today, town: TownId, t: &Town, he: &Reckons, o: &Ordered, r: &Row, elsewhere: f64, luck: Chance, deed: &mut Deed) -> Option<Pick> {
    let (g, land) = (look.givens, look.land);
    let (at, tract) = (r.at, land.tract_at(r.at)?);
    let hour = today.hour(look, town)?;
    let rent = rent_of_a_room(look, today, town, t, true)?;
    let rooms = r.hands * g.get(&HEADS_A_HAND) * g.get(&ROOMS_A_HEAD);
    // There and back on every working day, for each hand; shared by the rooms its family
    // lives in.
    let walked = 2.0 * cost::WORK_DAYS * r.near_m / 1000.0 * g.get(&WINDS) * cost::about_km(look, town, hour) * r.walk / rooms;
    let who = &he.who;
    let fields = look.board.tracts[tract].rent.at_least_none().to_f64().0 / 10_000.0 / today.rate(look, town);
    // As far from the market place as any room can be, which is how its landlord will reckon with it from the day it
    // stands (`NewStreet::saves` below, `rooms.rs`).
    let ground = Ground { slope: 0.0, digs: 0.0, saves: walked, shops: 0.0, free_m: 2.0 * g.get(&STREET_MOST_M), deep_m: 75.0, price_m2: fields, clears: 0.0, lane: true }.on(look, town, at)?;
    // One family more or less is no reason for a lane: a cabin stands on the farm.
    let p = he.best(o, &ground, rent, &[], elsewhere)?;
    let p = p.at_most((rooms / p.home.rooms as f64).ceil() as u32);
    if p.count == 0 { return None; }
    let deep_m = p.home.deep_m();
    let long_m = (p.count as f64 * p.home.front_m() / 2.0).clamp(g.get(&STREET_LEAST_M), g.get(&STREET_MOST_M));
    let round = land.streets_in(&base::geo::Bounds::of(&[at]).grown(3000.0), look.day);
    let laid: Vec<Laid> = round.iter().map(|s| Laid::of(&land.streets[*s])).chain(o.laid.iter().cloned()).collect();
    let plan = StreetPlan::Lane;
    let wanted = Wanted { plan, long_m, half_m: plan.half_m() as f64, deep_m, front_m: p.home.front_m() };
    let room = Room { land, day: look.day, laid: &laid, kept: &[], barriers: &[], near: None };
    let fitted = r.ways.iter().find_map(|way| room.may_lie(None, layout::road(land, at, *way, long_m, long_m * 0.8, luck)?, &wanted))?;
    let line = fitted.line;
    // No more than have their front on the lane that was found: it may be far shorter than the one he had in mind.
    let p = p.at_most((fitted.front_m / p.home.front_m()) as u32);
    if p.count == 0 { return None; }
    let ground = layout::ground_under(land, &line, plan.half_m() as f64, deep_m, plan.sides());
    let w = wish(who, &p, p.count as f64 * p.home.plot_m2 as f64 * fields, true, r.why.clone());
    let new = NewStreet { town, plan, half_m: plan.half_m(), deep_m: deep_m as f32, belongs: Belongs::Fields, saves: 0.0, first: Vec::new(), ground, price_m2: fields, wish: Some(w) };
    deed.lay.push((who.who, line, new));
    Some(p)
}
