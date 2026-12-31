//! What stands in an old country takes a year's mending to go on standing: for the plan of its
//! first day ([`board::TownYear`]). The same sums by which the menders later ask each owner.

use crate::bill::{Stage, put, wear};
use base::*;
use board::{Look, Opening, Takes};
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Goods and hours a year for the houses and halls of each town and its villages.
pub fn usual(look: &Look, opening: &Opening) -> Vec<Takes> {
    let all = look.facts;
    let houses = |build: BuildId, count: f64, storeys: u8, wears: &mut BTreeMap<BuildId, Option<Stage>>, town: TownId, out: &mut Takes, times: f64| {
        let b = &all.builds[build];
        let mean = (b.storeys[0].max(1) as f64 + b.storeys[1].max(b.storeys[0]).max(1) as f64) / 2.0;
        let size = count * storeys.max(1) as f64 / mean * times;
        let Some(one) = wears.entry(build).or_insert_with(|| wear(look, town, build, 1.0, false, look.given(&cost::WAITING))) else { return };
        for (g, n) in &one.goods { put(&mut out.goods, *g, ByYear::of(n * size)); }
        for (t, h) in &one.hours { put(&mut out.hours, *t, ByYear::of(h * size)); }
    };
    opening
        .towns
        .par_iter()
        .enumerate()
        .map(|(n, first)| {
            let (town, mut out) = (TownId::new(n), Takes::default());
            // Some kinds of houses in hundreds of streets.
            let mut wears = BTreeMap::new();
            // The houses of its villages are not drawn yet. They have as many rooms a head. On new land those who farm have put up
            // cabins on their ground, and keep those up with their own hands.
            let times = if opening.beginning.start == board::Start::NewLand { 1.0 } else { (first.people + first.country_people) as f64 / (first.people as f64).max(1.0) };
            for s in &first.streets {
                for h in &s.houses { houses(h.build, h.count as f64, h.storeys, &mut wears, town, &mut out, times); }
            }
            // What inns and stages take is counted with their work.
            for k in first.kept.iter().filter(|k| !matches!(all.builds[k.what].kind, facts::BuildKind::Shop | facts::BuildKind::Office)) {
                let b = &all.builds[k.what];
                let size = (k.edge.area_m2() / (b.floor_m2 + b.yard_m2).max(1.0)).clamp(b.sizes[0], b.sizes[1].max(b.sizes[0]));
                let Some(one) = wear(look, town, k.what, size, false, look.given(&cost::PUBLIC_WAITS)) else { continue };
                for (g, n) in one.goods { put(&mut out.goods, g, ByYear::of(n)); }
                for (t, h) in one.hours { put(&mut out.hours, t, ByYear::of(h)); }
            }
            let hours: Vec<(TradeId, f64)> = out.hours.iter().map(|(t, h)| (*t, h.0)).collect();
            if let Some((g, n)) = all.kit_worn(&hours) { put(&mut out.goods, g, ByYear::of(n)); }
            out
        })
        .collect()
}
