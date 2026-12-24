//! How far it is. Routes over the whole net are looked for town by town, each on a day of
//! its own; what a merchant keeps of them is a short list of towns worth thinking about.

use crate::common::{Common, alive, heads, wage};
use crate::fares::{Fare, NOBODY, NO_WAY, from_elsewhere};
use crate::given::*;
use base::*;
use board::Look;
use facts::{Medium, Travels};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use ways::{Carted, Rate, Reaching, Route, RoutesFrom};

/// From one town to another, as the carriers of the first would do it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Leg {
    pub to: u32,
    /// Through a pipe: for what else would go in tank wagons, and nothing else.
    pub pipe: bool,
    /// Pounds for a tonne, everything counted, and the tolls in it.
    pub tonne: f32,
    pub toll: f32,
    pub km: f32,
    pub days: f32,
    /// Hands' hours for a tonne, all the way.
    pub hours: f32,
    /// How many times as hard the way is as an empty one in good repair, when it was last looked for. What
    /// carriers ask changes more often than that, and says nothing about the road.
    pub felt: f32,
    /// Kilometres on each kind of way, climbing, mud and crowding put in as length; and how
    /// often a tonne is put on or taken off there.
    pub on: Vec<(WayKindId, f32, f32)>,
    /// Only for pipes. All others are on the board.
    pub links: Vec<(LinkId, bool)>,
}

/// Where a sack could go and what that costs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Way {
    /// Pounds for one measure.
    pub pounds: f64,
    pub weeks: f64,
    /// Days of those that it waits for a cart or a boat.
    pub waits: f64,
    /// The town whose carriers take it: that from which it goes, or that to which it goes.
    pub by: TownId,
    /// How many measures they would promise somebody today.
    pub room: f64,
}

impl Common {
    /// The leg from one town to another, or, where only the other way is known, that one.
    pub fn leg(&self, from: TownId, to: TownId, pipe: bool) -> Option<&Leg> {
        let one = |a: TownId, b: TownId| self.legs.get(a)?.iter().find(|l| l.to == b.0 && l.pipe == pipe);
        one(from, to).or_else(|| one(to, from))
    }

    /// The leg a good would take: oil by pipe or in tank wagons, whichever is cheaper, all
    /// else by the ordinary ways.
    pub fn goes(&self, look: &Look, from: TownId, to: TownId, good: GoodId) -> Option<&Leg> {
        let pipe = || self.leg(from, to, true);
        let ways = || self.leg(from, to, false);
        match look.facts.goods[good].travels {
            Travels::Never | Travels::Wire | Travels::Signal => None,
            Travels::Pipe => pipe(),
            Travels::Tank => match (pipe(), ways()) {
                (Some(p), Some(w)) => Some(if p.tonne <= w.tonne { p } else { w }),
                (p, w) => p.or(w),
            },
            Travels::Loose | Travels::Sacks | Travels::Boxed | Travels::OnFoot => ways(),
        }
    }

    /// To bring one measure of a good from here to there. None where it cannot go.
    ///
    /// Carters of both towns are on that road, and those of the other one go home again. So whoever sends
    /// something asks at the inn for them too, and gives it to them when his own carters ask more or have no
    /// cart free for weeks. A letter has to go there first, and a cart to come.
    pub fn way(&self, look: &Look, from: TownId, to: TownId, good: GoodId) -> Option<Way> {
        let own = self.way_by(look, from, to, from, good);
        if own.is_some_and(|w| w.waits <= 1.0) || look.facts.goods[good].travels == Travels::Pipe { return own; }
        let theirs = self.way_by(look, from, to, to, good);
        // Whoever is in a hurry gives a tenth more for each week.
        let felt = |w: &Way| w.pounds * (1.0 + look.given(&RUSH) * w.weeks) * if w.waits > look.given(&CLEARS_DAYS) { NO_WAY } else { 1.0 };
        match (own, theirs) {
            (Some(a), Some(b)) => Some(if felt(&b) < felt(&a) { b } else { a }),
            (a, b) => a.or(b),
        }
    }

    /// The same with the carriers of one of the two.
    fn way_by(&self, look: &Look, from: TownId, to: TownId, by: TownId, good: GoodId) -> Option<Way> {
        let leg = if by == from { self.goes(look, from, to, good) } else { self.goes(look, to, from, good).filter(|l| !l.pipe) }?;
        // It waits where most is waiting on its way. Cattle wait for a drover.
        let on_foot = look.facts.goods[good].travels == Travels::OnFoot;
        let hauler = self.hauler(by)?;
        let (wait, room_h) = match self.waits.get(by).filter(|_| !on_foot) {
            Some(waits) => leg.on.iter().filter_map(|on| waits.get(on.0.index())).fold((0.0, f64::INFINITY), |m: (f64, f64), w| (m.0.max(w[0] as f64), m.1.min(w[1] as f64))),
            None => (hauler.drove_days as f64, f64::INFINITY),
        };
        // Whoever comes to the inn is not the only one that day.
        let room = look.given(&ONE_SENDER) * room_h / (leg.hours as f64 * self.load_t[good] as f64).max(1e-9);
        let rush = look.given(&RUSH) * wait / 7.0;
        let pays = self.pays_t[good] as f64;
        let days = if on_foot {
            // Cattle walk. Somebody walks behind them.
            leg.km as f64 / look.given(&DROVE_KM_HOUR) / look.given(&DROVE_HOURS)
        } else {
            leg.days as f64
        };
        let comes = if by == from { 0.0 } else { leg.days as f64 };
        Some(Way { pounds: leg.tonne as f64 * (1.0 + rush) * pays, weeks: (days + wait + comes) / 7.0, waits: wait, by, room })
    }
}

/// Looks for the ways out of some towns, all of them at once. `travels` says for what.
pub(crate) fn search(look: &Look, common: &Common, towns: &[TownId], travels: Travels) -> Vec<(TownId, Arc<RoutesFrom>)> {
    let nodes: Vec<NodeId> = look.board.towns.iter().map(|(_, t)| t.node).collect();
    towns
        .par_iter()
        .map(|town| {
            let hour = cost::travel_hour(look, wage(look, common, *town, common.labourer));
            let found = look.ways.routes_from(nodes[town.index()], &nodes, &common.rates, travels, hour, look.facts);
            (*town, Arc::new(found))
        })
        .collect()
}

/// The towns a merchant here keeps an eye on: the cheapest to get to, and of those further
/// off the ones with most people for what it costs.
/// `old` are the legs as they were, for routes that were not looked for again today.
#[allow(clippy::too_many_arguments)]
pub(crate) fn legs(look: &Look, common: &Common, fares: &[Fare], from: TownId, routes: &RoutesFrom, old: Option<&[Leg]>, pipe: bool) -> Vec<Leg> {
    let mut there: Vec<(TownId, &Route)> = routes
        .loads
        .iter()
        .filter(|(to, _)| *to != from && alive(look, *to))
        .filter_map(|(to, r)| r.as_ref().filter(|r| r.tonne.is_finite()).map(|r| (to, r)))
        .collect();
    there.sort_by(|a, b| a.1.tonne.total_cmp(&b.1.tonne).then(a.0.cmp(&b.0)));
    let near = (look.given(&NEAR_TOWNS).max(1.0) as usize).min(there.len());
    let mut far: Vec<(TownId, &Route)> = there.split_off(near);
    let pull = |t: &(TownId, &Route)| heads(look, t.0) / (t.1.tonne + 1e-6);
    far.sort_by(|a, b| pull(b).total_cmp(&pull(a)).then(a.0.cmp(&b.0)));
    far.truncate(look.given(&FAR_TOWNS).max(0.0) as usize);
    let felt = |to: TownId| old.and_then(|o| o.iter().find(|l| l.to == to.0 && l.pipe == pipe)).map(|l| l.felt as f64).filter(|f| *f > 0.0);
    there.into_iter().chain(far).map(|(to, r)| leg(look, common, fares, to, r, felt(to), pipe)).collect()
}

/// The route was found by what carriers ask over the whole region, and knows how full, how
/// worn and how shallow every way is and where a boat finds a quay. So its price stands, and
/// is only turned into what the carriers of this town ask, who may pay other wages.
fn leg(look: &Look, common: &Common, fares: &[Fare], to: TownId, route: &Route, was_felt: Option<f64>, pipe: bool) -> Leg {
    let mut l = Leg { to: to.0, pipe, km: route.km, ..Leg::default() };
    let mut on: Vec<(WayKindId, f64, f64)> = Vec::new();
    let (mut toll, mut days, mut hours) = (0.0, 0.0, 0.0);
    // On new and empty ways: pounds by the region's rates, and by this town's.
    let (mut usual, mut own) = (0.0, 0.0);
    let mut last: Option<(WayKindId, Medium)> = None;
    let mut loads: Vec<WayKindId> = Vec::new();
    for (id, forth) in &route.links {
        let Some(link) = look.ways.links.get(*id) else { continue };
        let kind = link.kind;
        let medium = look.facts.way_kinds[kind].medium;
        // Off the cart and onto the boat.
        match last {
            None => loads.push(kind),
            Some((k, m)) if m != medium => loads.extend([k, kind]),
            Some(_) => {}
        }
        last = Some((kind, medium));
        let f = here(look, common, fares, kind);
        let rate = common.rates.by_kind.get(kind).copied().unwrap_or(f.rate);
        let length = link.length_m / 1000.0;
        let up = link.climb_m[if *forth { 0 } else { 1 }].max(0.0) as f64;
        let along = length + up * f.climb as f64 / 1000.0;
        usual += length * rate.tonne_km + up * rate.tonne_m_up;
        own += length * f.rate.tonne_km + up * f.rate.tonne_m_up;
        toll += link.toll[0].to_f64() * length;
        days += along / (f.km_day as f64).max(0.1);
        hours += along * f.hours_km as f64;
        note(&mut on, kind, along, 0.0);
    }
    loads.extend(last.map(|k| k.0));
    for kind in loads {
        let f = here(look, common, fares, kind);
        usual += common.rates.by_kind.get(kind).map_or(f.rate.tonne_load, |r| r.tonne_load);
        own += f.rate.tonne_load;
        hours += f.hours_load as f64;
        days += look.given(&CHANGE_DAYS);
        note(&mut on, kind, 0.0, 1.0);
    }
    // How many times as hard the real way is as an empty one in good repair. It takes so many
    // times the hours and the feed as well, or the carriers would be paid for nothing.
    let felt = was_felt.unwrap_or(if usual > 0.0 { (route.tonne - toll).max(0.0) / usual } else { 0.0 });
    l.felt = felt as f32;
    if felt > 0.0 {
        l.tonne = (own * felt + toll) as f32;
        l.days = (days * felt) as f32;
        l.hours = (hours * felt) as f32;
    } else {
        // No way between them but open ground: a pack horse goes, as the route has it.
        l.tonne = route.tonne as f32;
        l.days = (route.km as f64 * common.rates.open.hours_km / look.given(&DROVE_HOURS)) as f32;
    }
    l.toll = toll as f32;
    l.on = on.into_iter().map(|(k, a, b)| (k, (a * felt) as f32, (b * felt) as f32)).collect();
    if pipe {
        l.links = route.links.clone();
    }
    l
}

/// What this town's carriers ask on a kind of way, or, where they know nobody for it, those
/// of the other towns.
fn here(look: &Look, common: &Common, fares: &[Fare], kind: WayKindId) -> Fare {
    fares.get(kind.index()).copied().filter(|f| f.rate.tonne_km < NO_WAY).unwrap_or_else(|| {
        let rate: Rate = common.rates.by_kind.get(kind).copied().unwrap_or_default();
        from_elsewhere(look, rate, kind)
    })
}

fn note(on: &mut Vec<(WayKindId, f64, f64)>, kind: WayKindId, km: f64, loads: f64) {
    match on.iter_mut().find(|o| o.0 == kind) {
        Some(o) => {
            o.1 += km;
            o.2 += loads;
        }
        None => on.push((kind, km, loads)),
    }
}

// ---------------------------------------------------------------- travellers

/// Where the people of a town travel to: many to a large town, few to a distant one. For every
/// kilometre of travel sold, so many go there; and as many come home on other days.
pub(crate) fn journeys(look: &Look, common: &Common, town: TownId) -> Vec<(TownId, f64)> {
    let to: Vec<(TownId, f64, f64)> = common
        .legs
        .get(town)
        .into_iter()
        .flatten()
        .filter(|l| !l.pipe && l.km > 0.0)
        .map(|l| (TownId(l.to), l.km as f64, heads(look, TownId(l.to)) / l.km as f64))
        .collect();
    let whole: f64 = to.iter().map(|t| t.2).sum();
    if whole <= 0.0 {
        return Vec::new();
    }
    to.into_iter().map(|(there, km, pull)| (there, pull / whole / km / 2.0)).collect()
}

/// How somebody who pays for a seat gets about from a town.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ride {
    /// Of each kilometre, how much goes over each kind of way.
    pub on: Vec<(usize, f64)>,
    /// Pounds for a kilometre, tolls left out, and kilometres in an hour from door to door.
    pub pays: f64,
    pub kmh: f64,
}

/// By the ways on which people here go to other towns. None where no seat is to be had on any of
/// them, or only one that is slower than one's feet.
pub(crate) fn rides(look: &Look, common: &Common, town: TownId, fares: &[Fare]) -> Option<Ride> {
    let routes = look.board.routes.get(town)?;
    let mut on: Vec<(usize, f64)> = Vec::new();
    let (mut km, mut pays, mut hours) = (0.0, 0.0, 0.0);
    for (there, people) in journeys(look, common, town) {
        let Some(route) = routes.people.get(there).and_then(|r| r.as_ref()) else { continue };
        // A tram goes no further than the last houses, and is paid for by the ride.
        let of_the_town = |id: &LinkId| look.board.trams.iter().any(|t| t.link == *id);
        let links: Vec<&ways::Link> = route.links.iter().filter(|(id, _)| !of_the_town(id)).filter_map(|(id, _)| look.ways.links.get(*id)).collect();
        // Nobody rides half of the way and walks the other half between two towns.
        let seat = |l: &ways::Link| fares.get(l.kind.index()).filter(|f| f.rider != NOBODY);
        if links.is_empty() || !links.iter().all(|l| seat(l).is_some()) { continue; }
        for l in &links {
            let Some(f) = seat(l) else { continue };
            let far = l.length_m / 1000.0 * people;
            km += far;
            pays += far * f.seat_km as f64;
            hours += far * f.seat_hours as f64;
            match on.iter_mut().find(|o| o.0 == l.kind.index()) {
                Some(o) => o.1 += far,
                None => on.push((l.kind.index(), far)),
            }
        }
        hours += people * look.given(&CHANGE_HOURS);
    }
    if km <= 0.0 || hours <= 0.0 { return None; }
    on.iter_mut().for_each(|o| o.1 /= km);
    let ride = Ride { on, pays: pays / km, kmh: km / hours };
    (ride.kmh > look.given(&cost::WALKS_KMH)).then_some(ride)
}

/// What the owners of the ways on those journeys ask, for each kilometre of travel sold. The
/// carriers owe it for everybody they carry, so it is in the price of a seat.
pub(crate) fn person_toll(look: &Look, common: &Common, town: TownId) -> f64 {
    let Some(routes) = look.board.routes.get(town) else { return 0.0 };
    let toll = |links: &[(LinkId, bool)]| -> f64 {
        links.iter().filter_map(|(id, _)| look.ways.links.get(*id)).map(|l| l.toll[1].to_f64() * l.length_m / 1000.0).sum()
    };
    journeys(look, common, town)
        .into_iter()
        .filter_map(|(there, people)| Some(2.0 * people * toll(&routes.people.get(there)?.as_ref()?.links)))
        .sum()
}

/// Which market lies nearest to every field. One sweep outward from all towns at once. And
/// what goes over each lane and road between the farms and villages and their towns in a day:
/// the farms' own carts, the carriers' round, and whoever walks to market.
pub(crate) fn sweep(look: &Look, common: &Common) -> (Arc<Table<TractId, Reaching>>, Vec<Carted>) {
    let towns: Vec<(TownId, NodeId)> = look.board.towns_alive().map(|(id, t)| (id, t.node)).collect();
    let year = base::calendar::DAYS_IN_YEAR as f64;
    // For each who lives in its villages: tonnes brought out and journeys to market, in a day.
    let each: Vec<[f64; 2]> = look
        .board
        .towns
        .iter()
        .map(|(id, t)| {
            let round = look.board.carters.get(id).map_or(0.0, |c| c.a_month as f64 / 30.0);
            [round, t.journeys as f64 / year].map(|x| x / t.country.max(1) as f64)
        })
        .collect();
    let sends = |tract: TractId| {
        let line = look.board.tracts.get(tract)?;
        let town = line.market.filter(|t| look.board.towns.get(*t).is_some_and(|t| t.gone.is_none()))?;
        let live = look.board.live.get(tract).map_or(0.0, |l| (l[0] + l[1]) as f64);
        let [brought, walk] = each[town.index()].map(|x| x * live);
        Some((town, [line.carts as f64 / year, brought, walk]))
    };
    // Whoever sells his own corn goes with it, in his own cart, and has to be home again. By the sack no
    // skipper takes it for less than that cart; what goes by the shipload is a merchant's.
    let kinds = look.facts.way_kinds.rows();
    let cart = kinds.iter().zip(common.rates.by_kind.rows()).filter(|(k, _)| k.worn && k.medium == Medium::Road).map(|(_, r)| *r).filter(|r| r.tonne_km < NO_WAY).min_by(|a, b| a.tonne_km.total_cmp(&b.tonne_km));
    let mut rates = common.rates.clone();
    if let Some(cart) = cart {
        for (r, k) in rates.by_kind.rows_mut().iter_mut().zip(kinds) {
            if matches!(k.medium, Medium::Sea | Medium::River | Medium::Canal) { (r.tonne_km, r.tonne_load) = (r.tonne_km.max(cart.tonne_km), r.tonne_load.max(cart.tonne_load)); }
        }
    }
    let (reach, carted) = look.ways.reaching(look.land, &towns, &rates, look.facts, &sends);
    (Arc::new(reach), carted)
}
