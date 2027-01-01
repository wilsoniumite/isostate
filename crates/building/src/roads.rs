//! Looks at the kinds of way: which hold their ground, which are known, what moving a load
//! on them costs, and whose business roads are by law.

use crate::prices;
use base::geo::Bounds;
use base::*;
use board::Look;
use facts::{BuildKind, Carrier, Medium, Travels, WayKind};
use ways::Rate;

/// Rails, water and every road that somebody made have an outline that nobody else may stand
/// on (treaty 41). A track that wheels have worn goes between the hedges, a tram in the
/// street, a pipe under the field and a wire over it.
pub fn holds_ground(kind: &WayKind) -> bool {
    match kind.medium {
        Medium::Rail | Medium::Canal => kind.wide_m >= 5.0,
        Medium::Road => !kind.worn,
        _ => false,
    }
}

/// A road behind a fence: one comes to it at its ends and nowhere between.
pub fn is_fenced(kind: &WayKind) -> bool { kind.medium == Medium::Road && is_own_line(kind) && !kind.worn }

/// Is this plan to make a road of a track that has no ground of its own yet?
pub fn becomes_a_road(look: &Look, plan: &ways::LinePlan) -> bool {
    let kind = |k: WayKindId| look.facts.way_kinds.get(k);
    let worn = |l: &LinkId| look.ways.links.get(*l).and_then(|l| kind(l.kind)).is_some_and(|k| !holds_ground(k));
    plan.in_place && kind(plan.kind).is_some_and(holds_ground) && plan.on.iter().any(worn)
}

/// Does it need a line of its own, or lie down where a lesser one lies already?
pub fn is_own_line(kind: &WayKind) -> bool { kind.betters.is_empty() || kind.medium != Medium::Road }

/// Whose business roads are: 0 nobody's, 1 toll companies', 2 the county's. A law that lets companies have them
/// gives a town none where nobody has heard yet how neighbours borrow against a toll.
pub fn law(look: &Look, town: TownId) -> u8 {
    match prices::setting(look, town, "law.roads", 0.0) as u8 {
        1 if prices::setting(look, town, "road.trusts", 0.0) < 1.0 => 0,
        law => law,
    }
}

/// The best way that wheels wear by themselves.
pub fn cart_kind(look: &Look) -> Option<WayKindId> {
    let carries = |k: &WayKind| k.carriers.iter().map(|c| c.carries_t).fold(0.0, f64::max);
    look.facts
        .way_kinds
        .iter()
        .filter(|(_, k)| k.worn && !k.metre.is_empty())
        .max_by(|a, b| carries(a.1).total_cmp(&carries(b.1)).then(b.0.cmp(&a.0)))
        .map(|k| k.0)
}

/// Bridges, tunnels, locks and ferries that people here know how to build.
pub fn known_builds(look: &Look, town: TownId) -> Vec<BuildId> {
    look.facts.builds.iter().filter(|(_, b)| b.kind == BuildKind::WayPiece && prices::knows(look, town, &b.knows)).map(|b| b.0).collect()
}

/// Kinds somebody here could lay, and that something could move on.
pub fn known_kinds<'a>(look: &Look<'a>, town: TownId) -> Vec<(WayKindId, &'a WayKind)> {
    look.facts
        .way_kinds
        .iter()
        .filter(|(_, k)| prices::knows(look, town, &k.knows) && (!k.metre.is_empty() || k.medium == Medium::Air))
        .filter(|(_, k)| k.metre.iter().all(|(b, _)| look.facts.builds.get(*b).is_some_and(|b| prices::knows(look, town, &b.knows))))
        .filter(|(_, k)| k.carriers.iter().any(|c| prices::knows(look, town, &c.knows)))
        .collect()
}

/// Goods that can go by a medium at all.
pub fn takes(medium: Medium, travels: Travels) -> bool {
    match medium {
        Medium::Pipe => matches!(travels, Travels::Pipe | Travels::Tank),
        Medium::Wire => travels == Travels::Wire,
        _ => !matches!(travels, Travels::Pipe | Travels::Wire | Travels::Signal | Travels::Never),
    }
}

/// What carriers ask on a kind of way. Where nobody has ever driven on one, the board has
/// nothing to say, and it is reckoned from horse, hand and fuel: otherwise the first
/// railway could never look worth laying.
pub fn rate(look: &Look, town: TownId, id: WayKindId) -> Option<Rate> {
    // A kilometre dearer than any porter's is the board's way of saying that nobody drives
    // there. Here a rate without hours carries no travellers, and one without a price for a
    // tonne no loads; whoever walks pays with time alone.
    let real = |x: f64| x < 1.0e5;
    // And where nobody has coal at any price no engine goes, whatever a carrier would ask who had some. On such a guess railways were laid in countries without a pit.
    let kind = look.facts.way_kinds.get(id)?;
    if !kind.carriers.iter().any(|c| prices::knows(look, town, &c.knows) && has_fuel(look, town, c)) { return None; }
    if let Some(r) = look.board.rates.by_kind.get(id) {
        let (loads, people) = (r.tonne_km > 0.0 && real(r.tonne_km), r.hours_km > 0.0 && real(r.person_km));
        if loads || people {
            return Some(Rate { tonne_km: if loads { r.tonne_km } else { 0.0 }, person_km: if people { r.person_km } else { 0.0 }, hours_km: if people { r.hours_km } else { 0.0 }, ..*r });
        }
    }
    let mut best = Rate::default();
    let labour = prices::common(look, town).map_or(0.0, |c| c.1);
    for (i, c) in kind.carriers.iter().enumerate() {
        if !prices::knows(look, town, &c.knows) || !cost::may_spare(look, town, &c.spares) { continue; }
        let Some(km) = a_km(look, town, c) else { continue };
        let longer = if kind.medium == Medium::Road { cost::slower_among(look.givens, c.km_an_hour) } else { 0.0 };
        let slower = c.crew.iter().map(|(t, n)| n * prices::wage(look, town, *t)).sum::<f64>() * longer;
        if c.carries_t > 0.0 {
            let tonne = km / c.carries_t;
            if best.tonne_km <= 0.0 || tonne < best.tonne_km {
                best.carrier = i as u8;
                best.tonne_km = tonne;
                best.tonne_m_up = tonne / 1000.0 * c.climb;
                best.tonne_load = c.load_hours_t * labour;
                best.tonne_among = slower / c.carries_t;
                best.hours_load = c.load_hours_t / c.carries_t.max(1.0);
            }
        }
        if c.seats > 0.0 {
            let hour = cost::travel_hour(look, labour);
            let on_foot = c.vehicle.is_none();
            let new = Rate { person_km: km / c.seats, hours_km: 1.0 / c.km_an_hour.max(0.5), weary: if on_foot { cost::weary(look.givens) } else { 1.0 }, hours_among: longer, person_among: slower / c.seats, ..best };
            if best.hours_km <= 0.0 || new.person(hour) < best.person(hour) {
                best = new;
            }
        }
    }
    (best.tonne_km > 0.0 || best.hours_km > 0.0).then_some(best)
}

/// Is what it burns to be had here, at whatever price? A horse eats one thing or another.
pub(crate) fn has_fuel(look: &Look, town: TownId, c: &Carrier) -> bool { c.burns.iter().filter(|(g, _)| look.facts.goods[*g].burns.is_some()).all(|(g, _)| prices::good(look, town, *g).is_some()) }

/// A kilometre of one carrier: crew, fuel or feed, and the vehicle's share.
pub(crate) fn a_km(look: &Look, town: TownId, c: &Carrier) -> Option<f64> {
    let crew: f64 = c.crew.iter().map(|(t, n)| n * prices::wage(look, town, *t)).sum::<f64>() / c.km_an_hour.max(0.5);
    let mut all = crew;
    for (g, n) in &c.burns { all += prices::good(look, town, *g).or(look.facts.is_kit(*g).then_some(0.0))? * n; }
    if let Some(v) = c.vehicle {
        // It wears by the kilometre, and waits for its price while it stands.
        let price = prices::good(look, town, v)?;
        let a_year = (c.km_an_hour * c.hours_a_day * 300.0).max(1.0);
        all += price / c.life_km.max(1.0) + price * 0.5 * look.given(&cost::WAITING) / a_year;
    }
    Some(all)
}

/// Pounds for a tonne and for a traveller with their time, on so much of a kind of way.
pub fn over(rate: &Rate, km: f64, climb_m: f64, hour: f64) -> [f64; 2] {
    let tonne = if rate.tonne_km > 0.0 { rate.tonne_km * km + rate.tonne_m_up * climb_m } else { f64::INFINITY };
    let person = if rate.hours_km > 0.0 { rate.person(hour) * km } else { f64::INFINITY };
    [tonne, person]
}

/// What an hour of a traveller's time is worth here.
pub fn travellers_hour(look: &Look, town: TownId) -> f64 {
    cost::travel_hour(look, prices::common(look, town).map_or(0.0, |c| c.1))
}

/// How closely one looks whether houses stand beside a road, and how far from the middle of their street.
const LOOKS_M: f64 = 25.0;
const BESIDE_M: f64 = 15.0;

/// Between which of its metres a road runs among houses. A road behind a fence never does, nor does
/// anything that is no road.
pub fn among_houses(look: &Look, l: &ways::Link) -> Vec<[f32; 2]> {
    if !look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road && !is_fenced(k)) { return Vec::new(); }
    houses_along(look, &l.line, l.length_m)
}

/// The same for a course on which somebody means to lay one.
pub(crate) fn houses_along(look: &Look, course: &Line, length_m: f64) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let streets: Vec<(Bounds, &land::Street, f64)> = look
        .land
        .streets_in(&course.bounds().grown(BESIDE_M * 2.0), look.day)
        .into_iter()
        .map(|s| &look.land.streets[s])
        .filter(|s| s.houses.iter().any(|h| h.count > 0))
        .map(|s| { let aside = s.half_m as f64 + BESIDE_M; (s.line.bounds().grown(aside), s, aside) })
        .collect();
    if streets.is_empty() { return out; }
    let n = (length_m / LOOKS_M).ceil().max(1.0) as usize;
    let step = length_m / n as f64;
    for i in 0..n {
        let Some((at, _)) = course.at((i as f64 + 0.5) * step) else { continue };
        if !streets.iter().any(|(b, s, aside)| b.holds(at) && s.line.nearest(at).is_some_and(|x| x.2 <= *aside)) { continue; }
        let (from, to) = ((i as f64 * step) as f32, ((i + 1) as f64 * step) as f32);
        // A gap between two houses is no open country.
        match out.last_mut() { Some(last) if from - last[1] < 3.0 * LOOKS_M as f32 => last[1] = to, _ => out.push([from, to]) }
    }
    out
}
