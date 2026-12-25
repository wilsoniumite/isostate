//! What becomes of a street in a year: houses are built on what is free, old ones make way
//! for better ones, and a lane leaves it into the fields.
//!
//! Who puts up the houses and mends them for their owners is `building`. Here it is decided
//! that they are wanted, or in the way, or worth mending no longer (`wear`).
//!
//! Every street has one day a year of its own. On it somebody of the town who has coin to
//! spare walks along it and reckons: what would a room here let for, once my own rooms and
//! all those already rising are to be let as well? What would the best house for this
//! ground cost, with the ground, at what I ask for waiting and what a bank asks? If that
//! leaves something they build, as many as pay and as they can pay for.
//!
//! This is what keeps building from swinging. Rooms take a year to build and stand for a
//! hundred, and a trade like that swings if everybody answers the same dear summer. Here
//! few decide on any day, they see what the others have begun, and nobody counts on a rent
//! higher than there has been.
//!
//! And it is what keeps half-built rows out of the streets. That a room lets for more than it costs is not
//! enough while doors are short. Whoever would build asks the joiner when he could have his, and goes by how long
//! the last houses here have taken; if he would have to wait he keeps his coin and walks along again
//! next year. So no more is begun than can be finished, and what is short decides how much a town grows, though rents say that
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
}

/// Somebody who could build.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Builder { pub who: Party, pub purse: PurseId, pub spare: f64, pub rate: f64, pub own_share: f64 }

/// Ground to build on, as whoever walks over it sees it.
#[derive(Clone, Copy, Debug)]
struct Ground {
    rock: RockId,
    slope: f64,
    /// Pounds a year that a room here saves in journeys, and that a square metre brings in
    /// from the shops on its ground floor.
    saves: f64,
    shops: f64,
    /// Metres of front on which nobody has built, and how far the plots behind it reach.
    free_m: f64,
    deep_m: f64,
    /// Pounds to buy a square metre, and to clear it of what stands there.
    price_m2: f64,
    clears: f64,
    /// Out on the land, where rooms have a rent of their own.
    lane: bool,
}

struct Pick { home: Home, count: u32, outlay: f64, a_year: f64, worth: f64 }

/// The call to the builders, and what is remembered until it stands on their page.
pub(crate) fn call(look: &Look, town: TownId, street: StreetId, plan: StreetPlan, w: &Wish) -> (Call, Called) {
    let b = look.facts.builds.get(w.build);
    let called = Called {
        since: look.day,
        town,
        street,
        rooms: (homes::rooms_in(look.facts, w.build, w.storeys) * w.count as f64) as f32,
        m2: (b.map_or(0.0, |b| b.floor_m2 + b.yard_m2) * w.count as f64) as f32,
    };
    let plan = Plan {
        for_whom: w.who,
        purse: w.purse,
        town,
        what: ProjectWhat::Homes { build: w.build, street: Some(street), plan, count: w.count, storeys: w.storeys },
        plot: None,
        cost: Coin::from_f64(w.cost),
        a_year: Coin::from_f64(w.a_year),
        own: Coin::from_f64(w.own),
        why: w.why.clone(),
    };
    (Call::Build(Box::new(plan)), called)
}

pub(crate) fn turn(me: &Towns, look: &Look, today: &Today, sid: StreetId) -> Deed {
    let mut deed = Deed::default();
    let Some(a) = me.streets.get(sid).and_then(|a| a.as_ref()) else { return deed };
    let t = &me.towns[a.town];
    let Some(s) = look.land.streets.get(sid) else { return deed };
    if s.gone.is_some() { return deed; }
    let lets = (t.stands() && today::posted(look, a.town)).then(|| rent_of_a_room(look, today, a.town, t, a.village.is_some())).flatten();
    wear::a_year(look, today, a, t, sid, s, lets, look.luck(s.key, "a street's wear"), &mut deed.tray);
    if !t.stands() || !today::posted(look, a.town) || t.homes.is_empty() { return deed; }
    let Some(hour) = today.hour(look, a.town) else { return deed };
    let luck = look.luck(s.key, "a street's year");

    if a.clearing.is_some() { return deed; }
    let since = s.fallen.iter().map(|f| f.fell).fold(s.laid, Day::max);
    // While the walls stand in the grass one still sees that there was a street between them.
    let lasts = if s.fallen.is_empty() { look.given(&GROWN_OVER) } else { land::walls_stand() };
    // Rows that somebody left half built here. The walls stand on plots of their own.
    let from = look.board.half_built.partition_point(|w| w.street < sid);
    let walls = &look.board.half_built[from..from + look.board.half_built[from..].partition_point(|w| w.street == sid)];
    if s.houses.is_empty() && walls.is_empty() && look.day.years_since(since) > lasts && !today.on_street.contains_key(&sid) {
        deed.tray.ground(Party::Council(a.town), NO_ANSWER, GroundAct::EndStreet { street: sid });
        return deed;
    }
    let Some((middle, _)) = s.line.at(s.line.length_m() / 2.0) else { return deed };
    let Some(under) = look.land.under(middle) else { return deed };
    let lane = a.village.is_some();
    let Some(rent) = rent_of_a_room(look, today, a.town, t, lane) else { return deed };
    let who = builder(look, today, a.town, t, luck);
    let typical = today.rate(look, a.town);

    // Free ground along it, or a house that is worth less than its ground
    let saves = a.saves as f64;
    let ground = Ground {
        rock: under.rock,
        slope: under.slope as f64,
        saves,
        shops: shops_at(t, saves),
        free_m: free_front(look, today, t, sid, s, walls, saves),
        deep_m: s.deep_m as f64,
        price_m2: t.curve.ground(saves) / typical,
        clears: 0.0,
        lane,
    };
    let mut full = true;
    if let Some(who) = &who {
        if let Some(p) = best(look, today, a.town, t, who, &ground, rent, walls, luck) {
            full = false;
            let why = Said::new("towns.build.rooms_wanted").with(Arg::Town(a.town)).with(Arg::Price(Price::from_f64(rent / 12.0)));
            let m2 = p.count as f64 * p.home.plot_m2 as f64;
            let (c, called) = call(look, a.town, sid, s.plan, &wish(who, &p, m2 * ground.price_m2, true, why));
            deed.tray.call(c);
            deed.called.push(called);
            // Whoever builds here buys the plots from whoever has them.
            buy_plots(look, s, who, m2, ground.price_m2, &mut deed.tray);
        }
    }
    if !full { return deed; }
    if let Some(c) = replace(look, today, t, a, s, &ground, rent, hour, typical, luck) {
        deed.clearing = Some(c);
        return deed;
    }
    // Only a street that is built up sends out another.
    let smallest = t.homes.iter().map(|h| h.front_m()).fold(f64::INFINITY, f64::min);
    if ground.free_m < smallest * 2.0 {
        if let Some(who) = &who { onward(me, look, today, a, sid, s, who, rent, typical, luck, &mut deed); }
    }
    deed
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
    let offered = || look.board.wares[(town, ware)].turned_away.map(|p| p.to_f64() * 12.0);
    let cost = || (t.curve.edge_room > 0.0 && t.people > 0 && t.stock(lane)[0] < 1.0).then_some((t.curve.edge_room - if lane { t.lane_warm } else { t.usual_warm }) as f64 * 1.1);
    usual.or_else(offered).or_else(cost).filter(|r| *r > 0.0)
}

/// Metres of front in a street on which another house could stand, both sides together. What
/// stands, half built or whole, and what is rising takes its own; a corner and a church take some as well. Behind the
/// deep plots of the old roads, where ground is dear, courts are built on as if they were front.
fn free_front(look: &Look, today: &Today, t: &Town, sid: StreetId, s: &land::Street, walls: &[board::HalfLine], saves: f64) -> f64 {
    const CORNERS: f64 = 0.92;
    const COURTS_FROM_M: f32 = 40.0;
    let rows = s.houses.iter().map(|h| (h.build, h.count)).chain(walls.iter().map(|w| (w.build, w.count)));
    let used: f64 = rows.filter_map(|(build, n)| look.facts.builds.get(build).filter(|b| !b.within).map(|b| land::plot_of(b).front_m * n as f64)).sum();
    // Those that are rising are known by the ground they take.
    let rising = today.on_street.get(&sid).copied().unwrap_or(0.0) / (s.deep_m as f64).max(1.0);
    let whole = s.line.length_m() * s.plan.sides() as f64 * CORNERS;
    let far = t.curve.far as f64;
    let courts = if s.deep_m >= COURTS_FROM_M && far > 0.0 { 0.8 * maths::ease(0.45, 0.9, saves / far) } else { 0.0 };
    let yards: f64 = {
        let laid = [Laid::of(s)];
        let room = Room { land: look.land, day: look.day, laid: &laid, kept: &[], barriers: &[], near: None };
        let around = s.line.bounds().grown((s.half_m + s.deep_m) as f64);
        let on = look.land.sites_in(&around, look.day).into_iter().map(|id| &look.land.sites[id]).filter(|x| !matches!(x.what, land::SiteUse::Way(_)));
        on.flat_map(|x| room.takes_front(&x.edge)).map(|x| x.1).sum()
    };
    (whole - yards).max(0.0) * (1.0 + courts) - used - rising
}

// ---------------------------------------------------------------- who builds

/// Somebody with coin to spare, drawn by how much they have. A family that lives from rents
/// has more of it lying idle than one that lives from its hands, so it is mostly landlords,
/// now and then a rich brewer, and in a new place whoever has saved something.
pub(crate) fn builder(look: &Look, today: &Today, town: TownId, t: &Town, luck: Chance) -> Option<Builder> {
    let loan = today.loan(look, town);
    let mut all: Vec<(Party, f64)> = Vec::new();
    for g in today.groups_of(town) {
        let l = &look.board.groups[g];
        let heads = (l.women + l.men + l.children) as f64;
        // Some months' living is kept in the house.
        let living = l.income.iter().map(|i| *i as f64).sum::<f64>() * heads * look.given(&KEEPS_MONTHS) / 12.0;
        let spare = l.coin.to_f64() - living;
        // Not those who want their savings for bread, and not for less than a cottage.
        if spare > 1.0 && l.hungry_months < 1.0 { all.push((Party::Group(g), spare)); }
    }
    // The council borrows on its taxes at the price of a safe loan. It builds where rooms
    // were wanted in vain and nobody else has answered.
    let short = lacking(look, town, today, false);
    if let (Some(c), Some(_)) = (look.board.councils.get(town), loan) {
        if c.stands && t.rooms > 0.0 && short > t.stock(false)[0] as f64 * look.given(&EMPTY_USUAL) {
            all.push((Party::Council(town), c.coin.to_f64() * look.given(&COUNCIL_PUTS)));
        }
    }
    let weights: Vec<f64> = all.iter().map(|a| a.1).collect();
    let (who, spare) = all[luck.why("who walks along it").pick(&weights)?];
    as_builder(look, today, town, who, spare)
}

/// Rooms that were lacking at the old rents. Once a rent has climbed the last who go
/// without are few, so it is not they who are counted (treaty 4); where nobody lets any
/// they are all there is. Orders that were not filled are given again every week, so a month
/// counts them four times.
pub(crate) fn lacking(look: &Look, town: TownId, today: &Today, lane: bool) -> f64 {
    let line = &look.board.wares[(town, today.wares.rooms(lane))];
    line.short.max(line.unmet).to_f64() * 7.0 / 30.0
}

pub(crate) fn as_builder(look: &Look, today: &Today, town: TownId, who: Party, spare: f64) -> Option<Builder> {
    let purse = today::purse_in(look, who, town)?;
    let own = look.given(&OWN_LEAST);
    let loan = today.loan(look, town);
    let patient = match (who, loan) {
        (Party::Council(_) | Party::State, Some(l)) => l,
        _ => today::temper(look, who).patience(),
    };
    let (rate, own_share) = loan.map_or((patient, 1.0), |l| (own * patient + (1.0 - own) * l, own));
    // What houses of theirs will still cost that are going up here is spoken for.
    let spare = spare.min(look.books.can_pay(purse).to_f64()) - today.has_to_pay(look, town, who) * own;
    (spare > 0.0).then_some(Builder { who, purse, spare, rate: rate.max(0.001), own_share })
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
        a_year: room * h.rooms as f64 * (1.0 - g.get(&EMPTY_USUAL)) + shops * plot - h.keep as f64,
        grows: 0.0,
        years: h.years as f64,
        wait: months / 12.0,
        // The ground is still there when the walls are gone.
        scrap: price_m2 * plot,
        patience,
    }
}

/// The best house for a piece of ground, and how many of them. `walls` are rows that somebody left half
/// built there: of such houses only the rest has to be paid for, and something for the walls.
///
/// Two things keep somebody from building though it seems to pay. He knows from the street how long such a house takes here
/// ([`Today::takes_months`]), and waits so long for the first rent. And he asks the joiner when he could have his
/// doors: if those who wait for some already are not served within the season, he does not begin, and
/// walks along again next year.
#[allow(clippy::too_many_arguments)]
fn best(look: &Look, today: &Today, town: TownId, t: &Town, who: &Builder, ground: &Ground, rent: f64, walls: &[board::HalfLine], luck: Chance) -> Option<Pick> {
    let g = look.givens;
    let after = |rooms: f64| rooms_after(look, today, town, t, ground.lane, rent, rooms);
    let dug = cost::ground(look, town, &GroundWork { cut_m3: vec![(ground.rock, 100.0)], fill_m3: 100.0, carried_m: 15.0, ..GroundWork::default() }).coin / 100.0;

    let mut found: Option<(f64, Pick)> = None;
    for h in &t.homes {
        let plot = h.plot_m2 as f64;
        let half = walls.iter().find(|w| w.build == h.build && w.storeys == h.storeys);
        // Their plots are taken already.
        let fits = half.map_or((ground.free_m / h.front_m()).floor(), |w| w.count as f64);
        // What needs a plot twice as deep as those of this street would stand in the next one.
        if fits < 1.0 || plot / h.front_m() > ground.deep_m * 1.6 || (h.steepest > 0.0 && ground.slope > h.steepest as f64) { continue; }
        // A level floor on a slope: twice as wide takes eight times the earth.
        let wide = maths::sqrt(h.floor_m2 as f64 / 2.0);
        let earth = ground.slope * wide * wide * wide / 4.0 * dug;
        // Of the kind of house and not of its height: how high to build is the ground's to say.
        let taste = luck.why("how they reckon").nth(h.build.index() as i64).around(1.0, g.get(&DIFFER));
        let costs = half.map_or(h.cost as f64, |w| h.cost as f64 * (1.0 - w.done as f64) + w.price as f64);
        let outlay = costs * taste + earth + ground.price_m2 * plot + ground.clears * plot;
        let better = t.better(ground.lane, h.warm as f64, ground.saves);
        let months = today.takes_months(town, h);
        let hope = |room: f64| hope(g, h, months, room + better, ground.shops, ground.price_m2, who.rate);
        let can = (who.spare * g.get(&PUTS_IN) / (outlay * who.own_share).max(1e-9)).floor();
        // Whoever can pay for one house alone builds one, if they have the whole share.
        let can = if can < 1.0 && who.spare >= outlay * who.own_share { 1.0 } else { can };
        let mut n = fits.min(can);
        while n >= 1.0 {
            let hope = hope(after(n * h.rooms as f64));
            let worth = hope.worth();
            if worth > outlay && would_come(look, today, town, h, ground.lane, n * half.map_or(1.0, |w| 1.0 - w.done as f64)) {
                let gains = worth / outlay.max(1e-9);
                if found.as_ref().is_none_or(|f| gains > f.0) {
                    found = Some((gains, Pick { home: *h, count: n as u32, outlay: outlay * n, a_year: hope.a_year * n, worth: worth * n }));
                }
                break;
            }
            n = (n / 2.0).floor();
        }
    }
    found.map(|f| f.1)
}

/// Could somebody who begins so many houses today have all that goes into them in time? Those who build here already
/// want theirs before him, also what they have not asked for yet. He is content if it comes within a season, or
/// while the walls go up.
///
/// That he does not begin takes no work from the joiner: the rows that stand open and the menders ask at every
/// market for more than he makes. (Tried, 25 December 2026: he orders all the same, as long as a joiner who only
/// replaces what falls could serve the line in a season. A tenth to seven tenths as many houses were finished, for
/// with so many orders at the market no line was ever short enough for anybody to begin.)
pub(crate) fn would_come(look: &Look, today: &Today, town: TownId, h: &Home, lane: bool, houses: f64) -> bool {
    let content = content_to_wait(look, h.months as f64);
    let comes = |(g, each): (GoodId, f64)| cost::months_to_have(look, town, g, each * houses, today.still_take(look, town, g, lane)) <= content;
    homes::takes(look, town, h.build, h.storeys).into_iter().all(comes)
}

/// Months for which a builder is content to wait for the last load of a house that takes him so many.
pub(crate) fn content_to_wait(look: &Look, months: f64) -> f64 { look.given(&cost::SEASON_MONTHS).max(months) }

/// The good for which whoever would build one such house today would wait longest, and for how many months, if that
/// is longer than he would: the reason why nobody begins one here though it seems to pay.
pub(crate) fn waits_for(look: &Look, today: &Today, town: TownId, h: &Home, lane: bool) -> Option<(GoodId, f64)> {
    let waits = homes::takes(look, town, h.build, h.storeys).into_iter().map(|(g, each)| (g, cost::months_to_have(look, town, g, each, today.still_take(look, town, g, lane))));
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
/// and all, against what the old ones will still bring.
#[allow(clippy::too_many_arguments)]
fn replace(look: &Look, today: &Today, t: &Town, a: &Along, s: &land::Street, ground: &Ground, rent: f64, hour: f64, typical: f64, luck: Chance) -> Option<Clearing> {
    let guarded = look.board.effects.to(Some(a.town), "law.old_buildings", None).filter(|years| *years >= 1.0);
    let let_out = 1.0 - look.given(&EMPTY_USUAL);
    let mut best_one: Option<(f64, Clearing)> = None;
    // Nobody pulls the house down in which its owner lives.
    for h in s.houses.iter().filter(|h| h.own == 0) {
        let age = look.day.year() - h.built;
        if guarded.is_some_and(|years| age as f64 >= years) { continue; }
        let Some(b) = look.facts.builds.get(h.build) else { continue };
        let old = t.homes.iter().find(|x| x.build == h.build && x.storeys == h.storeys);
        let plot = (b.floor_m2 + b.yard_m2).max(1.0);
        let rooms = homes::rooms_in(look.facts, h.build, h.storeys);
        let (keep, warm) = old.map_or((0.0, t.usual_warm as f64), |x| (x.keep as f64, x.warm as f64));
        let better = t.better(a.village.is_some(), warm, a.saves as f64);
        // Its walls have so many years left, fewer where nobody has mended it; then it is worth its
        // ground.
        let gone = (h.worn[0] as f64 * (h.count - h.empty.min(h.count)) as f64 + h.worn[1] as f64 * h.empty as f64) / 1000.0 / h.count.max(1) as f64;
        let left = ((homes::walls_last(look.facts, b, h.material) - age as f64) * (1.0 - gone.min(1.0))).max(5.0);
        let stands = Hope { a_year: (rent + better) * rooms * let_out + ground.shops * plot - keep, grows: 0.0, years: left, wait: 0.0, scrap: ground.price_m2 * plot, patience: typical }.worth().max(0.0);
        let Some(purse) = today::purse_in(look, h.owner, a.town) else { continue };
        let Some(who) = as_builder(look, today, a.town, h.owner, look.books.can_pay(purse).to_f64() * look.given(&PUTS_AGAIN)) else { continue };
        let floors = b.floor_m2 * h.storeys.max(1) as f64;
        let down = floors * look.given(&DOWN_HOURS_M2) * hour / plot;
        // The ground is theirs already, so it costs them nothing more; but it is what the
        // old house stood on, and is counted in its worth.
        let here = Ground { free_m: land::plot_of(b).front_m * h.count as f64, clears: down, ..*ground };
        let Some(p) = best(look, today, a.town, t, &who, &here, rent, &[], luck.why("in its place").who(look.facts.builds[h.build].key)) else { continue };
        let new_m2 = p.count as f64 * p.home.plot_m2 as f64;
        let clears = (new_m2 / plot).ceil().min(h.count as f64);
        // What the new houses are worth beyond their cost and their ground, and the ground
        // itself, against the old houses with theirs.
        let gain = p.worth - p.outlay + ground.price_m2 * new_m2 - stands * clears;
        if gain <= 0.0 || best_one.as_ref().is_some_and(|x| gain <= x.0) { continue; }
        let more = p.home.rooms as f64 * p.count as f64 > rooms * clears;
        let why = Said::new(if more { "towns.build.ground_dearer" } else { "towns.build.old_worn" }).with(Arg::Build(h.build)).with(Arg::Year(h.built));
        let w = wish(&who, &p, ground.price_m2 * new_m2, false, why);
        best_one = Some((gain, Clearing { build: h.build, built: h.built, count: clears as u32, rooms_each: rooms as f32, since: look.day, then: w }));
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

#[allow(clippy::too_many_arguments)]
fn onward(me: &Towns, look: &Look, today: &Today, a: &Along, sid: StreetId, s: &land::Street, who: &Builder, rent: f64, typical: f64, luck: Chance, deed: &mut Deed) {
    let t = &me.towns[a.town];
    let winds = look.given(&WINDS);
    let end = s.line.0.last().copied().unwrap_or(t.at);
    let Some(under) = look.land.under(end) else { return };
    // What would be built, if there were a street. Its place is not known yet: about as far
    // out as this one ends.
    let saves = if a.village.is_some() { 0.0 } else { t.saves(end, winds) };
    let price_m2 = t.curve.ground(saves) / typical;
    let most = look.given(&STREET_MOST_M);
    let ground = Ground { rock: under.rock, slope: under.slope as f64, saves, shops: shops_at(t, saves), free_m: most * 2.0, deep_m: 75.0, price_m2, clears: 0.0, lane: a.village.is_some() };
    let luck = luck.why("a new street");
    let Some(p) = best(look, today, a.town, t, who, &ground, rent, &[], luck) else { return };
    let young = look.day.years_since(t.founded) < look.given(&YOUNG_YEARS);
    let on_wheels = t.pace.iter().filter(|p| (**p as f64) < 1.0 / look.given(&WHEELED)).count() * 2 >= t.pace.len();
    let plan = plan_for(look.givens, on_wheels, &p.home, p.count, ground.slope, young, luck);
    let deep_m = p.home.deep_m();
    // With room for a few more than are built at once, and long enough to be worth paving.
    let long_m = (p.count as f64 * p.home.front_m() / 2.0 * 1.15 + s.half_m as f64 + s.deep_m as f64).clamp(2.0 * look.given(&STREET_LEAST_M), most);

    let around = s.line.bounds().grown(long_m + 150.0);
    let mut laid: Vec<Laid> = vec![Laid::of(s)];
    laid.extend(look.land.streets_in(&around, look.day).into_iter().filter(|o| *o != sid).map(|o| Laid::of(&look.land.streets[o])));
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
    let Some((fitted, plan)) = found else { return };
    let line = fitted.line;
    let Some((middle, _)) = line.at(line.length_m() / 2.0) else { return };
    let saves = if a.village.is_some() { 0.0 } else { t.saves(middle, winds) };
    let half_m = plan.half_m();
    let room = line.length_m() * (deep_m + half_m as f64) * plan.sides() as f64;
    let count = p.count.min((fitted.front_m / p.home.front_m()) as u32);
    if count == 0 { return; }
    let share = count as f64 / p.count as f64;
    let part = Pick { home: p.home, count, outlay: p.outlay * share, a_year: p.a_year * share, worth: p.worth * share };
    let why = Said::new("towns.build.new_street").with(Arg::Town(a.town)).with(Arg::Price(Price::from_f64(rent / 12.0)));
    let bought = room * price_m2;
    let ground = layout::ground_under(look.land, &line, half_m as f64, deep_m, plan.sides());
    let plots = count as f64 * p.home.plot_m2 as f64 * price_m2;
    let mut w = wish(who, &part, plots, false, why);
    w.own = (w.cost * who.own_share).max(w.cost.min(who.spare - bought)).max(0.0);
    let new = NewStreet { town: a.town, plan, half_m, deep_m: deep_m as f32, belongs: a.village.map_or(Belongs::Town, Belongs::Village), saves: saves as f32, first: Vec::new(), ground, price_m2, wish: Some(w) };
    deed.lay.push((who.who, line, new));
}

/// A lane out among the fields, where hands walk far to their work. Whoever builds there to let is paid what a
/// room in the villages lets for, and nothing for the walk to the fields: all rooms on the land of a town go at one
/// price, and no tenant gives more for one near his field.
pub(crate) fn farm_lane(me: &Towns, look: &Look, today: &Today, tract: TractId, town: TownId) -> Option<Deed> {
    let t = me.towns.get(town).filter(|t| t.stands() && today::posted(look, town) && !t.homes.is_empty())?;
    let g = look.givens;
    // Those of a pit or a mill out here as well as those of the fields.
    let hands = today.live.get(tract)?.iter().map(|h| *h as f64).sum::<f64>() / g.get(&HEADS_A_HAND);
    if hands < 1.0 { return None; }
    let land = look.land;
    let at = land.tracts[tract].middle;
    const LOOKS_M: f64 = 3000.0;
    let mut near = t.at.far(at).min(LOOKS_M * 2.0);
    let round = land.streets_in(&base::geo::Bounds::of(&[at]).grown(LOOKS_M), look.day);
    for s in &round {
        if let Some((_, _, far)) = land.streets[*s].line.nearest(at) { near = near.min(far); }
    }
    // Within a third of the way to the next village the hands live where they are.
    if near < g.get(&VILLAGES_APART_KM) * 1000.0 / 3.0 { return None; }
    let luck = look.luck(land.tracts[tract].key, "a lane among the fields");
    let who = builder(look, today, town, t, luck)?;
    let why = Said::new("towns.build.near_the_fields").with(Arg::Number(near / 1000.0, Unit::Kilometres));
    let ways = vec![luck.why("which way it runs").between(0.0, maths::TAU)];
    row_out_there(look, today, town, t, &Row { at, ways, near_m: near, hands, walk: 0.0, who, why }, luck)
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
    pub who: Builder,
    pub why: Said,
}

/// A lane with as many houses as pay and as he can pay for.
pub(crate) fn row_out_there(look: &Look, today: &Today, town: TownId, t: &Town, r: &Row, luck: Chance) -> Option<Deed> {
    let (g, land) = (look.givens, look.land);
    let (at, tract) = (r.at, land.tract_at(r.at)?);
    let hour = today.hour(look, town)?;
    let rent = rent_of_a_room(look, today, town, t, true)?;
    let rooms = r.hands * g.get(&HEADS_A_HAND) * g.get(&ROOMS_A_HEAD);
    // There and back on every working day, for each hand; shared by the rooms its family
    // lives in.
    let walked = 2.0 * cost::WORK_DAYS * r.near_m / 1000.0 * g.get(&WINDS) * cost::about_km(look, town, hour) * r.walk / rooms;
    let who = &r.who;
    let round = land.streets_in(&base::geo::Bounds::of(&[at]).grown(3000.0), look.day);
    let under = land.under(at)?;
    let fields = look.board.tracts[tract].rent.max(0.0) as f64 / 10_000.0 / today.rate(look, town);
    // As far from the market place as any room can be, which is how its landlord will reckon with it from the day it
    // stands (`NewStreet::saves` below, `rooms.rs`).
    let ground = Ground { rock: under.rock, slope: under.slope as f64, saves: walked, shops: 0.0, free_m: 2.0 * g.get(&STREET_MOST_M), deep_m: 75.0, price_m2: fields, clears: 0.0, lane: true };
    let mut p = best(look, today, town, t, who, &ground, rent, &[], luck)?;
    let count = p.count.min((rooms / p.home.rooms as f64).ceil() as u32);
    // One family more or less is no reason for a lane: a cabin stands on the farm.
    if count == 0 { return None; }
    let share = count as f64 / p.count as f64;
    p = Pick { home: p.home, count, outlay: p.outlay * share, a_year: p.a_year * share, worth: p.worth * share };
    let deep_m = p.home.deep_m();
    let long_m = (count as f64 * p.home.front_m() / 2.0).clamp(g.get(&STREET_LEAST_M), g.get(&STREET_MOST_M));
    let laid: Vec<Laid> = round.iter().map(|s| Laid::of(&land.streets[*s])).collect();
    let plan = StreetPlan::Lane;
    let wanted = Wanted { plan, long_m, half_m: plan.half_m() as f64, deep_m, front_m: p.home.front_m() };
    let room = Room { land, day: look.day, laid: &laid, kept: &[], barriers: &[], near: None };
    let line = r.ways.iter().find_map(|way| room.may_lie(None, layout::road(land, at, *way, long_m, long_m * 0.8, luck)?, &wanted))?.line;
    let ground = layout::ground_under(land, &line, plan.half_m() as f64, deep_m, plan.sides());
    let w = wish(who, &p, count as f64 * p.home.plot_m2 as f64 * fields, true, r.why.clone());
    let new = NewStreet { town, plan, half_m: plan.half_m(), deep_m: deep_m as f32, belongs: Belongs::Fields, saves: 0.0, first: Vec::new(), ground, price_m2: fields, wish: Some(w) };
    let mut deed = Deed::default();
    deed.lay.push((who.who, line, new));
    Some(deed)
}