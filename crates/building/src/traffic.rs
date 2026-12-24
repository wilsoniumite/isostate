//! What moves between places, and what more would move if it were cheaper: last year's
//! loads as everybody can read them on the board, and a promoter's guess at the rest.
//!
//! Two causes keep promoters from running away with their own hopes. Loads are worth so
//! much at the door and no more, so trade grows by the price *there* and not by the
//! freight alone: cheap freight doubles the trade in coal and hardly touches that in
//! cloth. And whatever is already being laid between two towns is on the board, so nobody
//! reckons with traffic that another line is about to take.

use crate::{given, prices, roads};
use base::*;
use board::Look;
use facts::{Medium, Travels, Ware};
use serde::{Deserialize, Serialize};
use ways::Rate;

/// Tonnes and pounds a year between two towns, both ways together.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pair { pub a: TownId, pub b: TownId, pub tonnes: f32, pub coin: f32 }

/// Every pair of towns that trades, sorted. Added up afresh once a month.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Traffic {
    pub pairs: Vec<Pair>,
    /// Of these, what could as well go through a pipe.
    pub liquids: Vec<Pair>,
}

impl Traffic {
    pub fn count(look: &Look) -> Traffic {
        Traffic { pairs: Traffic::sum(look, |_| true), liquids: Traffic::sum(look, |t| roads::takes(Medium::Pipe, t)) }
    }

    fn sum(look: &Look, which: impl Fn(Travels) -> bool) -> Vec<Pair> {
        let mut all: Vec<Pair> = look
            .board
            .flows
            .iter()
            .filter(|f| f.from != f.to && which(look.facts.goods[f.good].travels))
            .map(|f| Pair {
                a: f.from.min(f.to),
                b: f.from.max(f.to),
                tonnes: (f.a_month.to_f64() * look.facts.goods[f.good].weight_t * 12.0) as f32,
                coin: (f.coin.to_f64() * 12.0) as f32,
            })
            .collect();
        all.sort_by_key(|p| (p.a, p.b));
        all.dedup_by(|new, old| {
            let same = (new.a, new.b) == (old.a, old.b);
            if same {
                old.tonnes += new.tonnes;
                old.coin += new.coin;
            }
            same
        });
        all
    }
}

pub fn between(pairs: &[Pair], a: TownId, b: TownId) -> Pair {
    let (a, b) = (a.min(b), a.max(b));
    pairs.binary_search_by_key(&(a, b), |p| (p.a, p.b)).map_or(Pair { a, b, tonnes: 0.0, coin: 0.0 }, |i| pairs[i])
}

/// A journey that somebody thinks of shortening.
#[derive(Clone, Copy, Debug, Default)]
pub struct Case {
    /// Tonnes and travellers a year now, and pounds a tonne is worth.
    pub tonnes: f64,
    pub people: f64,
    pub worth_t: f64,
    /// Pounds for a tonne and for a traveller, with their time, as they go now.
    pub now: [f64; 2],
    pub hour: f64,
}

/// What a new way would take in and save.
#[derive(Clone, Copy, Debug, Default)]
pub struct Takings {
    /// For each tonne-kilometre and traveller's kilometre.
    pub toll: [f64; 2],
    /// Pounds a year, of tolls, and what everybody saves beside them.
    pub tolls: f64,
    pub saves: f64,
    pub tonnes: f64,
    pub people: f64,
}

/// What goes between two towns now, and what it costs.
pub fn case(look: &Look, traffic: &Traffic, a: TownId, b: TownId) -> Option<Case> {
    let (ta, tb) = (look.board.towns.get(a)?, look.board.towns.get(b)?);
    let pair = between(&traffic.pairs, a, b);
    let hour = roads::travellers_hour(look, a);
    let routes = look.board.routes.get(a);
    let loads = routes.and_then(|r| r.loads.get(b)).and_then(Option::as_ref);
    let people = routes.and_then(|r| r.people.get(b)).and_then(Option::as_ref);
    let km = ta.middle.far(tb.middle) / 1000.0 * look.given(&given::WINDS);
    // Where nothing leads, over open ground with a pack animal.
    let open = &look.board.rates.open;
    let now_t = loads.map_or(open.tonne_km * km + 2.0 * open.tonne_load, |r| r.tonne);
    let now_p = people.map_or((open.person_km + open.hours_km * hour) * km, |r| r.tonne);
    // What passes all along the present way, wherever it comes from, is what the quietest
    // stretch of it sees, but for the carts that go to market there. Those are on every stretch,
    // and nowhere the same ones.
    let least = |links: &[(LinkId, bool)], of: fn(&ways::Link) -> f32| {
        links.iter().filter_map(|(l, _)| look.ways.links.get(*l)).map(of).fold(f32::INFINITY, f32::min)
    };
    let turns = look.given(&given::WOULD_TURN) * 365.0;
    let passes = |r: Option<&ways::Route>, of: fn(&ways::Link) -> f32| match r {
        Some(r) if !r.links.is_empty() => least(&r.links, of) as f64 * turns,
        _ => 0.0,
    };
    let tonnes = passes(loads, |l| (l.tonnes[0] + l.tonnes[1] - l.near[0]).max(0.0)).max(pair.tonnes as f64);
    let people = passes(people, |l| (l.people[0] + l.people[1] - l.near[1]).max(0.0));
    let worth_t = if pair.tonnes > 0.0 { (pair.coin / pair.tonnes) as f64 } else { now_t };
    (now_t > 0.0 || now_p > 0.0).then_some(Case { tonnes, people, worth_t, now: [now_t, now_p], hour })
}

/// The best toll and what comes of it, if a tonne and a traveller could go at these costs
/// beside the toll. `more` says how many tonnes would begin to move at a price.
pub fn takings(look: &Look, case: &Case, new: [f64; 2], km: f64, more: &dyn Fn(f64) -> f64) -> Takings {
    let mut out = Takings::default();
    let bends = look.given(&given::TRADE_BENDS);
    let trips = look.given(&given::TRIPS_BEND);
    let tonnes_at = |pays: f64| {
        if pays >= case.now[0] { return 0.0; }
        case.tonnes * maths::pow((case.worth_t + case.now[0]) / (case.worth_t + pays), bends) + more(pays)
    };
    let people_at = |pays: f64| if pays >= case.now[1] { 0.0 } else { case.people * maths::pow(case.now[1] / pays.max(1e-9), trips) };
    let mut free = [0.0; 2];
    for (i, at) in [&tonnes_at as &dyn Fn(f64) -> f64, &people_at].into_iter().enumerate() {
        let off = case.now[i] - new[i];
        if !off.is_finite() || off <= 0.0 || km <= 0.0 { continue; }
        // Tolls from a tenth of what is saved to nearly all of it, and the one that brings most.
        let (mut best, mut toll, mut many) = (0.0, 0.0, 0.0);
        for tenth in 1..10 {
            let t = off * tenth as f64 / 10.0;
            let n = at(new[i] + t);
            if n * t > best { (best, toll, many) = (n * t, t, n); }
        }
        out.toll[i] = toll / km;
        out.tolls += best;
        if i == 0 { out.tonnes = many } else { out.people = many }
        free[i] = at(new[i]) * off;
    }
    // For a road that nobody pays at the gate for, everybody keeps what it saves.
    out.saves = (free[0] + free[1]) * 0.5 + (case.tonnes * (case.now[0] - new[0]).max(0.0) + case.people * (case.now[1] - new[1]).max(0.0)) * 0.5;
    if !out.saves.is_finite() { out.saves = out.tolls; }
    out
}

/// Tonnes a year that do not move yet and would, once a tonne goes between two towns for
/// so much: goods that are cheap in one and dear in the other. And what can go by pipe or
/// wire alone, by what people use of it where they have it.
pub struct Waiting {
    /// Pounds a tonne between the two prices, the price where it is dear, tonnes a year used there,
    /// and those that are asked for there in vain today.
    goods: Vec<(f64, f64, f64, f64)>,
    now: f64,
    share: f64,
}

/// What people would pay for a thing that nobody has there: what those offered who went without, or
/// half as much again as it costs elsewhere.
fn offered(line: &board::WareLine, elsewhere: f64) -> f64 { line.turned_away.map_or(0.0, |p| p.to_f64()).max(elsewhere * 1.5) }

impl Waiting {
    pub fn between(look: &Look, a: TownId, b: TownId, medium: Medium, now: f64) -> Waiting {
        let mut goods = Vec::new();
        // Everybody who buys there, from the town and from the land round it.
        let heads = |t: TownId| look.board.towns.get(t).map_or(1.0, |t| (t.people + t.country).max(1) as f64);
        for (id, g) in look.facts.goods.iter() {
            if g.weight_t < 0.0 || !roads::takes(medium, g.travels) { continue; }
            let ware = look.facts.ware(Ware::Good(id));
            let (Some(la), Some(lb)) = (prices::line(look, a, ware), prices::line(look, b, ware)) else { continue };
            let by_line = matches!(g.travels, Travels::Pipe | Travels::Wire | Travels::Signal);
            // A megawatt hour weighs nothing and is counted as a tonne on its wire.
            let weighs = if g.weight_t > 0.0 { g.weight_t } else { 1.0 };
            // What nobody has bought yet may be on sale all the same: a power station that stands
            // idle for want of a wire.
            let (pa, pb) = if by_line { (la.price.or(la.next), lb.price.or(lb.next)) } else { (la.price, lb.price) };
            let (cheap, dear, uses) = match (pa, pb) {
                (Some(x), Some(y)) if x <= y => (x.to_f64(), y.to_f64(), lb.used.to_f64()),
                (Some(x), Some(y)) => (y.to_f64(), x.to_f64(), la.used.to_f64()),
                // Nobody has it there. Half of what they use here, head for head, at half
                // as much again, is what one may hope for; or what they offer for it in vain.
                (Some(x), None) if by_line => (x.to_f64(), offered(lb, x.to_f64()), la.used.to_f64() / heads(a) * heads(b) * 0.5),
                (None, Some(y)) if by_line => (y.to_f64(), offered(la, y.to_f64()), lb.used.to_f64() / heads(b) * heads(a) * 0.5),
                _ => continue,
            };
            let gap = (dear - cheap) / weighs;
            // Whoever stands at the stall and gets none is no guess.
            let vain = match (pa, pb) { (Some(_), None) => lb.lacking(), (None, Some(_)) => la.lacking(), _ => Amount::NONE }.to_f64();
            // What would already pay to carry is in last year's loads.
            if gap <= 0.0 || (gap > now && !by_line) || uses + vain <= 0.0 { continue; }
            goods.push((gap, dear / weighs, uses * weighs * 12.0, vain * weighs * 12.0));
        }
        Waiting { goods, now, share: look.given(&given::WOULD_COME) }
    }

    pub fn at(&self, pays: f64) -> f64 {
        if pays >= self.now { return 0.0; }
        self.goods
            .iter()
            .filter(|g| g.0 > pays)
            .map(|(gap, dear, uses, vain)| vain + uses * self.share * (2.0 * (gap - pays) / dear.max(1e-9)).min(1.0))
            .sum()
    }
    /// Nothing waits: only what goes already would go.
    pub fn nothing(now: f64) -> Waiting { Waiting { goods: Vec::new(), now, share: 0.0 } }

    /// The most that anybody would pay for a tonne to go: the widest gap there is.
    pub fn most(&self) -> f64 { self.goods.iter().map(|g| g.0).fold(0.0, f64::max) }

    /// What a pipe or a wire between two towns would have to carry. Nothing goes there now
    /// by any other means, so whoever wants it pays up to the gap between the prices.
    pub fn for_line(look: &Look, traffic: &Traffic, a: TownId, b: TownId, medium: Medium, case: &Case) -> (Case, Waiting) {
        let mut waits = Waiting::between(look, a, b, medium, case.now[0]);
        let mut own = Case { tonnes: 0.0, people: 0.0, now: [waits.most(), 0.0], ..*case };
        if medium == Medium::Pipe {
            let liquid = between(&traffic.liquids, a, b);
            own.tonnes = liquid.tonnes as f64;
            own.worth_t = if liquid.tonnes > 0.0 { (liquid.coin / liquid.tonnes) as f64 } else { case.worth_t };
            own.now[0] = own.now[0].max(case.now[0]);
        }
        waits.now = own.now[0];
        (own, waits)
    }
}

/// From town middle to town middle by a new way, with everything that is counted in what the
/// journey costs now: loads are taken on at one end and off at the other, and travellers wait for
/// their coach. A way that ends at stations needs a cart at each end besides, and there the load
/// is taken off one and put on the other.
pub fn with_ends(look: &Look, town: TownId, rate: &Rate, medium: Medium, km: f64, climb_m: f64, hour: f64, last_km: f64) -> [f64; 2] {
    let mut cost = roads::over(rate, km, climb_m, hour);
    if matches!(medium, Medium::Pipe | Medium::Wire) { return cost; }
    cost[0] += 2.0 * rate.tonne_load;
    cost[1] += 2.0 * rate.hours_load * hour;
    if medium == Medium::Road { return cost; }
    if let Some(cart) = roads::cart_kind(look).and_then(|k| roads::rate(look, town, k)) {
        cost[0] += 2.0 * (cart.tonne_km * last_km + 2.0 * cart.tonne_load);
        cost[1] += 2.0 * (cart.person_km + cart.hours_km * hour) * last_km;
    }
    cost
}
