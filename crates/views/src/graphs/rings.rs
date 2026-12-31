//! The graph outward from a town: rent and the use of the land by distance from the
//! market. It is the picture in the book that gave the game its name.
//!
//! Von Thünen's plain was even, so his rings were round. Here a river or a railway pulls
//! them out of shape. To show by how much, every crop, herd and wood is told twice: how far
//! from the market it is grown in kilometres, and in pounds to bring a tonne there. Where a
//! crop is strewn over many kilometres but over few pounds, it lies along a road.

use super::{Asking, Plotted, named};
use base::*;
use board::Thing;
use land::Use;
use std::collections::BTreeMap;

/// Rings in the picture.
const RINGS: usize = 24;

/// One kind of growing: at how many kilometres and pounds a tonne, on how many hectares.
#[derive(Default)]
struct Where { spots: Vec<(f32, f32, f32)> }

pub(super) fn outward(ask: &Asking) -> Plotted {
    let sight = ask.sight;
    let Some(town) = ask.town() else { return Plotted::default() };
    let Some(line) = sight.board.towns.get(town) else { return Plotted::default() };
    // The land that sells here, with how far it lies as the crow flies.
    let mine: Vec<(TractId, f32)> = sight
        .land
        .in_use()
        .filter(|(id, t)| !t.is_water() && sight.board.tracts.get(*id).is_some_and(|l| l.market == Some(town)))
        .map(|(id, t)| (id, (line.middle.far(t.middle) / 1000.0) as f32))
        .collect();
    if mine.is_empty() { return Plotted::default(); }
    // Out to where all but the last few tracts lie: one farm behind a mountain would press
    // the rest together.
    let far = crate::ends::of_values(mine.iter().map(|m| m.1), false, 0.01).map_or(1.0, |e| e.1).max(1.0);
    let wide = far / RINGS as f32;

    let mut rings: Vec<(f64, f64, BTreeMap<Use, f64>)> = vec![(0.0, 0.0, BTreeMap::new()); RINGS];
    let mut kinds: BTreeMap<Grown, Where> = BTreeMap::new();
    let mut out = Plotted { unit: Some(Unit::PoundsAHectare), across: Some(Unit::Kilometres), ..Plotted::default() };
    for (id, km) in &mine {
        let (t, l) = (&sight.land.tracts[*id], &sight.board.tracts[*id]);
        let ring = &mut rings[((km / wide) as usize).min(RINGS - 1)];
        let m2 = t.area_m2 as f64;
        ring.0 += l.rent.to_f64().0 * m2;
        ring.1 += m2;
        for h in t.held.iter().filter(|h| h.what != Use::Water) { *ring.2.entry(h.what).or_default() += h.m2 as f64; }
        let mut put = |what: Grown, ha: f32| if ha > 0.0 { kinds.entry(what).or_default().spots.push((*km, l.reach, ha)); };
        for (crop, ha) in &l.crops { put(Grown::Crop(*crop), *ha); }
        // A herd has no hectares of its own: the grass of the tract is shared out by what the
        // herds on it eat.
        let grass = (t.m2_of(Use::Meadow) + t.m2_of(Use::Pasture) + t.m2_of(Use::Common)) as f32 / 1e4;
        let eats = |h: &(HerdId, f32)| h.1 * sight.facts.herds.get(h.0).map_or(0.0, |k| (k.eats_t * k.grass) as f32);
        let all: f32 = l.herds.iter().map(eats).sum();
        for h in &l.herds { if all > 0.0 { put(Grown::Herd(h.0), grass * eats(h) / all); } }
        put(Grown::Wood, (t.m2_of(Use::Wood) + t.m2_of(Use::Planted)) as f32 / 1e4);
        // A dot for each tract that pays rent: how far its rent strays from that of its ring.
        if l.rent.is_some() {
            out.dots.push((named(Arg::Tract(*id)), *km, l.rent.0, (m2 / 1e4) as f32));
            out.dot_of.push(Some(Thing::Tract(*id)));
        }
    }
    for (i, (rent, m2, uses)) in rings.into_iter().enumerate() {
        if m2 <= 0.0 { continue; }
        let all: f64 = uses.values().sum::<f64>().max(1.0);
        out.outward.push(((i as f32 + 0.5) * wide, (rent / m2) as f32, uses.into_iter().map(|(u, v)| (u, (v / all) as f32)).collect()));
    }

    // From the innermost ring to the outermost, by where the middle hectare of each lies.
    let mut bars: Vec<(Said, Option<Thing>, Vec<f32>)> = kinds
        .into_iter()
        .filter_map(|(what, w)| {
            let (km, pounds) = (spread(&w.spots, |s| s.0)?, spread(&w.spots, |s| s.1)?);
            let ha: f32 = w.spots.iter().map(|s| s.2).sum();
            let (name, of) = what.name(ask);
            Some((name, of, vec![km[0], km[1], km[2], pounds[0], pounds[1], pounds[2], ha]))
        })
        .collect();
    bars.sort_by(|a, b| a.2[1].total_cmp(&b.2[1]));
    for (name, of, row) in bars {
        out.bars.push((name, row));
        out.bar_of.push(of);
    }
    out.columns = ["graph.ring.km_from", "graph.ring.km_middle", "graph.ring.km_to", "graph.ring.pounds_from", "graph.ring.pounds_middle", "graph.ring.pounds_to", "graph.ring.hectares"].map(Said::new).to_vec();
    out
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Grown { Crop(CropId), Herd(HerdId), Wood }

impl Grown {
    /// A crop is called by what it gives, so that the name leads to the good.
    fn name(self, ask: &Asking) -> (Said, Option<Thing>) {
        let all = &ask.sight.facts;
        let good = match self {
            Grown::Crop(c) => all.crops.get(c).and_then(|c| c.gives.first()).map(|g| g.0),
            Grown::Herd(h) => all.herds.get(h).map(|h| h.good),
            Grown::Wood => None,
        };
        good.map_or_else(|| (Said::new("view.use.wood"), None), |g| (named(Arg::Good(g)), Some(Thing::Good(g))))
    }
}

/// Where the first tenth, the middle and the last tenth of the hectares lie.
fn spread(spots: &[(f32, f32, f32)], of: impl Fn(&(f32, f32, f32)) -> f32) -> Option<[f32; 3]> {
    let mut rows: Vec<(f32, f32)> = spots.iter().map(|s| (of(s), s.2)).collect();
    rows.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let all: f32 = rows.iter().map(|r| r.1).sum();
    let at = |share: f32| {
        let mut sum = 0.0;
        rows.iter().find(|r| {
            sum += r.1;
            sum >= all * share
        })
        .map(|r| r.0)
    };
    Some([at(0.1)?, at(0.5)?, at(0.9)?])
}
