//! Tying a place to the net of ways. The carts that brought the bricks have worn a track,
//! so the last stretch from a gate or a station to the nearest road costs nobody anything.
//! If traffic comes, somebody will pave it.

use crate::project::tag;
use crate::{Building, SELF, prices, roads};
use base::geo::Bounds;
use base::*;
use board::{Look, Tray};
use facts::Medium;
use land::{Land, SiteUse};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use ways::{LineAsk, LinePlan, NodeWhat, WayAct, WayDone, WayRefused};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Place {
    Node(NodeId),
    Town(TownId),
    /// Needs a node of its own.
    New(Spot, NodeWhat),
    /// A spot in the middle of a link, where the net has to branch.
    On(LinkId, Spot),
    /// A node that somebody has just put there.
    At(Spot),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Join {
    pub id: u32,
    pub from: Place,
    pub to: Place,
    /// Of the climb, how much is left for the carter: less than all where a crane lifts.
    pub climbs: f32,
    pub asked: Day,
    pub tries: u8,
    /// It goes over a river on a bridge, and wades it nowhere.
    pub by_bridge: bool,
}

/// A join that found no track to where it was to go is tried once more to the nearest road, and
/// from then on it counts as one that has been tried so often.
const TO_A_ROAD: u8 = 6;

/// Room for the tags of joins, well away from those of projects.
const BASE: u32 = 1 << 24;

impl Building {
    /// A new thing with a gate wants to be reached.
    pub(crate) fn join_to_net(&mut self, look: &Look, at: Spot, what: NodeWhat) {
        let near = look.ways.nearest(at);
        let far = near.and_then(|n| look.ways.nodes.get(n)).map_or(f64::INFINITY, |n| n.at.far(at));
        if far < 2.0 { return; }
        let to = self.nearest_on_road(look, at, far).or(near.map(Place::Node));
        let Some(to) = to else { return };
        self.join(look.day, Place::New(at, what), to, 1.0);
    }

    pub(crate) fn join(&mut self, day: Day, from: Place, to: Place, climbs: f32) {
        if from == to { return; }
        self.joined += 1;
        self.joins.push(Join { id: self.joined, from, to, climbs, asked: day - 100, tries: 0, by_bridge: false });
    }

    /// Two spots on either bank, where a bridge has stood for as long as the streets beyond it.
    pub(crate) fn join_by_bridge(&mut self, day: Day, from: Spot, to: Spot) {
        self.join(day, Place::New(from, NodeWhat::Junction), Place::New(to, NodeWhat::Junction), 1.0);
        if let Some(j) = self.joins.last_mut() { j.by_bridge = true; }
    }

    /// The nearest spot on a road, if it is a good deal nearer than any node.
    fn nearest_on_road(&self, look: &Look, at: Spot, node_far: f64) -> Option<Place> { self.roads_near(look, at, node_far, false).first().copied() }

    /// The nearest spot on each road round about, the nearest road first. Where that is one of its ends
    /// it is left out, or with `ends` the node there is told.
    fn roads_near(&self, look: &Look, at: Spot, node_far: f64, ends: bool) -> Vec<Place> {
        let around = Bounds::of(&[at]).grown(node_far.min(4000.0) * 0.7);
        let mut all: Vec<(f64, LinkId, Place)> = look
            .ways
            .links_in(&around, look.day)
            .into_iter()
            .filter_map(|id| {
                let l = &look.ways.links[id];
                let kind = look.facts.way_kinds.get(l.kind)?;
                if kind.medium != Medium::Road || roads::is_fenced(kind) || l.closed.is_some() { return None; }
                let (spot, along, far) = l.line.nearest(at)?;
                if far >= node_far * 0.7 { return None; }
                if along > 50.0 && l.length_m - along > 50.0 { return Some((far, id, Place::On(id, spot))); }
                // Beside its ends there are nodes already.
                let end = l.ends[usize::from(along > l.length_m / 2.0)];
                ends.then(|| (look.ways.nodes[end].at.far(at), id, Place::Node(end)))
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // In a town ten roads end at one crossing.
        let mut out: Vec<Place> = Vec::with_capacity(all.len());
        for (_, _, p) in all { if !out.contains(&p) { out.push(p); } }
        out
    }

    /// Carries every join a step further.
    pub(crate) fn go_on_joining(&mut self, look: &Look, tray: &mut Tray) {
        let day = look.day;
        // Those whose two ends are nodes by now: their place among the acts on ways, and which.
        let mut ready: Vec<(usize, [NodeId; 2], f32, u8, bool)> = Vec::new();
        self.joins.retain_mut(|j| {
            // One answer a day at most; a step that was not answered is asked again.
            if day - j.asked < 2 { return true; }
            j.asked = day;
            j.tries += 1;
            if j.tries > 12 { return false; }
            let a = node_of(look, tray, &mut j.from, BASE + j.id * 4);
            let b = node_of(look, tray, &mut j.to, BASE + j.id * 4 + 1);
            let (Some(a), Some(b)) = (a, b) else { return true };
            if a != b { ready.push((tray.ways.len(), [a, b], j.climbs, j.tries, j.by_bridge)); }
            false
        });
        // Looking for a line is the long part, and each looks for its own. They are put on the
        // tray where they would have lain had one looked after the other.
        let track = |(_, ends, _, _, by_bridge): &(usize, [NodeId; 2], f32, u8, bool)| {
            let _step = watch!("act/building/tracks to new gates/one of them");
            let [a, b] = ends.map(|n| look.ways.nodes[n].at);
            if *by_bridge { bridge(look, a, b) } else { track(look, a, b) }
        };
        let plans: Vec<Option<LinePlan>> = ready.par_iter().with_max_len(1).map(track).collect();
        // A station that its own yards shut in towards the middle of the town still has a road behind
        // it. Were it left without one, no cart would ever get to it.
        for ((_, ends, climbs, tries, by_bridge), plan) in ready.iter().zip(&plans) {
            if plan.is_some() || *by_bridge || *tries >= TO_A_ROAD { continue; }
            // The nearest road may lie beyond the same wall. So he tries one after another until he finds one
            // that a cart gets to.
            const ROADS_TRIED: usize = 8;
            let from = look.ways.nodes[ends[0]].at;
            let near = self.roads_near(look, from, 4000.0, true);
            let gets_there = |p: &Place| match p {
                Place::On(_, spot) => self::track(look, from, *spot).is_some(),
                Place::Node(n) => *n != ends[0] && look.ways.nodes.get(*n).is_some_and(|n| self::track(look, from, n.at).is_some()),
                _ => false,
            };
            let Some(to) = near.iter().take(ROADS_TRIED).copied().find(gets_there) else { continue };
            self.join(day, Place::Node(ends[0]), to, *climbs);
            if let Some(j) = self.joins.last_mut() { j.tries = TO_A_ROAD; }
        }
        let found = ready.into_iter().zip(plans).filter_map(|((before, ends, climbs, ..), plan)| {
            let mut plan = plan?;
            plan.climb_m = plan.climb_m.map(|c| c * climbs);
            Some((before, WayAct::Open { plan: Box::new(plan), ends, owner: Party::Nobody, lanes: 1 }))
        });
        let mut rest = std::mem::take(&mut tray.ways).into_iter();
        let mut taken = 0;
        for (before, act) in found {
            tray.ways.extend(rest.by_ref().take(before - taken));
            taken = before;
            tray.way(SELF, tag::OTHER, act);
        }
        tray.ways.extend(rest);
    }

    pub(crate) fn join_answer(&mut self, answer: &Result<WayDone, WayRefused>, which: u32) {
        if which < BASE { return; }
        let (id, end) = ((which - BASE) / 4, (which - BASE) % 4);
        let Some(j) = self.joins.iter_mut().find(|j| j.id == id) else { return };
        let place = if end == 0 { &mut j.from } else { &mut j.to };
        match (answer, *place) {
            (Ok(WayDone::Node(n)), _) => *place = Place::Node(*n),
            (Ok(WayDone::Two(..)), Place::On(_, spot)) => *place = Place::At(spot),
            // The link has gone or has been cut since: any node near by will do.
            (Err(_), Place::On(_, spot)) => *place = Place::At(spot),
            _ => return,
        }
        // There is news: it can go on tomorrow.
        j.asked = j.asked - 100;
    }
}

/// The node of a place, or the act that makes it one.
fn node_of(look: &Look, tray: &mut Tray, place: &mut Place, which: u32) -> Option<NodeId> {
    match *place {
        Place::Node(n) => Some(n),
        Place::Town(t) => look.board.towns.get(t).filter(|_| prices::stands(look, t)).map(|t| t.node),
        Place::At(spot) => look.ways.nearest(spot),
        Place::New(at, what) => {
            tray.way(SELF, which, WayAct::Node { at, what });
            None
        }
        Place::On(link, at) => {
            tray.way(SELF, which, WayAct::Branch { link, at });
            None
        }
    }
}

/// The track that carts wear between two spots.
pub fn track(look: &Look, from: Spot, to: Spot) -> Option<LinePlan> {
    let kind = roads::cart_kind(look)?;
    // Every metre he goes counts 1, on a way that is there, over open ground and on a ferry: to
    // go it is as much trouble as to tread it out. At nothing, an old road or a ferry would be
    // free however far it led, and the track to the next town went ten times round the bay by
    // boat.
    const GOES_KM: f64 = 1000.0;
    let ask = LineAsk { shuns: Vec::new(), kind, from, via: Vec::new(), to, use_km: GOES_KM, use_m_up: 0.0, reuse: true, most: f64::INFINITY, known: Vec::new() };
    // Nobody pays for it, so nobody's prices matter: carters go where it is easy.
    look.ways.find_line(look.land, look.facts, &ask, &ByFoot::between(look, from, to))
}

/// A bridge between two banks, and none if one would have to go round by somewhere else.
fn bridge(look: &Look, from: Spot, to: Spot) -> Option<LinePlan> {
    let kind = roads::cart_kind(look)?;
    let k = &look.facts.way_kinds[kind];
    // So many go there every day that a metre further round, or an hour at a ford, is worse than any
    // arch: that is why it was built.
    const BUSY_KM: f64 = 1.0e6;
    let ask = LineAsk { shuns: Vec::new(), kind, from, via: Vec::new(), to, use_km: BUSY_KM, use_m_up: 0.0, reuse: false, most: f64::INFINITY, known: [k.bridge, k.viaduct].into_iter().flatten().collect() };
    let plan = look.ways.find_line(look.land, look.facts, &ask, &ByFoot::between(look, from, to))?;
    let arches = plan.pieces.iter().any(|p| matches!(p.what, ways::PieceWhat::Bridge | ways::PieceWhat::Viaduct));
    (arches && plan.length_m < 1.5 * from.far(to) + 10.0).then_some(plan)
}

/// What a carter who breaks a track minds: length, work with the spade, and other people's
/// walls. He goes round a yard and round a row of houses, and down a street if there is one.
struct ByFoot<'a> {
    land: &'a Land,
    day: Day,
    /// Whatever has walls round about, looked up once: what lies within these bounds need not
    /// be asked of the whole country for every square a short track might cross.
    known: Option<(Bounds, Vec<(Bounds, SiteId)>, Vec<(Bounds, StreetId)>)>,
    /// The yards that belong to the station or the quay at one of his ends. A goods yard is there for carts,
    /// and he drives in at its gate and out again.
    own: Vec<SiteId>,
}

impl ByFoot<'_> {
    fn between<'a>(look: &Look<'a>, from: Spot, to: Spot) -> ByFoot<'a> {
        const SHORT_M: f64 = 10_000.0;
        let far = from.far(to);
        let known = (far < SHORT_M).then(|| {
            let around = Bounds::of(&[from, to]).grown(far + 1000.0);
            let sites = look.land.sites_in(&around, look.day).into_iter().filter(|s| !matches!(look.land.sites[*s].what, SiteUse::Way(_))).map(|s| (look.land.sites[s].edge.bounds(), s)).collect();
            let streets = look.land.streets_in(&around, look.day).into_iter().filter(|s| !look.land.streets[*s].houses.is_empty()).map(|s| (Bounds::of(&look.land.streets[s].line.0).grown(PLOTS_M), s)).collect();
            (around, sites, streets)
        });
        let mut own = Vec::new();
        for end in [from, to] {
            let near = |m: f64| look.land.sites_in(&Bounds::of(&[end]).grown(m), look.day);
            let is_stop = |s: &land::Site| matches!(s.what, SiteUse::Station | SiteUse::Harbour);
            let Some(stop) = near(50.0).into_iter().map(|s| &look.land.sites[s]).find(|s| is_stop(s) && s.gate.far(end) < 5.0) else { continue };
            own.extend(near(crate::begin::BESIDE_M).into_iter().filter(|s| { let s = &look.land.sites[*s]; is_stop(s) && s.holder == stop.holder }));
        }
        ByFoot { land: look.land, day: look.day, known, own }
    }
}

/// How far from the middle of a street its houses and gardens begin and end.
const STREET_M: f64 = 5.0;
const PLOTS_M: f64 = 30.0;

impl ways::LinePrices for ByFoot<'_> {
    fn dig(&self, _: RockId) -> f64 { 5.0 }
    fn fill(&self) -> f64 { 3.0 }
    // Where nobody has gone before it is as hard again.
    fn metre(&self, _: WayKindId) -> f64 { 1.0 }
    /// Nobody here builds a bridge, so this is asked of ferries alone: a boat, two landings and
    /// somebody who lives by it. One goes two kilometres round to a ford before there is one, and
    /// along a coast as long as there is any land to go on.
    fn crossing(&self, _: BuildId, _: f64) -> f64 { 2000.0 }
    fn ground(&self, at: Spot) -> Option<f64> {
        // In the measure of the rest: a metre of track is 1, so a yard is as far round as one
        // cares to go.
        const FIELD: f64 = 0.02;
        const GARDENS: f64 = 10.0;
        let here = Bounds { lo: at, hi: at };
        let in_a_yard = |id: &SiteId| { let s = &self.land.sites[*id]; !matches!(s.what, SiteUse::Way(_)) && s.edge.holds(at) && !self.own.contains(id) };
        let known = self.known.as_ref().filter(|k| k.0.holds(at));
        let yard = match known {
            Some((_, sites, _)) => sites.iter().any(|(b, s)| b.holds(at) && in_a_yard(s)),
            None => self.land.sites_in(&here, self.day).iter().any(in_a_yard),
        };
        if yard { return None; }
        let built_on = |id: &StreetId| {
            let s = &self.land.streets[*id];
            !s.houses.is_empty() && s.line.nearest(at).is_some_and(|n| n.2 > STREET_M && n.2 < PLOTS_M)
        };
        let gardens = match known {
            Some((_, _, streets)) => streets.iter().any(|(b, s)| b.holds(at) && built_on(s)),
            None => self.land.streets_in(&here.grown(PLOTS_M), self.day).iter().any(built_on),
        };
        Some(if gardens { GARDENS } else { FIELD })
    }
}
