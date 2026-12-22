//! The ground itself: buying it for a street, letting it to works, agreeing leases afresh
//! when they run out, and what a piece of land asks itself once a year: is this still my
//! market, would a market pay here, should I be cut in two?

use crate::Towns;
use crate::given::*;
use crate::memory::*;
use crate::place::{self, Cause};
use crate::streets::{self, Deed};
use crate::today::{self, Today};
use base::*;
use board::{LivesOn, Look, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};
use land::{GroundAct, Land, SiteUse, Use};
use market::Ask;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use ways::Reaching;

// ---------------------------------------------------------------- buying

/// Whose ground is taken first: what nobody has, what lies idle, grass, ploughland, wood.
/// What is street, yard, way or water already is let alone.
fn rank(what: Use, holder: Party) -> Option<u8> {
    match what {
        Use::Wild if holder == Party::Nobody => Some(0),
        Use::Idle => Some(1),
        Use::Wild => Some(2),
        Use::Pasture | Use::Common | Use::Meadow => Some(3),
        Use::Plough => Some(4),
        Use::Planted | Use::Wood | Use::Orchard => Some(5),
        Use::Town | Use::Site | Use::Way | Use::Water => None,
    }
}

/// Turns ground into town ground for somebody. With a purse and a price they pay whoever
/// had it.
pub(crate) fn take(look: &Look, tray: &mut Tray, ground: &[(TractId, i64)], to: Party, pays: Option<(PurseId, f64)>) {
    for (tract, m2) in ground {
        let t = &look.land.tracts[*tract];
        if !t.into.is_empty() {
            // Cut since somebody walked over it: each child gives its part.
            let parts = share_out(*m2, &t.into.iter().map(|c| look.land.tracts[*c].area_m2 as f64).collect::<Vec<_>>());
            let parts: Vec<(TractId, i64)> = t.into.iter().copied().zip(parts).collect();
            take(look, tray, &parts, to, pays);
            continue;
        }
        let mut held: Vec<_> = t.held.iter().filter_map(|h| rank(h.what, h.holder).map(|r| (r, h.what, h.holder, h.m2))).collect();
        held.sort_unstable();
        let mut left = *m2;
        for (_, what, holder, there) in held {
            if left <= 0 { break; }
            let n = left.min(there);
            left -= n;
            tray.ground(to, NO_ANSWER, GroundAct::Turn { tract: *tract, from: (what, holder), to: (Use::Town, to), m2: n });
            if let Some((purse, price_m2)) = pays { pay(look, tray, to, purse, holder, n as f64 * price_m2); }
        }
    }
}

/// Whoever holds the land lays it out in plots: it stays theirs, and is a field no more.
/// What nobody held is the town's.
pub(crate) fn lay_open(look: &Look, tray: &mut Tray, ground: &[(TractId, i64)], town: TownId) {
    for (tract, m2) in ground {
        let mut held: Vec<_> = look.land.tracts[*tract].held.iter().filter_map(|h| rank(h.what, h.holder).map(|r| (r, h.what, h.holder, h.m2))).collect();
        held.sort_unstable();
        let mut left = *m2;
        for (_, what, holder, there) in held {
            if left <= 0 { break; }
            let n = left.min(there);
            left -= n;
            let to = if holder == Party::Nobody { Party::Council(town) } else { holder };
            tray.ground(to, NO_ANSWER, GroundAct::Turn { tract: *tract, from: (what, holder), to: (Use::Town, to), m2: n });
        }
    }
}

/// Pays for ground. Nobody is paid for what nobody had.
pub(crate) fn pay(look: &Look, tray: &mut Tray, who: Party, from: PurseId, to: Party, pounds: f64) {
    if to == who || to == Party::Nobody { return; }
    let coin = Coin::from_f64(pounds);
    let Some(purse) = look.books.purses_of(to).into_iter().find(|p| !look.books.purse(*p).closed) else { return };
    if !coin.is_some() || purse == from { return; }
    let ware = look.facts.ware(facts::Ware::Ground(facts::GroundKind::Town));
    tray.book(who, NO_ANSWER, BookAct::Pay { from, to: purse, most: coin, why: Why::Bought(ware) });
}

// ---------------------------------------------------------------- letting

/// Offers ground on the market: for works, level land from the edge outward; for whoever
/// wants to be in town, what lies idle or open further in. Each piece at what a house there
/// would pay for it, so a works in the middle has to pay as much as the families it stands
/// in the way of, and one by the last lane little more than the farmer.
pub(crate) fn offer(me: &Towns, look: &Look, id: TownId, works: bool, ware: WareId, tray: &mut Tray) {
    let t = &me.towns[id];
    let mut purses: BTreeMap<Party, Option<PurseId>> = BTreeMap::new();
    let level = look.given(&EVEN_SLOPE);
    for (tract, saves) in &t.offers {
        let Some(l) = look.land.tracts.get(*tract).filter(|l| l.into.is_empty()) else { continue };
        if works && l.slope as f64 > level * 1.5 { continue; }
        let worth = t.curve.ground(*saves as f64);
        let field = look.board.tracts.get(*tract).map_or(0.0, |x| x.rent.max(0.0) as f64 / 10_000.0);
        for h in &l.held {
            if h.holder == Party::Nobody || rank(h.what, h.holder).is_none() || h.m2 < 200 { continue; }
            // Idle ground earns nothing while it waits, and its owner takes what a field
            // would pay. That is why it is built on first.
            let least = if h.what == Use::Idle { field.max(t.curve.edge()) } else { field.max(worth) };
            let purse = *purses.entry(h.holder).or_insert_with(|| today::purse_in(look, h.holder, id));
            let Some(purse) = purse else { continue };
            let least = Price::from_f64(least).max(Price(1));
            tray.ask(id, ware, Ask { who: h.holder, purse, store: None, amount: Amount::from_f64(h.m2 as f64), least, what: Some(Leased::Farm { tract: *tract, m2: h.m2 }) });
        }
    }
}

/// The ground under works. Whoever builds one pays those who held the plot, and that is a
/// lease for so many years paid in one sum. When it has run out the ground falls to those
/// who live from property in the town, and they let it again for as long, at what it has
/// become worth. Whoever cannot earn that where they stand has to go: that is how works
/// leave the middle of a town that has grown round them.
///
/// Pits and mines lie where the ore lies and pay for it by the tonne.
pub(crate) fn leases(me: &Towns, look: &Look, today: &Today, id: TownId, tray: &mut Tray) {
    const NOTICE_DAYS: i32 = 100;
    let t = &me.towns[id];
    let winds = look.given(&WINDS);
    let term = (look.given(&LEASE_YEARS) * 365.0) as i32;
    let landlords: Vec<(Party, f64)> = today
        .groups_of(id)
        .map(|g| (g, &look.board.groups[g]))
        .filter(|(_, l)| l.lives_on == LivesOn::Property)
        .map(|(g, l)| (Party::Group(g), (l.women + l.men) as f64))
        .collect();
    let weights: Vec<f64> = landlords.iter().map(|l| l.1).collect();
    for w in today.sited_in(id) {
        let Some((sid, s)) = look.board.works.get(w.works).and_then(|l| l.site).and_then(|s| Some((s, look.land.sites.get(s)?))) else { continue };
        if s.what != SiteUse::Works || matches!(s.holder, Party::Nobody | Party::Hand) { continue; }
        let m2: i64 = s.on.iter().map(|o| o.1).sum();
        let a_month = Coin::from_f64(t.ground_at(s.gate, winds).max(t.curve.edge()) * m2 as f64 / 12.0);
        if !a_month.is_some() { continue; }
        let terms = Terms::Lease { what: Leased::Site(sid), a_month };
        let old = look.books.owes(s.holder).into_iter().find(|d| {
            let d = look.books.deal(*d);
            d.ended.is_none() && matches!(d.terms, Terms::Lease { what: Leased::Site(x), .. } if x == sid)
        });
        if let Some(d) = old {
            let deal = look.books.deal(d);
            if deal.until.is_some_and(|u| u - look.day <= NOTICE_DAYS) {
                tray.book(deal.to, NO_ANSWER, BookAct::Alter { deal: d, terms, until: Some(look.day + term) });
            }
            continue;
        }
        // Those that were there on the first day began their leases in many different years.
        let luck = look.chance.who(s.key);
        let first = if s.since <= me.began + 60 { (term as f64 * luck.why("how long the old lease still runs").unit()) as i32 } else { term };
        if look.day - s.since < first { continue; }
        let to = luck.why("whose ground it is").pick(&weights).map_or(Party::Farms(id), |i| landlords[i].0);
        let (Some(from_purse), Some(to_purse)) = (today::purse_in(look, s.holder, id), today::purse_in(look, to, id)) else { continue };
        let deal = Deal {
            key: s.key.and(look.day.0 as i64 as u64),
            from: s.holder,
            from_purse,
            to,
            to_purse,
            terms,
            since: look.day,
            until: Some(look.day + term),
            every: 91,
            behind: Coin::NONE,
            missed: 0,
            ended: None,
        };
        tray.book(to, NO_ANSWER, BookAct::Agree(deal));
    }
}

// ---------------------------------------------------------------- a tract's own day

/// What a piece of land would have done.
pub(crate) enum TractWish {
    Moves { tract: TractId, from: Option<TownId>, to: TownId },
    /// Its farmer has gone to another market already.
    Follows { tract: TractId, to: TownId },
    Founds { tract: TractId },
    Lane(Box<Deed>),
}

/// The two nearest markets of a tract. One cut since the last sweep goes by its parent.
pub(crate) fn reach(look: &Look, tract: TractId) -> Option<Reaching> {
    let mut id = tract;
    loop {
        if let Some(r) = look.board.reach.get(id) { return Some(*r); }
        id = look.land.tracts.get(id)?.from?;
    }
}

pub(crate) fn turn(me: &Towns, look: &Look, today: &Today, tract: TractId) -> Option<TractWish> {
    if look.land.tracts[tract].is_water() { return None; }
    let now = me.sells.get(tract).copied().flatten();
    match look.board.tracts.get(tract).and_then(|l| l.market).filter(|m| me.towns.get(*m).is_some_and(|t| t.stands())) {
        // Land that came to a town founded this week is still on the board with the old one.
        Some(to) if now != Some(to) && now.and_then(|t| me.towns.get(t)).is_none_or(|t| look.day - t.founded > 10) => return Some(TractWish::Follows { tract, to }),
        Some(_) => {}
        None => if let Some((from, to)) = better_market(me, look, today, tract) { return Some(TractWish::Moves { tract, from, to }); },
    }
    if might_found(me, look, today, tract) { return Some(TractWish::Founds { tract }); }
    let town = me.sells.get(tract).copied().flatten()?;
    streets::farm_lane(me, look, today, tract, town).map(|d| TractWish::Lane(Box::new(d)))
}

/// Where does this land sell? Whoever farms it decides that for himself, by everything he
/// sells and the road to each market, and `fields` tells it to everybody; here it is only
/// followed. Land that nobody farms, with a pit on it, a wood or nothing, goes with the
/// market that is nearest by what it costs to bring a tonne there. It changes when a new road
/// makes that differ by more than a carter troubles about.
fn better_market(me: &Towns, look: &Look, today: &Today, tract: TractId) -> Option<(Option<TownId>, TownId)> {
    let now = me.sells.get(tract).copied().flatten().filter(|t| me.towns.get(*t).is_some_and(|t| t.stands()));
    let r = reach(look, tract)?;
    let open = |x: Option<(TownId, f32)>| x.filter(|x| me.towns.get(x.0).is_some_and(|t| t.stands()));
    let two: Vec<(TownId, f64)> = [open(r.near), open(r.next)].into_iter().flatten().map(|x| (x.0, x.1 as f64)).collect();
    let (to, cost) = *two.first()?;
    match now {
        Some(t) if t == to => None,
        Some(t) => {
            // Where the market of today is neither of the two nearest, it is further still.
            let way = two.iter().find(|x| x.0 == t).or(two.last()).map_or(cost, |x| x.1);
            let hour = today.hour(look, t)?;
            let further = !two.iter().any(|x| x.0 == t);
            (further || way - cost > hour * look.given(&CHANGES_FOR_HOURS)).then_some((Some(t), to))
        }
        None => {
            // Land without a market gets one when something from it would pay its way there,
            // or when somebody already uses it.
            let used = look.land.tracts[tract].held.iter().any(|h| !matches!(h.what, Use::Wild | Use::Water));
            (used || dearest_crop(look, to) > cost).then_some((None, to))
        }
    }
}

fn price(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let s = today::seen(look, town, look.facts.ware(facts::Ware::Good(good)));
    s.slow.or(s.last).map(|p| p.to_f64())
}

/// Pounds a tonne of the dearest crop sold in a town.
fn dearest_crop(look: &Look, town: TownId) -> f64 {
    look.facts
        .crops
        .iter()
        .filter_map(|(_, c)| c.gives.first())
        .filter_map(|(g, _)| Some(price(look, town, *g)? / look.facts.goods[*g].weight_t.max(1e-6)))
        .fold(0.0, f64::max)
}

// ---------------------------------------------------------------- founding

/// What it costs a head in the country to be a kilometre further from the market, and what
/// it costs whatever the way: pounds a year.
#[derive(Clone, Copy)]
pub(crate) struct Carting { pub a_km: f64, pub walk_km: f64, pub cart_km: f64, pub load: f64, pub tonnes: f64 }

pub(crate) fn carting(look: &Look, hour: f64) -> Carting {
    let g = look.givens;
    let walk_km = 2.0 * g.get(&MARKET_TRIPS) / g.get(&WALKS_KMH) * g.get(&HOUR_WORTH) * hour;
    let rates = &look.board.rates;
    // The road that carts wear for themselves: that is what a new market will have.
    let worn = look
        .facts
        .way_kinds
        .iter()
        .filter(|(_, k)| k.worn && k.medium == facts::Medium::Road)
        .filter_map(|(id, _)| rates.by_kind.get(id))
        .filter(|r| r.tonne_km > 0.0)
        .min_by(|a, b| a.tonne_km.total_cmp(&b.tonne_km));
    let (cart_km, load) = worn.map_or((g.get(&CART_HOURS) * hour, 0.0), |r| (r.tonne_km, 2.0 * r.tonne_load));
    let tonnes = g.get(&TONNES_A_HEAD);
    Carting { a_km: walk_km + tonnes * cart_km, walk_km, cart_km, load, tonnes }
}

/// People who live from a tract: farm hands and the hands of any works on it, with those
/// they feed.
fn heads_on(look: &Look, today: &Today, tract: TractId) -> f64 {
    let farm = look.board.tracts.get(tract).map_or(0.0, |t| t.hands as f64);
    let works: f64 = today.sited.iter().filter(|s| s.tract == tract).map(|s| s.hands as f64).sum();
    (farm + works) * look.given(&HEADS_A_HAND)
}

/// Is it worth looking about? A guess from the land right here, before anybody measures.
fn might_found(me: &Towns, look: &Look, today: &Today, tract: TractId) -> bool {
    let Some(town) = me.sells.get(tract).copied().flatten() else { return false };
    let Some(hour) = today.hour(look, town) else { return false };
    let t = &look.land.tracts[tract];
    let (mut heads, mut m2) = (0.0, 0.0);
    for id in std::iter::once(tract).chain(t.beside.iter().map(|b| b.tract)) {
        let Some(o) = look.land.tracts.get(id).filter(|o| o.into.is_empty()) else { continue };
        heads += look.board.tracts.get(id).map_or(0.0, |x| x.hands as f64) * look.given(&HEADS_A_HAND);
        m2 += o.area_m2 as f64;
    }
    let hands_by: f64 = today.sited.iter().filter(|s| s.gate.far(t.middle) < 2000.0).map(|s| s.hands as f64).sum();
    if heads <= 0.0 && hands_by <= 0.0 { return false; }
    let far = look.given(&FAR_KM);
    let Some(r) = reach(look, tract) else { return false };
    let km = if r.near.is_some() { (r.km as f64).min(far) } else { far };
    let c = carting(look, hour);
    // All land nearer to here than to the old market, as if it were like this.
    let half = km / 2.0;
    let guess = heads / (m2 / 1.0e6).max(0.01) * maths::PI * half * half * (km / 2.0) * c.a_km;
    // The people of a works or a pit close by would have it at their door.
    let works = hands_by * look.given(&HEADS_A_HAND) * km * c.a_km;
    guess + works > market_keep(look, hour) * 0.5
}

pub(crate) fn market_keep(look: &Look, hour: f64) -> f64 { look.given(&MARKET_HANDS) * look.given(&cost::YEAR_HOURS) * hour }

/// A place where a market would pay: the spot, the reason, and the land that would come to
/// it at once.
pub(crate) struct Site { pub at: Spot, pub cause: Cause, pub comes: Vec<TractId> }

/// Walks outward from a tract over all land that has it nearer here than to where it goes
/// now. Gives what the people on it would save in a year, the land itself, and how far the
/// market of today is.
pub(crate) fn draws(me: &Towns, look: &Look, today: &Today, tract: TractId, hour: f64) -> (f64, Vec<TractId>, f64) {
    let land = look.land;
    let c = carting(look, hour);
    let (winds, far) = (look.given(&WINDS), look.given(&FAR_KM));
    let middle = land.tracts[tract].middle;
    let to_here = |at: Spot| at.far(middle) / 1000.0 * winds;
    let pounds = |km: f64| c.walk_km * km + c.tonnes * (c.load + c.cart_km * km);
    // Towns so young that the last sweep over the land did not know them.
    let young: Vec<Spot> = me.towns.iter().filter(|(_, t)| t.stands() && look.day - t.founded < 2 * 365).map(|(_, t)| t.at).collect();
    let now = |id: TractId, at: Spot| -> (f64, f64) {
        // Nobody has measured the ways here yet, as on the first morning of an old country:
        // then nobody knows that it lies far from its market either.
        let Some(r) = reach(look, id) else { return (0.0, 0.0) };
        let (mut km, mut cost) = match r.near.map(|n| (r.km as f64, n.1 as f64)) {
            Some((km, a_tonne)) if km < far => (km, c.walk_km * km + c.tonnes * a_tonne),
            _ => (far, pounds(far)),
        };
        // Carts would wear themselves a road to the new market, and that is what it is reckoned
        // with. They would wear one to the old market just as well: whoever has only open ground
        // to go over now lacks a road and not a town.
        let old = [r.near.map(|n| n.0), r.next.map(|n| n.0), me.sells.get(id).copied().flatten()];
        let old = old.into_iter().flatten().filter_map(|t| me.towns.get(t)).filter(|t| t.stands()).map(|t| t.at);
        for y in old.chain(young.iter().copied()) {
            let k = y.far(at) / 1000.0 * winds;
            if pounds(k) < cost { (km, cost) = (k, pounds(k)); }
        }
        (km, cost)
    };
    let mut saved = 0.0;
    let mut comes: Vec<TractId> = Vec::new();
    let mut met: BTreeSet<TractId> = BTreeSet::from([tract]);
    let mut queue = VecDeque::from([tract]);
    while let Some(id) = queue.pop_front() {
        let t = &land.tracts[id];
        let gain = now(id, t.middle).1 - pounds(to_here(t.middle));
        if gain <= 0.0 { continue; }
        saved += gain * heads_on(look, today, id);
        comes.push(id);
        for b in &t.beside {
            let Some(o) = land.tracts.get(b.tract) else { continue };
            if o.into.is_empty() && !o.is_water() && met.insert(b.tract) { queue.push_back(b.tract); }
        }
    }
    (saved, comes, now(tract, middle).0)
}

/// Nobody founds a town again so near to where the player has ended one (treaty 43).
pub(crate) const SHUT_M: f64 = 3000.0;

/// Would a market here be worth its keep to those it saves the way? If so, the best place
/// for it within an hour's walk.
pub(crate) fn weigh(me: &Towns, look: &Look, today: &Today, tract: TractId) -> Option<Site> {
    let land = look.land;
    let town = me.sells.get(tract).copied().flatten()?;
    let hour = today.hour(look, town)?;
    let (saved, comes, next_km) = draws(me, look, today, tract, hour);
    if saved < market_keep(look, hour) { return None; }
    let middle = land.tracts[tract].middle;

    // The best place among those near by. A works with many hands is a reason by itself.
    let offers = place::offers(land, look.facts);
    let g = look.givens;
    const NEAR_M: f64 = 3500.0;
    let mut best: Option<(f64, TractId, Cause)> = None;
    for id in comes.iter().filter(|id| land.tracts[**id].middle.far(middle) < NEAR_M) {
        let t = &land.tracts[*id];
        if me.shut.iter().any(|s| s.far(t.middle) < SHUT_M) { continue; }
        let mut p = offers.get(id).copied().unwrap_or_default();
        if t.by_sea { p.harbour = place::harbour(land, t.middle); }
        let works = today.sited.iter().filter(|s| s.tract == *id).max_by(|a, b| a.hands.total_cmp(&b.hands).then(b.works.cmp(&a.works)));
        let hands = works.map_or(0.0, |w| w.hands as f64 / g.get(&MARKET_HANDS));
        let (cause, _) = p.best(g).unwrap_or((Cause::Far(0.0), 0.0));
        let cause = works.filter(|_| hands >= 1.0).map_or(cause, |w| Cause::Works(w.works));
        let level = maths::ease(0.05, 0.25, t.slope as f64);
        let worth = 1.0 + p.pull(g) + hands.min(3.0) * 0.3 - level - t.middle.far(middle) / 10_000.0;
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, *id, cause)); }
    }
    let (_, at, cause) = best?;
    let cause = match cause {
        Cause::Far(_) => Cause::Far((next_km / look.given(&WINDS)) as f32),
        other => other,
    };
    Some(Site { at: place::stand(land, at, cause), cause, comes })
}

/// The lanes of a tract, with their houses, for when it comes under another town.
pub(crate) fn lanes_on(me: &Towns, land: &Land, day: Day, tract: TractId) -> Vec<StreetId> {
    let t = &land.tracts[tract];
    land.streets_in(&t.edge.bounds(), day)
        .into_iter()
        .filter(|s| me.streets.get(*s).and_then(|a| a.as_ref()).is_some_and(|a| a.country))
        .filter(|s| {
            let line = &land.streets[*s].line;
            line.at(line.length_m() / 2.0).is_some_and(|m| t.edge.holds(m.0))
        })
        .collect()
}
