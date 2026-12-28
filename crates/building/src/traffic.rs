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

/// Every pair of towns that trades, sorted: what went between them in the last year, moved on once a month. On the first day it is what the plan of an old
/// country has going between them in a year.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Traffic {
    pub pairs: Vec<Pair>,
    /// Of these, what could as well go through a pipe.
    pub liquids: Vec<Pair>,
}

impl Traffic {
    /// What went in the last month, as if it did so all the year round.
    fn last_month(look: &Look) -> Traffic {
        Traffic { pairs: Traffic::sum(look, |_| true), liquids: Traffic::sum(look, |t| roads::takes(Medium::Pipe, t)) }
    }

    /// Another month has gone by, and what went in it takes the place of a twelfth of the year. The merchants tell only of the last month, and
    /// twelve of these are no year: droves of buffaloes and cattle that went by in one month, 48,000 tonnes a year if they had gone on, were what a railway was
    /// drawn up on for forty.
    pub fn a_month_on(&mut self, look: &Look) {
        const MONTH: f32 = 1.0 / 12.0;
        let now = Traffic::last_month(look);
        for (year, month) in [(&mut self.pairs, now.pairs), (&mut self.liquids, now.liquids)] {
            let part = |p: &Pair, of: f32| Pair { tonnes: p.tonnes * of, coin: p.coin * of, ..*p };
            *year = Traffic::by_pair(year.iter().map(|p| part(p, 1.0 - MONTH)).chain(month.iter().map(|p| part(p, MONTH))).collect());
            // What has shrunk to a sack is no trade any more.
            year.retain(|p| p.tonnes > 0.05);
        }
    }

    /// The same as whoever has only the board sees it.
    pub fn on_the_board(look: &Look) -> Traffic {
        let of = |n: usize| look.board.goes_between.iter().filter(|g| g.tonnes[n] > 0.0).map(|g| Pair { a: g.towns[0], b: g.towns[1], tonnes: g.tonnes[n], coin: g.coin[n] }).collect();
        Traffic { pairs: of(0), liquids: of(1) }
    }

    pub fn lines(&self) -> impl Iterator<Item = board::GoesBetween> {
        self.pairs.iter().map(|p| { let l = between(&self.liquids, p.a, p.b); board::GoesBetween { towns: [p.a, p.b], tonnes: [p.tonnes, l.tonnes], coin: [p.coin, l.coin] } })
    }

    /// One row for each two towns, sorted.
    fn by_pair(mut all: Vec<Pair>) -> Vec<Pair> {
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

    fn sum(look: &Look, which: impl Fn(Travels) -> bool) -> Vec<Pair> {
        let all: Vec<Pair> = look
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
        Traffic::by_pair(all)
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
    /// Pounds for a tonne and for a traveller, with their time, as they go now; and the hours it
    /// takes him.
    pub now: [f64; 2],
    pub hours: f64,
    pub hour: f64,
}

/// What it would be to go by a new way, before any toll: pounds for a tonne and for a traveller with
/// his time, and his hours.
#[derive(Clone, Copy, Debug, Default)]
pub struct Goes { pub pays: [f64; 2], pub hours: f64 }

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
    let now_p = people.map_or(open.person(hour) * km, |r| r.tonne);
    let hours = people.map_or(open.hours_km * km, |r| r.hours as f64);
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
    let tonnes = passes(loads, |l| l.through_a_day()[0] as f32).max(pair.tonnes as f64);
    let people = passes(people, |l| l.through_a_day()[1] as f32);
    let worth_t = if pair.tonnes > 0.0 { (pair.coin / pair.tonnes) as f64 } else { now_t };
    // What is used while ice has shut the way was brought before, and has lain for half of that time.
    let shut = loads.map_or(0.0, |r| shut_a_year(look, r));
    let now_t = now_t + shut * shut / 2.0 * worth_t * look.given(&cost::WAITING);
    (now_t > 0.0 || now_p > 0.0).then_some(Case { tonnes, people, worth_t, now: [now_t, now_p], hours, hour })
}

/// The same for somebody who thinks of an airfield at both ends. On a road most of those who pass get off at
/// the next town, and nobody gets off an aeroplane on the way: so only those count who go from the one town
/// to the other.
pub fn case_by_air(look: &Look, traffic: &Traffic, a: TownId, b: TownId, by_road: Case) -> Case {
    let all = &look.board.travels;
    let goes = |from: TownId, to: TownId| all.binary_search_by_key(&(from, to), |t| (t.from, t.to)).map_or(0.0, |i| all[i].a_month as f64);
    // Whoever goes there comes home again.
    Case { tonnes: between(&traffic.pairs, a, b).tonnes as f64, people: (goes(a, b) + goes(b, a)) * 2.0 * 12.0, ..by_road }
}

/// Which part of a usual year boats cannot go on this way.
fn shut_a_year(look: &Look, route: &ways::Route) -> f64 {
    let waters = || route.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)?.water);
    (0..12).map(|m| 1.0 - waters().map(|w| w.open[m] as f64 / 255.0).fold(1.0, f64::min)).sum::<f64>() / 12.0
}

impl Case {
    /// What goes only a part of the way, where so much goes all of it. On the road both pass by.
    pub fn less(&self, whole: &Case) -> Case { Case { tonnes: (self.tonnes - whole.tonnes).max(0.0), people: (self.people - whole.people).max(0.0), ..*self } }
}

impl Takings {
    pub fn add(&mut self, other: &Takings) {
        self.tolls += other.tolls;
        self.saves += other.saves;
        self.tonnes = self.tonnes.max(other.tonnes);
        self.people = self.people.max(other.people);
    }
}

/// The best toll and what comes of it, if a tonne and a traveller could go so beside the toll. `more`
/// says how many tonnes would begin to move at a price.
///
/// Travellers have the hours of the day and no more. A journey that takes a third of the time is
/// made three times as often at the most: whoever is there sooner goes again, or further, and is
/// not away from home for longer than before (`cost::hours_out`). That is what the first railways saw,
/// two and a half to four times as many as had gone by coach.
pub fn takings(look: &Look, case: &Case, new: Goes, km: f64, more: &dyn Fn(f64) -> f64) -> Takings {
    let (new, hours) = (new.pays, new.hours);
    let mut out = Takings::default();
    let bends = look.given(&given::TRADE_BENDS);
    let trips = look.given(&given::TRIPS_BEND);
    let tonnes_at = |pays: f64| {
        if pays >= case.now[0] { return 0.0; }
        case.tonnes * maths::pow((case.worth_t + case.now[0]) / (case.worth_t + pays), bends) + more(pays)
    };
    let as_often = if hours > 0.0 && case.hours > 0.0 { case.hours / hours } else { f64::INFINITY };
    let people_at = |pays: f64| if pays >= case.now[1] { 0.0 } else { case.people * maths::pow(case.now[1] / pays.max(1e-9), trips).min(as_often) };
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

/// One good that waits: pounds a tonne between the two prices, the price where it is dear, tonnes a year used there,
/// and those that are asked for there in vain today.
struct Waits { good: GoodId, gap: f64, dear: f64, uses: f64, vain: f64 }

impl Waits {
    /// Tonnes that begin to go at a fare, where of what is used there such a share would come.
    fn at(&self, pays: f64, share: f64) -> f64 {
        if self.gap <= pays { return 0.0; }
        self.vain + self.uses * share * (2.0 * (self.gap - pays) / self.dear.max(1e-9)).min(1.0)
    }
}

/// Tonnes a year that do not move yet and would, once a tonne goes between two towns for
/// so much: goods that are cheap in one and dear in the other. And what can go by pipe or
/// wire alone, by what people use of it where they have it.
pub struct Waiting {
    goods: Vec<Waits>,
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
            // What has usually been paid, each market by what was sold there, as in a bill: at the last mark
            // somebody who gave a fortune for the last nail would call for a railway.
            let usual = |l: &board::WareLine| l.going.or(l.slow).filter(|_| l.price.is_some());
            let (pa, pb) = if by_line { (la.price.or(la.next), lb.price.or(lb.next)) } else { (usual(la), usual(lb)) };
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
            let vain = match (pa, pb) { (Some(_), None) => lb.lacking_here(), (None, Some(_)) => la.lacking_here(), _ => Amount::NONE }.to_f64();
            // What would already pay to carry is in last year's loads.
            if gap <= 0.0 || (gap > now && !by_line) || uses + vain <= 0.0 { continue; }
            goods.push(Waits { good: id, gap, dear: dear / weighs, uses: uses * weighs * 12.0, vain: vain * weighs * 12.0 });
        }
        Waiting { goods, now, share: look.given(&given::WOULD_COME) }
    }

    pub fn at(&self, pays: f64) -> f64 {
        if pays >= self.now { return 0.0; }
        self.goods.iter().map(|g| g.at(pays, self.share)).sum()
    }
    /// The same of one good.
    fn of(&self, good: GoodId, pays: f64) -> f64 { if pays >= self.now { 0.0 } else { self.goods.iter().filter(|g| g.good == good).map(|g| g.at(pays, self.share)).sum() } }
    /// Nothing waits: only what goes already would go.
    pub fn nothing(now: f64) -> Waiting { Waiting { goods: Vec::new(), now, share: 0.0 } }

    /// The most that anybody would pay for a tonne to go: the widest gap there is.
    pub fn most(&self) -> f64 { self.goods.iter().map(|g| g.gap).fold(0.0, f64::max) }

    /// What a pipe or a wire between two towns would have to carry. Nothing goes there now
    /// by any other means, so whoever wants it pays up to the gap between the prices.
    pub fn for_line(look: &Look, traffic: &Traffic, a: TownId, b: TownId, medium: Medium, case: &Case) -> (Case, Waiting) {
        let mut waits = Waiting::between(look, a, b, medium, case.now[0]);
        let mut own = Case { tonnes: 0.0, people: 0.0, now: [waits.most(), 0.0], hours: 0.0, ..*case };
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

/// One good between two towns, for whoever asks how a promoter reckoned: tonnes a year that went in the last month taken twelve times, tonnes a
/// year used where it is dear and asked for there in vain, pounds a tonne between the two prices and at the dear end, and the tonnes that a promoter
/// supposes would begin to go at each of two fares.
#[derive(Clone, Copy, Debug)]
pub struct WouldGo { pub good: GoodId, pub goes: f64, pub used: f64, pub vain: f64, pub gap: f64, pub dear: f64, pub begins: [f64; 2] }

/// Everything that goes between two towns or that one of them has for less, the most tonnes first.
pub fn would_go(look: &Look, a: TownId, b: TownId, medium: Medium, now: f64, pays: [f64; 2]) -> Vec<WouldGo> {
    let mut all: Vec<WouldGo> = Vec::new();
    let waits = Waiting::between(look, a, b, medium, now);
    for (id, g) in look.facts.goods.iter() {
        if g.weight_t <= 0.0 || !roads::takes(medium, g.travels) { continue; }
        let goes: f64 = look.board.flows.iter().filter(|f| f.good == id && (f.from == a && f.to == b || f.from == b && f.to == a)).map(|f| f.a_month.to_f64() * g.weight_t * 12.0).sum();
        let ware = look.facts.ware(Ware::Good(id));
        let (la, lb) = (prices::line(look, a, ware), prices::line(look, b, ware));
        let usual = |l: Option<&board::WareLine>| l.and_then(|l| l.going.or(l.slow)).map(|p| p.to_f64() / g.weight_t);
        let (pa, pb) = (usual(la), usual(lb));
        let at_b = match (pa, pb) { (Some(x), Some(y)) => x <= y, (None, Some(_)) => false, _ => true };
        let there = if at_b { lb } else { la };
        let (used, vain) = there.map_or((0.0, 0.0), |l| (l.used.to_f64() * g.weight_t * 12.0, l.lacking_here().to_f64() * g.weight_t * 12.0));
        let gap = match (pa, pb) { (Some(x), Some(y)) => (x - y).abs(), _ => f64::NAN };
        let begins = pays.map(|p| waits.of(id, p));
        if goes + used + vain <= 0.0 { continue; }
        all.push(WouldGo { good: id, goes, used, vain, gap, dear: pa.unwrap_or(0.0).max(pb.unwrap_or(0.0)), begins });
    }
    all.sort_by(|x, y| (y.goes + y.begins[1]).total_cmp(&(x.goes + x.begins[1])).then(x.good.cmp(&y.good)));
    all
}

/// From one end to the other by a new way, with everything that is counted in what the journey costs
/// now: loads are taken on at one end and off at the other, and travellers wait for their coach. A way
/// that ends at a station needs a cart from there into the town besides, over so many kilometres
/// (`carts`), and there the load is taken off one and put on the other. Where the rails run into
/// the yard of a works nothing is carted, and it goes from the wagon to where it is wanted.
pub fn with_ends(look: &Look, town: TownId, rate: &Rate, medium: Medium, km: f64, climb_m: f64, hour: f64, carts: [Option<f64>; 2]) -> Goes {
    let mut goes = Goes { pays: roads::over(rate, km, climb_m, hour), hours: rate.hours_km * km };
    if matches!(medium, Medium::Pipe | Medium::Wire) { return goes; }
    goes.pays[0] += 2.0 * rate.tonne_load;
    goes.pays[1] += 2.0 * rate.hours_load * hour;
    goes.hours += 2.0 * rate.hours_load;
    if medium == Medium::Road { return goes; }
    if let Some(cart) = roads::cart_kind(look).and_then(|k| roads::rate(look, town, k)) {
        for last_km in carts.into_iter().flatten() {
            goes.pays[0] += cart.tonne_km * last_km + 2.0 * cart.tonne_load;
            goes.pays[1] += cart.person(hour) * last_km;
            goes.hours += cart.hours_km * last_km;
        }
    }
    goes
}
