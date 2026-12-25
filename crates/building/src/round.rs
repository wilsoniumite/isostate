//! Roads round a town (design page 8: "it goes round the towns on its way, where ground is dear").
//!
//! Every road of old leads to a market place, and whoever only passes through goes there too. For a
//! cart that is no loss, for it goes no faster between the fields. But a street that is full holds
//! everybody up, and a motor crawls through what it could have gone round in a tenth of the time. So once a year,
//! on a day of its own, each town looks at who comes in by one road and goes out by another without
//! stopping, and what a road from the one to the other round the last houses would save them, and those
//! as well who then have the street to themselves. It is weighed like any other road and paid for by the same purses,
//! and first of all against the same road laid where the old one goes, between the houses: that is
//! shorter, and serves those as well who live there.
//!
//! Nobody plans a ring. But the next road round the same town may use the last one as far as it goes, and
//! after some of them have met there is one.

use crate::company::Leg;
use crate::project::Reckons;
use crate::promote::{EndOfIt, Thought};
use crate::{Building, begin, given, links, roads};
use base::geo::Bounds;
use base::*;
use board::{Look, Tray};
use facts::{Medium, WayKind};
use std::collections::BTreeMap;
use ways::{LineAsk, LinePlan, Rate};

/// Houses further from one another than this along a road are no street any more.
const GAP_M: f64 = 250.0;
/// So far beyond the last of them the new road leaves the old one.
const OUT_M: f64 = 150.0;
/// If the road becomes a better one within so many metres from there, it leaves it there.
const SOON_M: f64 = 600.0;
/// Nobody goes round what reaches so far.
const FAR_M: f64 = 15_000.0;
/// How closely one looks whether houses stand beside a road, and how far from the middle of their street.
const LOOKS_M: f64 = 25.0;
const BESIDE_M: f64 = 15.0;
/// Of how many pairs of roads the sum is done.
const PAIRS: usize = 3;

/// Between which of its metres a road runs among houses. A road behind a fence never does, nor does
/// anything that is no road.
pub fn among_houses(look: &Look, l: &ways::Link) -> Vec<[f32; 2]> {
    if !look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road && !roads::is_fenced(k)) { return Vec::new(); }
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

/// Where somebody who comes along a road would turn off to go round a town.
#[derive(Clone, Copy, Debug)]
struct Gate { link: LinkId, at: Spot, kind: WayKindId }

/// Of a link, so many metres, and how many of them between houses.
#[derive(Clone, Copy, Debug)]
struct Part { link: LinkId, metres: f64, among: f64 }

/// What comes in by one road and goes out by another in a year.
#[derive(Clone, Debug)]
struct Passes {
    gates: [Gate; 2],
    parts: Vec<Part>,
    tonnes: f64,
    people: f64,
    /// Pounds a year that it costs loads and people from the one to the other now.
    pays: [f64; 2],
}

impl Passes {
    /// Pounds a year that they would save on another road, where a tonne and a traveller pay so much. What
    /// cannot go there at all stays on the old one.
    fn saves(&self, new: [f64; 2]) -> f64 {
        let goes = [self.tonnes, self.people];
        [0, 1].iter().map(|i| if new[*i].is_finite() { self.pays[*i] - goes[*i] * new[*i] } else { 0.0 }).sum()
    }
}

/// A road round a town as somebody would lay it.
pub(crate) struct Round { pub line: LinePlan, pub ends: [Spot; 2], pub saves: f64, pub why: Said, pub cost: f64, pub weeks: f64 }

/// Who asks: somebody with a purse today, or whoever laid the roads of old.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asks {
    Today,
    OfOld,
    /// What would it be if there were coin for it? And: there is.
    IfItCould,
    GoesAhead,
}

impl Building {
    /// The towns whose day it is look at who only passes through.
    pub(crate) fn look_round(&mut self, look: &Look, tray: &mut Tray) {
        let today: Vec<TownId> = look.board.towns_alive().filter(|(_, t)| look.turn(t.key, 365, "who only passes through")).map(|t| t.0).collect();
        for town in today {
            let (round, hoped) = self.round(look, town, Asks::Today, None);
            // It may be nothing but the coin. Then the council hears of it and can save. Asked before it is written down that somebody was out with a
            // chain: a purse that would nearly have done sent him out in vain, and for years nobody asked again.
            let (would, hoped) = match round {
                Some(r) => {
                    let bill = (r.cost, Coin::from_f64(r.saves));
                    (Some(bill).filter(|_| !self.pay_for_road(look, tray, town, r.line, 1, r.ends, r.saves, None, Party::Nobody, [Price(0); 2], r.why)), hoped)
                }
                None => { let (round, again) = self.round(look, town, Asks::IfItCould, None); (round.map(|r| (r.cost, Coin::from_f64(r.saves))), again.or(hoped)) }
            };
            let Some(hoped) = hoped else { continue };
            self.rounds.insert(town, (look.day, hoped as f32));
            self.would_have(look, town, board::TownWorkWhat::Round, would);
        }
    }

    /// The best road round a town that is worth its cost, and what one was hoped to bring by the pencil
    /// beside its cost, if anybody went out with a chain.
    pub(crate) fn round(&self, look: &Look, town: TownId, asks: Asks, mut told: Option<&mut Vec<Thought>>) -> (Option<Round>, Option<f64>) {
        let none = (None, None);
        let Some(line) = look.board.towns.get(town).filter(|t| t.gone.is_none()) else { return none };
        let mut all = self.passes_through(look, town);
        let whole = |p: &Passes| p.pays[0] + p.pays[1];
        all.sort_by(|a, b| whole(b).total_cmp(&whole(a)).then(a.gates[0].link.cmp(&b.gates[0].link)));
        all.truncate(PAIRS);
        if all.is_empty() { return none; }
        let hour = roads::travellers_hour(look, town);
        let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
        let seen = if asks == Asks::OfOld { cost::Prices::new(*look, town).unasked() } else { cost::Prices::new(*look, town) };
        let purse = if asks == Asks::Today { links::dearest_road(look, town) } else { f64::INFINITY };
        let off = look.given(&given::PENCIL).max(0.01);
        let kinds: Vec<(WayKindId, &WayKind, Rate)> = roads::known_kinds(look, town).into_iter().filter(|(_, k)| k.medium == Medium::Road && !k.worn).filter_map(|(id, k)| Some((id, k, roads::rate(look, town, id)?))).collect();

        // With the pencil: which pair of roads, and what kind of road.
        let mut best: Option<(f64, usize, usize, f64)> = None;
        for (n, p) in all.iter().enumerate() {
            let relief = self.relief(look, town, p, hour);
            let km = about_km(line.middle, p.gates.map(|g| g.at));
            for (m, (id, k, rate)) in kinds.iter().enumerate() {
                // Nobody lays a lesser road than the two that it joins.
                let lesser = |of: WayKindId| of != *id && look.facts.way_kinds.get(of).is_some_and(|o| o.betters.contains(id) || !roads::is_own_line(k) && roads::is_fenced(o));
                if p.gates.iter().all(|g| lesser(g.kind)) { continue; }
                // One that needs a line of its own, behind a fence, is no use between two roads that are not.
                if roads::is_fenced(k) && !p.gates.iter().all(|g| g.kind == *id) { continue; }
                let new = roads::over(rate, km, km * 5.0, hour);
                let saves = p.saves(new) + relief;
                let over = self.over.get(id).map_or(1.5, |o| o.over.max(1.0) as f64);
                let cost = km * 1000.0 * ways::LinePrices::metre(&seen, *id) * over;
                let score = saves * years / cost.max(1e-9);
                let in_place = self.better_through(look, town, p, *id, k, rate, hour, years);
                if let Some(told) = &mut told {
                    let end = if score <= off || saves * years - cost <= in_place { EndOfIt::BringsTooLittle } else if purse < cost * off { EndOfIt::NoPurse } else { EndOfIt::OthersFirst };
                    let now = [p.pays[0] / p.tonnes.max(1e-9), p.pays[1] / p.people.max(1e-9)];
                    told.push(Thought { kind: *id, towns: [town, town], works: None, km, loads: [p.tonnes, p.people], now, new, brings: saves, cost, bears: purse, end, walked: None });
                }
                if saves <= 0.0 || !score.is_finite() || purse < cost * off || saves * years - cost <= in_place { continue; }
                if best.is_none_or(|b| saves * years - cost > b.3) { best = Some((score, n, m, saves * years - cost)); }
            }
        }
        let Some((score, n, m, _)) = best.filter(|b| b.0 > off) else { return none };
        // Somebody has been out with a chain not long ago, and not much more passes since.
        let again = |(day, hoped): &(Day, f32)| look.day.years_since(*day) >= look.given(&given::LOOKS_AGAIN) || score > *hoped as f64 * look.given(&given::MORE_GOES);
        if matches!(asks, Asks::Today | Asks::IfItCould) && !self.rounds.get(&town).is_none_or(again) { return none; }
        let (p, (id, _, rate)) = (&all[n], &kinds[m]);
        let at_it = |x: &crate::project::Project| matches!(&x.plan.what, board::ProjectWhat::Way { line, ends, .. } if !line.in_place && ends.iter().any(|e| p.gates.iter().any(|g| g.at.far(*e) < 60.0)));
        if self.live.iter().any(|x| at_it(x)) { return none; }

        let ends = p.gates.map(|g| g.at);
        let uses = |km: f64| (p.tonnes * rate.tonne_km + p.people * rate.person(hour)) * km;
        let out = ends.iter().map(|e| e.far(line.middle)).fold(0.0, f64::max);
        let ask = LineAsk {
            kind: *id,
            from: ends[0],
            via: Vec::new(),
            to: ends[1],
            use_km: uses(1.0) * years,
            use_m_up: p.tonnes * rate.tonne_m_up * years,
            reuse: true,
            shuns: self.through_the_town(look, line.middle, out, p),
            most: (whole(p) * years / off).min(purse),
            known: roads::known_builds(look, town),
        };
        let walked = (None, Some(score));
        let Some(plan) = look.ways.find_line(look.land, look.facts, &ask, &seen) else { return walked };
        // Where it meets a road that is as good already it goes on along that.
        let (Some(first), Some(last)) = (plan.line.0.first(), plan.line.0.last()) else { return walked };
        let goes_on = ends.iter().map(|e| e.far(*first).min(e.far(*last))).sum::<f64>() * 1.2 / 1000.0;
        let new = roads::over(rate, plan.length_m / 1000.0 + goes_on, (plan.climb_m[0] + plan.climb_m[1]) as f64 / 2.0, hour);
        let saves = p.saves(new) + self.relief(look, town, p, hour);
        if saves <= 0.0 || self.is_shut(look, &plan) { return walked; }
        if saves * years - plan.guess <= self.better_through(look, town, p, *id, &look.facts.way_kinds[*id], rate, hour, years) { return walked; }
        let Some((cost, upkeep, weeks)) = links::whole_cost(look, town, &plan, 1, ends) else { return walked };
        if self.hope(look, town, saves - upkeep, weeks).worth() < cost { return walked; }
        let why = Said::new("building.line.round").with(Arg::WayKind(*id)).with(Arg::Town(town)).with(Arg::Number(p.tonnes / 365.0, Unit::Tonnes)).with(Arg::Number(p.people / 365.0, Unit::Count));
        (Some(Round { line: plan, ends, saves: saves - upkeep, why, cost, weeks }), Some(score))
    }

    /// The same as a piece of a line, for the roads that were laid before the first day.
    pub(crate) fn round_of_old(&self, look: &Look, town: TownId) -> Option<(Leg, Said)> {
        let r = self.round(look, town, Asks::OfOld, None).0?;
        let leg = Leg { towns: [town, town], ends: r.ends, line: r.line, lanes: 1, also: Vec::new(), cost: r.cost, weeks: r.weeks, a_year: r.saves, toll: [Price(0); 2], instead_of: None, reckons: Reckons { grows: 0.0, patience: look.given(&cost::WAITING), beside: 0.0, uses: [0.0; 2] }, gains: None };
        Some((leg, r.why))
    }

    /// Who comes in by one road and goes out by another, by goods and by feet, seats and wheels.
    fn passes_through(&self, look: &Look, town: TownId) -> Vec<Passes> {
        let Some(line) = look.board.towns.get(town) else { return Vec::new() };
        let mut pairs: BTreeMap<(TownId, TownId), [f64; 2]> = BTreeMap::new();
        for p in &self.traffic.pairs { pairs.entry((p.a, p.b)).or_default()[0] += p.tonnes as f64; }
        for t in &look.board.travels { pairs.entry((t.from.min(t.to), t.from.max(t.to))).or_default()[1] += t.a_month as f64 * 24.0; }
        let hour = roads::travellers_hour(look, town);
        let mut rates: BTreeMap<WayKindId, Option<Rate>> = BTreeMap::new();
        let mut out: Vec<Passes> = Vec::new();
        for ((a, b), [tonnes, people]) in pairs {
            if a == town || b == town { continue; }
            let (Some(at), Some(to)) = (look.board.towns.get(a), look.board.towns.get(b)) else { continue };
            // No road from the one to the other makes such a round.
            if at.middle.far(line.middle) + line.middle.far(to.middle) > 2.0 * at.middle.far(to.middle) + 5000.0 { continue; }
            let Some(routes) = look.board.routes.get(a) else { continue };
            for (i, (route, goes)) in [(routes.loads.get(b), tonnes), (routes.people.get(b), people)].into_iter().enumerate() {
                let Some(route) = route.and_then(Option::as_ref).filter(|_| goes > 0.0) else { continue };
                let Some((gates, parts)) = self.crosses(look, town, &route.links) else { continue };
                let mut each = 0.0;
                for p in &parts {
                    let l = &look.ways.links[p.link];
                    let Some(rate) = *rates.entry(l.kind).or_insert_with(|| roads::rate(look, town, l.kind)) else { continue };
                    each += part_costs(&rate, l, p, hour)[i];
                }
                if !each.is_finite() { continue; }
                let same = out.iter_mut().find(|x| (x.gates[0].link, x.gates[1].link) == (gates[0].link, gates[1].link));
                let row = match same { Some(x) => x, None => { out.push(Passes { gates, parts, tonnes: 0.0, people: 0.0, pays: [0.0; 2] }); let n = out.len() - 1; &mut out[n] } };
                if i == 0 { row.tonnes += goes } else { row.people += goes }
                row.pays[i] += goes * each;
            }
        }
        out
    }

    /// Where a route that goes by the middle of a town comes to it and where it leaves it, and what lies
    /// between. None where it does not go there, or where it goes on by water or by rail.
    fn crosses(&self, look: &Look, town: TownId, links: &[(LinkId, bool)]) -> Option<([Gate; 2], Vec<Part>)> {
        let node = look.board.towns.get(town)?.node;
        let leaves = |(id, forth): &(LinkId, bool)| look.ways.links.get(*id).map(|l| l.ends[usize::from(*forth)]);
        let n = links.iter().position(|l| leaves(l) == Some(node)).filter(|n| n + 1 < links.len())?;
        let radius = begin::radius_m(look, town);
        // Both outward from the market place, each link from the end that is nearer to it.
        let (one, mut parts) = gate(look, links[..=n].iter().rev().map(|(l, forth)| (*l, !forth)), radius)?;
        let (other, more) = gate(look, links[n + 1..].iter().copied(), radius)?;
        if one.link == other.link || one.at.far(other.at) < 200.0 { return None; }
        parts.extend(more);
        let gates = if one.link <= other.link { [one, other] } else { [other, one] };
        Some((gates, parts))
    }

    /// Pounds a year that those save who stay on the old road, when those who only pass through have left it.
    fn relief(&self, look: &Look, town: TownId, p: &Passes, hour: f64) -> f64 {
        let mut all = 0.0;
        for part in &p.parts {
            let l = &look.ways.links[part.link];
            let Some(rate) = roads::rate(look, town, l.kind) else { continue };
            let [tonnes, people] = l.a_day();
            let (load, goes) = (tonnes + people * 0.1, (p.tonnes + p.people * 0.1) / 365.0);
            if load <= 0.0 { continue; }
            let full = look.ways.full_as(part.link, l.kind, l.lanes, rate.carrier);
            let (now, then) = (ways::Ways::slowed(full), ways::Ways::slowed(full * (1.0 - goes / load).max(0.0)));
            let each = part_costs(&rate, l, part, hour).map(finite);
            all += ((tonnes * 365.0 - p.tonnes).max(0.0) * each[0] + (people * 365.0 - p.people).max(0.0) * each[1]) * (1.0 - then / now);
        }
        all
    }

    /// Pounds that would be gained in all the years one reckons with, its cost taken off, if such a road were
    /// laid where the old one goes through the town. Nought where that is as good already.
    #[allow(clippy::too_many_arguments)]
    fn better_through(&self, look: &Look, town: TownId, p: &Passes, id: WayKindId, kind: &WayKind, rate: &Rate, hour: f64, years: f64) -> f64 {
        let mut gains = 0.0;
        for part in &p.parts {
            let l = &look.ways.links[part.link];
            if !kind.betters.contains(&l.kind) { continue; }
            let (Some(old), Some(was)) = (look.facts.way_kinds.get(l.kind), roads::rate(look, town, l.kind)) else { continue };
            let slow = |kind: WayKindId, carrier: u8| ways::Ways::slowed(look.ways.full_as(part.link, kind, l.lanes, carrier));
            let share = part.metres / l.length_m.max(1e-9);
            let climb = (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0 * share;
            let new = roads::over(rate, part.metres / 1000.0, climb, hour);
            let now = part_costs(&was, l, part, hour);
            let (then, among) = (slow(id, rate.carrier), rate.among(hour));
            let goes = l.a_day().map(|x| x * 365.0);
            let saves: f64 = [0, 1].iter().map(|i| goes[*i] * finite(now[*i] - new[*i] * then - among[*i] * part.among / 1000.0)).sum();
            let Some(cost) = links::surface(look, town, kind, Some(old), part.metres, l.lanes) else { continue };
            gains += (saves * years - cost).max(0.0);
        }
        gains
    }

    /// The roads that a road round the town may not follow: those that go in between the houses.
    fn through_the_town(&self, look: &Look, middle: Spot, out_m: f64, p: &Passes) -> Vec<LinkId> {
        let is_road = |l: &ways::Link| look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road);
        let mut shuns: Vec<LinkId> = look.ways.links_in(&Bounds::of(&[middle]).grown(out_m), look.day).into_iter().filter(|l| { let l = &look.ways.links[*l]; is_road(l) && !l.among.is_empty() }).collect();
        shuns.extend(p.parts.iter().map(|p| p.link));
        shuns.sort_unstable();
        shuns.dedup();
        shuns
    }
}

/// Along a road out of a town to where the last houses are behind one, and what lies before that.
fn gate(look: &Look, road: impl Iterator<Item = (LinkId, bool)>, radius: f64) -> Option<(Gate, Vec<Part>)> {
    // Each with whether it is gone along from its first end, and how far from the middle it begins.
    let mut gone: Vec<(f64, LinkId, bool)> = Vec::new();
    let (mut far, mut last) = (0.0, 0.0f64);
    let mut leaves = None;
    for (id, forth) in road {
        let l = look.ways.links.get(id)?;
        let kind = look.facts.way_kinds.get(l.kind)?;
        if kind.medium != Medium::Road { return None; }
        // It becomes a better road before one has gone much further.
        if let Some(at) = leaves {
            if far > at + SOON_M { break; }
            if roads::is_fenced(kind) { leaves = Some(far + 1.0); }
        }
        let mut parts: Vec<[f64; 2]> = l.among.iter().map(|p| { let p = p.map(|x| x as f64); if forth { p } else { [l.length_m - p[1], l.length_m - p[0]] } }).collect();
        parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        if leaves.is_none() { for p in parts { if far + p[0] <= last.max(radius) + GAP_M { last = last.max(far + p[1]); } } }
        gone.push((far, id, forth));
        far += l.length_m;
        let at = last.max(radius) + OUT_M;
        if leaves.is_none() && far > last.max(radius) + GAP_M { leaves = Some(at); }
        if far > FAR_M { break; }
        // The next town is another matter.
        let node = l.ends[usize::from(forth)];
        if matches!(look.ways.nodes[node].what, ways::NodeWhat::Town(_)) { break; }
    }
    // Not where it is nearly at the next town, or at the end of its way.
    let at = leaves.filter(|at| *at + OUT_M < far)?;
    let mut parts = Vec::new();
    for (from, id, forth) in gone {
        let l = &look.ways.links[id];
        let metres = (at - from).clamp(0.0, l.length_m);
        let (a, b) = if forth { (0.0, metres) } else { (l.length_m - metres, l.length_m) };
        let among: f64 = l.among.iter().map(|p| ((p[1] as f64).min(b) - (p[0] as f64).max(a)).max(0.0)).sum();
        if metres > 0.0 { parts.push(Part { link: id, metres, among }); }
        if from + l.length_m >= at {
            let along = if forth { metres } else { l.length_m - metres };
            return Some((Gate { link: id, at: l.line.at(along)?.0, kind: l.kind }, parts));
        }
    }
    None
}

/// Pounds for a tonne and for a traveller along a part of a link, as it is now.
fn part_costs(rate: &Rate, l: &ways::Link, p: &Part, hour: f64) -> [f64; 2] {
    let share = p.metres / l.length_m.max(1e-9);
    let goes = roads::over(rate, p.metres / 1000.0, (l.climb_m[0] + l.climb_m[1]) as f64 / 2.0 * share, hour);
    let among = rate.among(hour);
    [0, 1].map(|i| goes[i] * l.felt as f64 + among[i] * p.among / 1000.0)
}

/// About how long a road round a town is from the one gate to the other: straight, or along the edge.
fn about_km(middle: Spot, gates: [Spot; 2]) -> f64 {
    let turn = |s: Spot| maths::atan2(s.y as f64 - middle.y as f64, s.x as f64 - middle.x as f64);
    let apart = (turn(gates[0]) - turn(gates[1])).abs();
    let apart = apart.min(maths::TAU - apart);
    let out = (gates[0].far(middle) + gates[1].far(middle)) / 2.0;
    (out * apart).max(gates[0].far(gates[1])) * 1.05 / 1000.0
}

fn finite(x: f64) -> f64 { if x.is_finite() { x.max(0.0) } else { 0.0 } }
