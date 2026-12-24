//! What a place has to offer a town: a ford, a harbour, two rivers meeting, falling water,
//! ore that shows. And the very spot within a tract where the first houses would stand.

use crate::given::*;
use base::*;
use board::Thing;
use facts::Catalogue;
use land::{Land, ReachEnd, Wet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Why people meet here and not a mile further on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Cause {
    /// Good soil all round.
    Soil,
    Ford,
    Harbour,
    Mouth,
    /// The barges go no further.
    Head,
    Meeting,
    Ore(OreId),
    Mills,
    /// So many kilometres from any other market.
    Far(f32),
    /// The people of a works, and what they need.
    Works(WorksId),
    /// Where the ships of the settlers came in.
    Landing,
    ByHand,
}

impl Cause {
    pub fn said(self) -> Said {
        match self {
            Cause::Soil => Said::new("towns.why.soil"),
            Cause::Ford => Said::new("towns.why.ford"),
            Cause::Harbour => Said::new("towns.why.harbour"),
            Cause::Mouth => Said::new("towns.why.mouth"),
            Cause::Head => Said::new("towns.why.head"),
            Cause::Meeting => Said::new("towns.why.meeting"),
            Cause::Ore(o) => Said::new("towns.why.ore").with(Arg::Ore(o)),
            Cause::Mills => Said::new("towns.why.mills"),
            Cause::Far(km) => Said::new("towns.why.far").with(Arg::Number(km as f64, Unit::Kilometres)),
            Cause::Works(w) => Said::new("towns.why.works").with(Arg::Works(w)),
            Cause::Landing => Said::new("towns.why.landing"),
            Cause::ByHand => Said::new("towns.why.by_hand"),
        }
    }
    /// The same with the name of the river, the bay or the country that made the place, where it
    /// has one: whoever reads it later finds that name on the map.
    pub fn said_at(self, land: &Land, at: Spot) -> Said {
        const BAY_M: f64 = 14_000.0;
        let names = land.names();
        let plain = self.said();
        let word = match self {
            Cause::Ford => "towns.why.ford.of",
            Cause::Mouth => "towns.why.mouth.of",
            Cause::Head => "towns.why.head.of",
            Cause::Meeting => "towns.why.meeting.of",
            Cause::Mills => "towns.why.mills.of",
            Cause::Harbour => "towns.why.harbour.of",
            Cause::Landing => "towns.why.landing.of",
            Cause::Soil => "towns.why.soil.of",
            _ => return plain,
        };
        let name = match self {
            Cause::Harbour | Cause::Landing => names.all.iter().filter(|l| l.kind == land::name::LieKind::Bay).map(|l| (l.at.iter().map(|s| s.far(at)).fold(f64::INFINITY, f64::min) - l.km * 500.0, l)).filter(|l| l.0 < BAY_M).min_by(|a, b| a.0.total_cmp(&b.0)).map(|l| &l.1.name),
            Cause::Soil => land.tract_at(at).and_then(|t| names.country(land, t)).map(|l| &l.name),
            _ => land.river_from(at).filter(|r| r.1 < 2000.0).and_then(|r| names.river(r.0)).map(|l| &l.name),
        };
        match name { Some(n) => Said::new(word).with(Arg::Name(n.clone())), None => plain }
    }
    /// What it can be pointed at with, beside the town.
    pub fn thing(self) -> Option<Thing> {
        match self {
            Cause::Works(w) => Some(Thing::Works(w)),
            _ => None,
        }
    }
}

/// How much of each a tract has, from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place {
    pub ford: f64,
    pub harbour: f64,
    pub mouth: f64,
    pub head: f64,
    pub meeting: f64,
    pub ore: Option<OreId>,
    pub mills: f64,
}

impl Place {
    fn parts(&self, g: &Givens) -> [(Cause, f64); 7] {
        [
            (Cause::Ford, self.ford * g.get(&PULL_FORD)),
            (Cause::Harbour, self.harbour * g.get(&PULL_HARBOUR)),
            (Cause::Mouth, self.mouth * g.get(&PULL_MOUTH)),
            (Cause::Head, self.head * g.get(&PULL_HEAD)),
            (Cause::Meeting, self.meeting * g.get(&PULL_MEETING)),
            (Cause::Ore(self.ore.unwrap_or(OreId(0))), if self.ore.is_some() { g.get(&PULL_ORE) } else { 0.0 }),
            (Cause::Mills, self.mills * g.get(&PULL_MILLS)),
        ]
    }
    /// How much more a town here is worth than one on plain farmland. Causes add up.
    pub fn pull(&self, g: &Givens) -> f64 { self.parts(g).iter().map(|p| p.1).sum() }
    /// The cause that counts most, if any does.
    pub fn best(&self, g: &Givens) -> Option<(Cause, f64)> {
        let mut best: Option<(Cause, f64)> = None;
        for p in self.parts(g) {
            if p.1 > 0.0 && best.is_none_or(|b| p.1 > b.1) { best = Some(p); }
        }
        best
    }
}

/// How deep a river stands when it is lowest, if `deep_m` is how deep it is when highest.
fn low_m(r: &land::Reach) -> f64 {
    let (lo, hi) = r.flow.iter().fold((f32::MAX, 0.0f32), |(a, b), f| (a.min(*f), b.max(*f)));
    if hi <= 0.0 { return 0.0; }
    // Manning again: depth goes with the flow to the power of three fifths.
    r.deep_m as f64 * maths::pow((lo.max(0.0) / hi) as f64, 0.6)
}

/// Does it carry a laden barge? The same measure as the land's own.
pub(crate) fn boats(r: &land::Reach) -> bool {
    r.deep_m as f64 >= lands("BOATS_DEEP_M", 1.0) && r.wide_m as f64 >= lands("BOATS_WIDE_M", 9.0)
}

/// A number that the land goes by. It is read from the land's own list, so that there is
/// one figure and not two.
pub(crate) fn lands(name: &str, usual: f64) -> f64 {
    land::GIVENS.iter().find(|g| g.key.rsplit("::").next() == Some(name)).map_or(usual, |g| g.value)
}

/// Deeper than this nobody wades with a loaded cart.
const WADES_M: f64 = 0.9;

/// One thing that a river or an ore gives to the spot where it is, and how much of it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Gift { Mouth(f64), Head(f64), Meeting(f64), Ford(f64), Mills(f64), Ore(OreId) }

impl Gift {
    fn to(self, p: &mut Place) {
        match self {
            Gift::Mouth(x) => p.mouth = p.mouth.max(x),
            Gift::Head(x) => p.head = p.head.max(x),
            Gift::Meeting(x) => p.meeting = p.meeting.max(x),
            Gift::Ford(x) => p.ford = p.ford.max(x),
            Gift::Mills(x) => p.mills = p.mills.max(x),
            Gift::Ore(o) => p.ore = Some(o),
        }
    }
}

/// Everything rivers and ores have to offer, by the tract it lies in. Harbours are looked
/// for apart, since that takes looking about.
pub(crate) fn offers(land: &Land, all: &Catalogue) -> BTreeMap<TractId, Place> {
    let mut out: BTreeMap<TractId, Place> = BTreeMap::new();
    for (s, gift) in gifts(land, all) { if let Some(t) = land.tract_at(s) { gift.to(out.entry(t).or_default()); } }
    out
}

/// The same for whoever asks of one tract and then of another, year after year. Rivers and ores
/// stay where they are, and only tracts are cut: so what is given is kept by the tract of the first
/// day, and whoever asks looks which of it lies in his piece.
#[derive(Clone, Debug, Default)]
pub(crate) struct Offers { by: BTreeMap<TractId, Vec<(Spot, Gift)>>, beds: usize }

impl Offers {
    pub fn of(land: &Land, all: &Catalogue) -> Offers {
        let mut by: BTreeMap<TractId, Vec<(Spot, Gift)>> = BTreeMap::new();
        for (s, gift) in gifts(land, all) { if let Some(t) = land.tract_at(s) { by.entry(first(land, t)).or_default().push((s, gift)); } }
        Offers { by, beds: land.beds.len() }
    }
    /// A player can lay ore where there was none.
    pub fn is_for(&self, land: &Land) -> bool { self.beds == land.beds.len() && !self.by.is_empty() }
    pub fn to(&self, land: &Land, tract: TractId) -> Place {
        let mut p = Place::default();
        for (s, gift) in self.by.get(&first(land, tract)).into_iter().flatten() { if land.tract_at(*s) == Some(tract) { gift.to(&mut p); } }
        p
    }
}

/// The tract of the first day that a piece was cut from.
fn first(land: &Land, mut tract: TractId) -> TractId {
    while let Some(from) = land.tracts[tract].from { tract = from; }
    tract
}

/// All of it, spot by spot.
fn gifts(land: &Land, all: &Catalogue) -> Vec<(Spot, Gift)> {
    let mut out: Vec<(Spot, Gift)> = Vec::new();
    let mut at = |s: Option<Spot>, gift: Gift| out.extend(s.map(|s| (s, gift)));
    let mut ups: Vec<Vec<ReachId>> = vec![Vec::new(); land.reaches.len()];
    for (id, r) in land.reaches.iter() {
        if let Some(d) = r.down { if let Some(u) = ups.get_mut(d.index()) { u.push(id); } }
    }
    for (id, r) in land.reaches.iter() {
        let long = r.line.length_m();
        let along = |m: f64| r.line.at(m.clamp(0.0, long)).map(|x| x.0);
        let flow = r.flow.iter().map(|f| *f as f64).sum::<f64>() / 12.0;
        if r.ends == ReachEnd::Sea {
            at(along(long - 400.0), Gift::Mouth(maths::ease(3.0, 60.0, flow)));
        }
        let above = &ups[id.index()];
        if boats(r) && !above.is_empty() && !above.iter().any(|u| boats(&land.reaches[*u])) {
            at(along(100.0), Gift::Head(maths::ease(2.0, 40.0, flow)));
        }
        if let Some(other) = above.iter().map(|u| land.reaches[*u].wide_m).filter(|w| *w >= 8.0).min_by(|a, b| a.total_cmp(b)) {
            if above.len() > 1 {
                at(r.line.0.first().copied(), Gift::Meeting(maths::ease(8.0, 45.0, other as f64)));
            }
        }
        if r.wide_m >= 12.0 && low_m(r) <= WADES_M {
            // The last place where one can wade is worth most: below it everybody has to
            // come here.
            let lowest = r.down.is_none_or(|d| low_m(&land.reaches[d]) > WADES_M);
            let (m, worth) = if lowest { (long - 200.0, 1.0) } else { (long / 2.0, 0.4) };
            let wide = maths::ease(8.0, 40.0, r.wide_m as f64);
            at(along(m), Gift::Ford(worth * wide));
        }
        // Kilowatts in a kilometre of river, as a wheel could take them.
        let kw = 9.81 * flow * r.fall_m as f64 / (long / 1000.0).max(0.1);
        let mills = maths::ease(8.0, 150.0, kw);
        if mills > 0.0 {
            let mut m = 500.0;
            while m < long {
                at(along(m), Gift::Mills(mills));
                m += 1500.0;
            }
        }
    }
    for (_, l) in land.beds.iter() {
        if !l.bed.shows || !all.ores.get(l.bed.ore).is_some_and(|o| o.key_ground) { continue; }
        let ore = l.bed.ore;
        at(Some(l.edge.middle()), Gift::Ore(ore));
    }
    out
}

/// How well a shore shelters ships: water close by, and land beyond it in most directions.
pub(crate) fn harbour(land: &Land, at: Spot) -> f64 {
    const LOOKS: usize = 16;
    let sea = |s: Spot| land.under(s).is_some_and(|u| matches!(u.wet, Wet::Sea | Wet::Lake(_)));
    let (mut wet, mut open) = (0u32, 0u32);
    for k in 0..LOOKS {
        let angle = maths::TAU * k as f64 / LOOKS as f64;
        if !sea(at.step(angle, 500.0)) && !sea(at.step(angle, 900.0)) { continue; }
        wet += 1;
        if [2000.0, 4000.0, 8000.0].iter().all(|m| sea(at.step(angle, *m))) { open += 1; }
    }
    if wet == 0 { return 0.0; }
    let shut = 1.0 - open as f64 / wet as f64;
    // An open beach still takes a boat on a calm day.
    0.2 + 0.8 * shut
}

/// The nearest water one could tie a boat to: where, and which way it lies.
pub(crate) fn shore_from(land: &Land, at: Spot, within_m: f64) -> Option<(Spot, f64)> {
    const LOOKS: usize = 24;
    let mut far = 60.0;
    while far <= within_m {
        for k in 0..LOOKS {
            let angle = maths::TAU * k as f64 / LOOKS as f64;
            let s = at.step(angle, far);
            if land.under(s).is_some_and(|u| matches!(u.wet, Wet::Sea | Wet::Lake(_))) { return Some((s, angle)); }
        }
        far += 60.0;
    }
    None
}

/// Where in a tract the market place would lie: dry, as level as can be, and by the water
/// if water is the reason.
pub(crate) fn stand(land: &Land, tract: TractId, cause: Cause) -> Spot {
    let t = &land.tracts[tract];
    let mut looks: Vec<(Spot, f64)> = vec![(t.middle, 0.0)];
    for (m, off) in [(250.0, 0.002), (450.0, 0.004)] {
        for k in 0..8 { looks.push((t.middle.step(maths::TAU * k as f64 / 8.0, m), off)); }
    }
    let by_river = matches!(cause, Cause::Ford | Cause::Head | Cause::Meeting | Cause::Mouth | Cause::Mills);
    if by_river {
        if let Some((r, _)) = land.river_from(t.middle) {
            let r = &land.reaches[r];
            if let Some((_, along, _)) = r.line.nearest(t.middle) {
                let shift: &[f64] = if cause == Cause::Mouth { &[300.0, 0.0, -300.0] } else { &[0.0, 200.0, -200.0] };
                for s in shift {
                    let Some((on, angle)) = r.line.at((along + s).max(0.0)) else { continue };
                    for side in [1.0, -1.0] {
                        // Above the highest water, and near enough to fetch a bucket.
                        looks.push((on.step(angle + side * maths::PI / 2.0, r.wide_m as f64 / 2.0 + 70.0), -0.08));
                    }
                }
            }
        }
    }
    if matches!(cause, Cause::Harbour | Cause::Mouth | Cause::Landing) {
        if let Some((s, angle)) = shore_from(land, t.middle, 3000.0) {
            for back in [90.0, 160.0] { looks.push((s.step(angle + maths::PI, back), -0.12)); }
        }
    }
    let mut best: Option<(f64, Spot)> = None;
    for (s, off) in looks {
        let Some(u) = land.under(s) else { continue };
        if u.wet != Wet::Dry { continue; }
        let worth = u.slope as f64 + off + if u.tract == tract { 0.0 } else { 0.03 };
        if best.is_none_or(|b| worth < b.0) { best = Some((worth, s)); }
    }
    best.map_or(t.middle, |b| b.1)
}

/// Does a boat come close enough to unload in the town?
pub(crate) fn has_landing(land: &Land, at: Spot) -> bool { land.boats_within(at, 400.0).is_some() }
