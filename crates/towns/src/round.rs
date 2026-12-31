//! Four times a year, on a day of its own, a town is looked at afresh: where its people
//! work, how fast they get about, what homes cost now, and from that what a square metre
//! is worth from the edge to the middle. Between two rounds everybody goes by the last.

use crate::Towns;
use crate::given::*;
use crate::ground;
use crate::homes::{self, Home, Sky};
use crate::life::take_out;
use crate::markets;
use crate::memory::*;
use crate::today::Today;
use crate::worth::{self, Curve};
use base::geo::Bounds;
use base::*;
use board::{Look, Tray};
use std::collections::BTreeSet;

/// How often, in days.
pub(crate) const EVERY: i32 = 91;

/// Everything that is new after a round.
pub(crate) struct Round {
    pub tray: Tray,
    poles: Vec<Pole>,
    pace: [f32; SECTORS],
    a_km: f32,
    homes: Vec<Home>,
    curve: Curve,
    usual_warm: f32,
    usual_saves: f32,
    lane_warm: f32,
    saves: Vec<(StreetId, f32)>,
    offers: Vec<(TractId, f32)>,
    built_m2: i64,
    streets_m: f32,
    harbour: bool,
    /// Kilometres from its villages and journeys to market a head, if anybody lives there.
    way: Option<(f32, f32)>,
    gone: Vec<StreetId>,
}

pub(crate) fn look_round(me: &Towns, look: &Look, today: &Today, id: TownId) -> Option<Round> {
    let hour = today.hour(look, id)?;
    let t = &me.towns[id];
    let g = look.givens;
    let land = look.land;
    let mut tray = Tray::new();

    // Its streets: how far out they lie, what stands in them
    struct Seen { id: StreetId, middle: Spot, long_m: f64, country: bool, rooms: f64, plots: f64, front_rooms: f64 }
    let mut streets: Vec<Seen> = Vec::new();
    let mut gone = Vec::new();
    let mut owners: BTreeSet<Party> = BTreeSet::new();
    for sid in &t.streets {
        let (Some(a), Some(s)) = (me.streets.get(*sid).and_then(|a| a.as_ref()), land.streets.get(*sid)) else { continue };
        if s.gone.is_some() {
            gone.push(*sid);
            continue;
        }
        let Some((middle, _)) = s.line.at(s.line.length_m() / 2.0) else { continue };
        let (mut rooms, mut plots, mut front) = (0.0, 0.0, 0.0);
        for h in &s.houses {
            owners.insert(h.owner);
            let n = h.count as f64;
            let each = homes::rooms_in(look.facts, h.build, h.storeys);
            rooms += each * n;
            front += each * n / h.storeys.max(1) as f64;
            plots += look.facts.builds.get(h.build).map_or(0.0, |b| b.floor_m2 + b.yard_m2) * n;
        }
        streets.push(Seen { id: *sid, middle, long_m: s.line.length_m(), country: a.village.is_some(), rooms, plots, front_rooms: front });
    }
    let extent_m = streets.iter().filter(|s| !s.country).map(|s| s.middle.far(t.at)).fold(300.0, f64::max);

    // Where they go every day: the largest works each to its own gate, the rest, shops and
    // workshops and offices, to the middle.
    let hands = (t.own() as f64 / g.get(&HEADS_A_HAND)).max(1.0);
    // Whoever works in a pit two hours away lives there, in a village.
    let mut sited: Vec<(f32, Spot)> = today.sited_in(id).iter().filter(|s| !t.is_out(s.gate)).map(|s| (s.hands, s.gate)).collect();
    sited.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    const GATES: usize = 7;
    sited.truncate(GATES);
    let at_gates: f64 = sited.iter().map(|s| s.0 as f64).sum();
    // Everybody buys in the middle, wherever they work.
    let whole = hands.max(at_gates) / (1.0 - g.get(&TO_THE_MIDDLE)).max(0.05);
    let mut poles: Vec<Pole> = sited.iter().map(|s| Pole { at: s.1, share: (s.0 as f64 / whole) as f32 }).collect();
    poles.insert(0, Pole { at: t.at, share: (1.0 - at_gates / whole) as f32 });

    // What a kilometre costs in each direction
    let winds = g.get(&WINDS);
    // Whoever has a bicycle or a car of his own goes by that, wherever the street leads.
    let walk = cost::about_km(look, id, hour);
    let mut pace = [1.0f32; SECTORS];
    let round_m = (extent_m * 2.0).clamp(3000.0, 30_000.0);
    for l in look.ways.links_in(&Bounds::of(&[t.at]).grown(round_m), look.day) {
        let link = &look.ways.links[l];
        if link.closed.is_some() { continue; }
        let Some(r) = look.board.rates.by_kind.get(link.kind) else { continue };
        let carries = look.facts.way_kinds[link.kind].carriers.iter().any(|c| c.seats > 0.0);
        if !carries || r.hours_km <= 0.0 { continue; }
        // On a road one gets on by a bus, where one runs. Without that it is his own feet or wheels.
        if look.facts.way_kinds[link.kind].medium == facts::Medium::Road && !look.board.buses.iter().any(|b| b.link == l) { continue; }
        let a_km = r.person(cost::travel_hour(look, hour));
        // A stop is not at everybody's door: a part of every way is still walked.
        let beside = (a_km / walk.max(1e-9) + g.get(&STILL_WALKED)).min(1.0) as f32;
        for s in &link.line.0 {
            if s.far(t.at) > round_m || s.far(t.at) < 150.0 { continue; }
            let p = &mut pace[worth::sector(t.at, *s)];
            *p = p.min(beside);
        }
    }
    // Of those who live in its own streets, by the rooms there. Whoever lives on its land has other ways, and his house on a farm is in no street.
    let rooms_in_town: f64 = streets.iter().filter(|s| !s.country).map(|s| s.rooms).sum();
    let heads_a_room = if rooms_in_town > 1.0 && t.own() > 0 { base::limit::hold("towns: heads to a room", t.own() as f64 / rooms_in_town, 0.05, 12.0) } else { 1.0 / g.get(&ROOMS_A_HEAD) };
    let a_km = heads_a_room * g.get(&TOWN_TRIPS) * 2.0 * walk;

    // How much dearer it is to live at the edge than in the middle. The edge is where nine
    // rooms in ten lie nearer.
    let journeys = |at: Spot| a_km * worth::walks_km(at, t.at, &poles, &pace, winds);
    let mut out: Vec<(f64, f64)> = streets.iter().filter(|s| !s.country && s.rooms > 0.0).map(|s| (journeys(s.middle), s.rooms)).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut edge = 0.0;
    let mut sum = 0.0;
    for (j, r) in &out {
        edge = *j;
        sum += r;
        if sum >= 0.9 * rooms_in_town { break; }
    }
    let middle = journeys(t.at);
    let far = (edge - middle).max(0.0);
    let saves = |at: Spot| (far - (journeys(at) - middle)).max(0.0);

    // What homes cost, and with that the ground
    let sky = Sky::at(land, t.at);
    let homes = homes::known(look, id, &sky, homes::comfort(look, id, hour));
    let (mut rent, mut rented) = (0.0, 0.0);
    for x in t.tracts.iter().filter_map(|x| look.board.tracts.get(*x)) {
        if x.rent.is_some() { rent += x.rent.to_f64().0; rented += 1.0; }
    }
    let field = if rented > 0.0 { rent / rented / 10_000.0 } else { 0.0 };
    let mut curve = Curve::of(&homes, today.rate(look, id), far, field, g);

    // Shops take the ground floors from the middle outward, as many as were let to them.
    let shop_rooms: f64 = t.lets.iter().filter(|l| l.shop).map(|l| l.rooms as f64).sum();
    let (home_rent, shop_rent) = (today.room_year(look, id, today.wares.home), today.room_year(look, id, today.wares.shop));
    if let (Some(h), Some(s)) = (home_rent, shop_rent) {
        if shop_rooms > 0.0 && s > h {
            let mut by_worth: Vec<(f64, f64, f64)> = streets.iter().filter(|x| !x.country).map(|x| (saves(x.middle), x.front_rooms, x.plots)).collect();
            by_worth.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
            let (mut front, mut plots) = (0.0, 0.0);
            for (v, f, m2) in by_worth {
                front += f;
                plots += m2;
                curve.shops_from = v as f32;
                if front >= shop_rooms { break; }
            }
            if plots > 0.0 { curve.shops_add = ((s - h) * front.min(shop_rooms) / plots) as f32; }
        }
    }

    // What the usual room is like
    let (mut warm, mut saved, mut warmed) = ([0.0; 2], 0.0, [0.0; 2]);
    for s in &streets {
        let Some(street) = land.streets.get(s.id) else { continue };
        let v = if s.country { 0.0 } else { saves(s.middle) };
        for h in &street.houses {
            let n = homes::rooms_in(look.facts, h.build, h.storeys) * h.count as f64;
            saved += v * n;
            // Flats in old walls and huts pass for as warm as the usual room, so they do not say how warm that is.
            let Some(home) = homes.iter().find(|x| x.build == h.build) else { continue };
            warm[s.country as usize] += home.warm as f64 * n;
            warmed[s.country as usize] += n;
        }
    }
    // Where nobody lives yet it is like whatever costs least.
    let cheapest = || homes.iter().min_by(|a, b| a.a_year(0.1).total_cmp(&b.a_year(0.1))).map_or(0.0, |h| h.warm as f64);
    let [usual_warm, lane_warm] = [0, 1].map(|n| if warmed[n] > 0.0 { warm[n] / warmed[n] } else { cheapest() });
    let usual_saves = if rooms_in_town > 0.0 { saved / rooms_in_town } else { 0.0 };

    // Ground near by that somebody could ask for
    const OFFERS: usize = 24;
    let mut offers: Vec<(f64, TractId)> = t
        .tracts
        .iter()
        .filter(|x| { let l = &land.tracts[**x]; l.into.is_empty() && !l.is_water() })
        .map(|x| (land.tracts[*x].middle.far(t.at), *x))
        .filter(|x| x.0 <= (extent_m * 1.6).max(2500.0))
        .collect();
    offers.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    offers.truncate(OFFERS);
    let offers = offers.into_iter().map(|x| (x.1, saves(land.tracts[x.1].middle) as f32)).collect();

    heirs(look, today, id, &owners, &mut tray);
    ground::leases(me, look, today, id, &mut tray);

    Some(Round {
        tray,
        saves: streets.iter().map(|s| (s.id, if s.country { 0.0 } else { saves(s.middle) as f32 })).collect(),
        poles,
        pace,
        a_km: a_km as f32,
        homes,
        curve,
        usual_warm: usual_warm as f32,
        usual_saves: usual_saves as f32,
        lane_warm: lane_warm as f32,
        offers,
        built_m2: streets.iter().filter(|s| !s.country).map(|s| s.plots).sum::<f64>() as i64,
        streets_m: streets.iter().filter(|s| !s.country).map(|s| s.long_m).sum::<f64>() as f32,
        harbour: crate::place::has_landing(land, t.at),
        way: way(me, look, today, id),
        gone,
    })
}

/// How far its country people have to market by road, and how often they go, each counted once.
fn way(me: &Towns, look: &Look, today: &Today, id: TownId) -> Option<(f32, f32)> {
    let c = ground::carting(me, look);
    let goes = markets::goes(look.givens);
    let (mut heads, mut far, mut trips) = (0.0f64, 0.0f64, 0.0f64);
    for tract in &me.towns[id].tracts {
        let Some(live) = today.live.get(*tract).map(|l| l.map(f64::from)).filter(|l| l[0] + l[1] > 0.0) else { continue };
        // Whoever has no way there within reach goes nowhere, and is not counted.
        let Some((km, _)) = ground::way_to(me, look, &c, *tract, |t| t == id) else { continue };
        heads += live[0] + live[1];
        far += (live[0] + live[1]) * km;
        trips += live[0] * goes[0].trips + live[1] * goes[1].trips;
    }
    (heads > 0.0).then(|| ((far / heads) as f32, (trips / heads) as f32))
}

/// Houses whose owners are no more are those of whoever goes on in their place. Where they have died out and left them to nobody they go to those of the town who
/// live from property; else to whoever has most; else to the council.
fn heirs(look: &Look, today: &Today, id: TownId, owners: &BTreeSet<Party>, tray: &mut Tray) {
    let mut lost: Vec<Party> = owners.iter().copied().filter(|p| matches!(p, Party::Group(_) | Party::Firm(_) | Party::Bank(_)) && look.board.gone_since(*p).is_some()).collect();
    lost.retain(|from| {
        let Some(to) = look.who_now(*from) else { return true };
        tray.ground(to, NO_ANSWER, land::GroundAct::PassOn { from: *from, to });
        false
    });
    if lost.is_empty() { return; }
    let rich = |only: bool| {
        today
            .groups_of(id)
            .map(|g| (g, &look.board.groups[g]))
            .filter(|(_, l)| !only || l.lives_on == board::LivesOn::Property)
            .max_by_key(|(g, l)| (l.coin, std::cmp::Reverse(*g)))
            .map(|x| Party::Group(x.0))
    };
    let to = rich(true).or_else(|| rich(false)).unwrap_or(Party::Council(id));
    for from in lost { tray.ground(to, NO_ANSWER, land::GroundAct::PassOn { from, to }); }
}

impl Towns {
    pub(crate) fn enter_round(&mut self, look: &Look, id: TownId, r: Round, tray: &mut Tray) {
        tray.join(r.tray);
        for (s, v) in &r.saves {
            if let Some(a) = self.streets.get_mut(*s).and_then(|a| a.as_mut()) { a.saves = *v; }
        }
        // What has grown over is no street of the town any more, and no lane of its village: one that has neither lanes nor people is given up (`villages::turn`).
        for s in &r.gone {
            let village = self.streets.get(*s).and_then(|a| a.as_ref()).and_then(|a| a.village).and_then(|v| self.villages.get_mut(v));
            if let Some(v) = village { take_out(&mut v.streets, s); }
        }
        let Some(t) = self.towns.get_mut(id) else { return };
        t.streets.retain(|s| !r.gone.contains(s));
        t.poles = r.poles;
        t.pace = r.pace;
        t.a_km = r.a_km;
        t.homes = r.homes;
        t.curve = r.curve;
        t.usual_warm = r.usual_warm;
        t.usual_saves = r.usual_saves;
        t.lane_warm = r.lane_warm;
        t.offers = r.offers;
        t.built_m2 = r.built_m2;
        t.streets_m = r.streets_m;
        t.harbour = r.harbour;
        if let Some(w) = r.way { (t.way_km, t.trips) = w; }
        t.reach = look.board.living.get(id).map_or(1.0, |l| (l.about.kmh as f64 / look.given(&cost::WALKS_KMH)).max(1.0) as f32);
        t.looked = Some(look.day);
    }
}
