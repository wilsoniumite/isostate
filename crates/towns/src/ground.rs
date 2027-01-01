//! The ground itself: buying it for a street, letting it to works, agreeing leases afresh
//! when they run out; what a piece of land asks itself once a year: is this still my market,
//! should I be cut in two? And the one sum by which a market is founded, kept and ended.

use crate::Towns;
use crate::given::*;
use crate::carting::{self, Work};
use crate::markets;
use crate::memory::*;
use crate::today::{self, Today};
use base::*;
use board::{LivesOn, Look, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};
use land::{GroundAct, Land, SiteUse, Use};
use market::Ask;
use std::collections::BTreeMap;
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

/// What has been asked for of each holding this evening. The land shows it tomorrow, so whoever takes ground for many
/// streets of one tract keeps count. When each street looked at the land alone, all of them asked for the same pasture, the
/// land refused what was not there any more, and the middle of a city of 1990 stayed a field of corn.
pub(crate) type Taken = BTreeMap<(TractId, Use, Party), i64>;

/// Turns ground into town ground for somebody.
pub(crate) fn take(look: &Look, tray: &mut Tray, ground: &[(TractId, i64)], to: Party, taken: &mut Taken) {
    for (tract, m2) in ground {
        let t = &look.land.tracts[*tract];
        if !t.into.is_empty() {
            // Cut since somebody walked over it: each child gives its part.
            let parts = share_out(*m2, &t.into.iter().map(|c| look.land.tracts[*c].area_m2 as f64).collect::<Vec<_>>());
            let parts: Vec<(TractId, i64)> = t.into.iter().copied().zip(parts).collect();
            take(look, tray, &parts, to, taken);
            continue;
        }
        let mut held: Vec<_> = t.held.iter().filter_map(|h| rank(h.what, h.holder).map(|r| (r, h.what, h.holder, h.m2))).collect();
        held.sort_unstable();
        let mut left = *m2;
        for (_, what, holder, there) in held {
            if left <= 0 { break; }
            let asked = taken.entry((*tract, what, holder)).or_default();
            let n = left.min(there - *asked);
            if n <= 0 { continue; }
            left -= n;
            *asked += n;
            tray.ground(to, NO_ANSWER, GroundAct::Turn { tract: *tract, from: (what, holder), to: (Use::Town, to), m2: n });
        }
    }
}

/// A field becomes a street. Whoever holds it lays it out in plots, sells so many square metres of them to whoever builds first, and keeps the others until somebody asks for
/// one: they are his and a field no more, so that others can build there who could never buy a whole field. What nobody held is the town's.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lay_out(look: &Look, tray: &mut Tray, ground: &[(TractId, i64)], town: TownId, who: Party, purse: PurseId, price_m2: f64, plots_m2: i64) {
    let sold = share_out(plots_m2.min(ground.iter().map(|g| g.1).sum()), &ground.iter().map(|g| g.1 as f64).collect::<Vec<_>>());
    for ((tract, m2), sold) in ground.iter().zip(sold) {
        let t = &look.land.tracts[*tract];
        if !t.into.is_empty() {
            // Cut since somebody walked over it: each child gives its part.
            let parts = share_out(*m2, &t.into.iter().map(|c| look.land.tracts[*c].area_m2 as f64).collect::<Vec<_>>());
            let parts: Vec<(TractId, i64)> = t.into.iter().copied().zip(parts).collect();
            lay_out(look, tray, &parts, town, who, purse, price_m2, sold);
            continue;
        }
        let mut held: Vec<_> = t.held.iter().filter_map(|h| rank(h.what, h.holder).map(|r| (r, h.what, h.holder, h.m2))).collect();
        held.sort_unstable();
        let (mut left, mut sells) = (*m2, sold);
        for (_, what, holder, there) in held {
            if left <= 0 { break; }
            let n = left.min(there);
            let his = n.min(sells);
            (left, sells) = (left - n, sells - his);
            let keeps = if holder == Party::Nobody { Party::Council(town) } else { holder };
            for (to, m2) in [(who, his), (keeps, n - his)] { if m2 > 0 { tray.ground(to, NO_ANSWER, GroundAct::Turn { tract: *tract, from: (what, holder), to: (Use::Town, to), m2 }); } }
            pay(look, tray, who, purse, holder, his as f64 * price_m2);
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
        let field = look.board.tracts.get(*tract).map_or(0.0, |x| x.rent.at_least_none().to_f64().0 / 10_000.0);
        for h in &l.held {
            if h.holder == Party::Nobody || rank(h.what, h.holder).is_none() || h.m2 < 200 { continue; }
            // Idle ground earns nothing while it waits, and its owner takes what a field
            // would pay. That is why it is built on first.
            let least = if h.what == Use::Idle { field.max(t.curve.edge()) } else { field.max(worth) };
            let purse = *purses.entry(h.holder).or_insert_with(|| today::purse_in(look, h.holder, id));
            let Some(purse) = purse else { continue };
            let least = Price::from_f64(least).max(Price(1));
            tray.ask(id, ware, Ask { who: h.holder, purse, store: None, amount: Amount::from_f64(h.m2 as f64), least, each: None, what: Some(Leased::Farm { tract: *tract, m2: h.m2 }) });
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
    let term = (look.given(&LEASE_YEARS) * rate::YEAR) as i32;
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
        let a_month: ByMonth<Coin> = ByYear::of(t.ground_at(s.gate, winds).max(t.curve.edge()) * m2 as f64).a_month().kept();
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
        // Nobody farms it. What lies among the fields of a village goes with them.
        None => match me.sells_with(tract) {
            Some(to) => if now != Some(to) { return Some(TractWish::Moves { tract, from: now, to }); },
            None => if let Some((from, to)) = better_market(me, look, today, tract) { return Some(TractWish::Moves { tract, from, to }); },
        },
    }
    None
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

// ---------------------------------------------------------------- what a market saves

/// What it costs a head to be so far from its market, in hours of common work a year. By
/// `[farm, works]`, as in `markets::goes`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Carting {
    pub walk_km: [f64; 2],
    pub tonnes: [f64; 2],
    pub cart_km: f64,
    pub load: f64,
    /// Hours that a pound of freight stands for, once somebody has asked one.
    a_pound: Option<f64>,
}

/// What a tonne takes on a road that carts wear for themselves, which is what a new market will
/// have, with the carriers that most people send today. None before anybody knows anything here.
pub(crate) fn carried_today(look: &Look) -> Option<Work> {
    let known = &look.board.known;
    if known.rows() == 0 || look.board.towns.is_empty() { return None; }
    let anybody = |i: IdeaId| (0..known.rows()).any(|t| look.board.knows(TownId::new(t), i));
    let hours = crate::feeds::hours_in(look.facts, &anybody);
    let sent = carting::worn(look.facts).filter_map(|(id, k)| {
        let r = look.board.rates.by_kind.get(id).filter(|r| r.tonne_km > 0.0)?;
        Some((r.tonne_km, carting::of(k.carriers.get(r.carrier as usize)?, &hours, look.givens)?))
    });
    sent.min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}

/// Hours of common work that a pound of freight stands for: what a tonne takes on a worn road beside
/// what carriers ask for it there.
fn a_pound(look: &Look, work: Work) -> Option<f64> {
    let asks = carting::worn(look.facts).filter_map(|(id, _)| look.board.rates.by_kind.get(id)).map(|r| r.tonne_km).filter(|p| *p > 0.0).fold(f64::INFINITY, f64::min);
    asks.is_finite().then(|| work.km / asks)
}

pub(crate) fn carting(me: &Towns, look: &Look) -> Carting {
    let g = look.givens;
    let goes = markets::goes(g);
    let work = me.fares.map_or_else(|| carting::first(look.facts, g), |[km, load]| Work { km, load });
    // Where people have wheels of their own the market may be further off. What these take is paid in the
    // pounds of today, so it is held against an hour of today.
    let common = today::common_trade(look);
    let by_wheel = |t: TownId| {
        let hour = common.map_or(0.0, |c| cost::wage(look, t, c));
        if hour <= 0.0 { return 1.0; }
        cost::about_km(look, t, hour) / (g.get(&cost::HOUR_WALKING) / g.get(&cost::WALKS_KMH) * hour)
    };
    let (sum, heads) = look.board.towns_alive().fold((0.0, 0.0), |(s, n), (t, l)| (s + by_wheel(t) * l.everybody() as f64, n + l.everybody() as f64));
    let eased = if heads > 0.0 { sum / heads } else { 1.0 };
    Carting { walk_km: goes.map(|x| markets::walk_hours_a_km(x, g) * eased), tonnes: goes.map(|x| x.tonnes), cart_km: work.km, load: work.load, a_pound: a_pound(look, work) }
}

impl Towns {
    /// A market is begun for generations. When most people begin to send another carrier, what
    /// carting takes moves there over some years, as it is remembered and not as it is today.
    /// Looked at once a month.
    pub(crate) fn note_fares(&mut self, look: &Look) {
        const YEARS: f64 = 3.0;
        const EVERY: i32 = 30;
        if self.fares.is_some() && look.day.0.rem_euclid(EVERY) != 0 { return; }
        let first = || carting::first(look.facts, look.givens);
        let Some(now) = carried_today(look) else { return };
        // In a country that begins in a later year people have gone by the carriers of that year for long.
        let mean = self.fares.get_or_insert_with(|| { let w = if look.day.year() <= calendar::FIRST_YEAR { first() } else { now }; [w.km, w.load] });
        for (m, n) in mean.iter_mut().zip([now.km, now.load]) { *m += (n - *m) * EVERY as f64 / (YEARS * rate::YEAR); }
    }
}

impl Carting {
    /// Hours a year for a head of one kind, at so many kilometres by road, if a tonne costs
    /// `a_tonne` on the ways that are there. Never more than on a track that carts have worn:
    /// where many go to one market they soon have one, and a market that is wished for is not
    /// to look better than one that stands only because its track is thought of already.
    pub fn a_head(&self, kind: usize, km: f64, a_tonne: Option<f64>) -> f64 {
        let worn = self.load + self.cart_km * km;
        self.walk_km[kind] * km + self.tonnes[kind] * a_tonne.map_or(worn, |a| a.min(worn))
    }
    /// The same for some of each kind.
    pub fn of(&self, heads: [f64; 2], km: f64, a_tonne: Option<f64>) -> f64 { heads[0] * self.a_head(0, km, a_tonne) + heads[1] * self.a_head(1, km, a_tonne) }
}

/// The way from a tract to whichever market of `these` is least trouble to get to: how many
/// kilometres, and hours of common work for a tonne if it goes by ways that are there. None
/// where there is none within reach.
///
/// People go along the roads there are or straight across, by the lanes that every village
/// has and nobody writes down, whichever is less. Only so is a market that stands measured
/// like one that is wished for.
pub(crate) fn way_to(me: &Towns, look: &Look, c: &Carting, tract: TractId, these: impl Fn(TownId) -> bool) -> Option<(f64, Option<f64>)> {
    let far = look.given(&FAR_KM);
    let by_ways = reach(look, tract).zip(c.a_pound).into_iter().flat_map(|(r, a_pound)| {
        [(r.near, r.km), (r.next, r.next_km)].into_iter().filter_map(move |(town, km)| town.map(|t| (t.0, km as f64, Some(t.1 as f64 * a_pound))))
    });
    let mut own = tract;
    while own.index() >= me.walks.len() { own = look.land.tracts.get(own)?.from?; }
    let across = me.walks[own.index()].into_iter().flatten().map(|(t, km)| (t, km as f64, None));
    by_ways
        .chain(across)
        .filter(|(t, km, _)| *km < far && these(*t) && me.towns.get(*t).is_some_and(|t| t.stands()))
        .min_by(|a, b| c.a_head(0, a.1, a.2).total_cmp(&c.a_head(0, b.1, b.2)).then(a.0.cmp(&b.0)))
        .map(|(_, km, a_tonne)| (km, a_tonne))
}

impl Towns {
    /// Which markets lie nearest over the ground. Looked up afresh whenever one begins or ends.
    pub(crate) fn walk_about(&mut self, land: &Land) {
        let markets: Vec<(TownId, TractId)> = self.towns.iter().filter(|(_, t)| t.stands()).filter_map(|(id, t)| Some((id, land.tract_at(t.at)?))).collect();
        self.walks = markets::walks(land, &markets);
    }
}

/// What a market at one place would do for the country round it.
pub(crate) struct Draws {
    /// Hours a year that everybody would save who has it nearer than the one they go to.
    pub saved: f64,
    /// The land they live on.
    pub comes: Vec<TractId>,
    /// People who would have it at their door.
    pub at_the_door: f64,
    /// Kilometres by road to the market of today; `FAR_KM` where there is none within reach.
    pub next_km: f64,
}

/// Walks outward from a tract over all land that has it nearer here than to where it goes
/// now. Both are kilometres by road: those to a market that is only wished for are walked
/// over the ground, or on any broken coast it would look better than all that stand.
pub(crate) fn draws(me: &Towns, look: &Look, today: &Today, tract: TractId) -> Draws {
    let land = look.land;
    let c = carting(me, look);
    let (far, door_m) = (look.given(&FAR_KM), look.given(&AT_THE_DOOR_KM) * 1000.0);
    let middle = land.tracts[tract].middle;
    let now = |id: TractId| way_to(me, look, &c, id, |_| true).unwrap_or((far, None));
    let mut out = Draws { saved: 0.0, comes: Vec::new(), at_the_door: 0.0, next_km: now(tract).0 };
    markets::walk_out(land, tract, far, |id, here| {
        let at = land.tracts[id].middle;
        let (km, a_tonne) = now(id);
        if c.a_head(0, here, None) >= c.a_head(0, km, a_tonne) { return false; }
        let heads = today.live.get(id).map_or([0.0; 2], |h| h.map(|x| x as f64));
        out.saved += c.of(heads, km, a_tonne) - c.of(heads, here, None);
        if at.far(middle) <= door_m { out.at_the_door += heads[0] + heads[1]; }
        out.comes.push(id);
        true
    });
    out
}

/// Hands of a full market that deals in all the goods known in a town.
pub(crate) fn full_hands(look: &Look, town: TownId) -> f64 {
    let known = |i: IdeaId| if town.index() < look.board.known.rows() { look.board.knows(town, i) } else { look.facts.ideas[i].year <= calendar::FIRST_YEAR };
    markets::full_hands(markets::trades_kept(look.facts, &known), look.givens)
}
