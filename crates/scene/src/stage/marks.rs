//! What a patch depends on, boiled down to one number. While the number stays, the patch
//! does. Figures go in in steps, for no hedge moves because a field gained a square metre.

use super::dress::stir;
use crate::When;
use crate::fields::plan::field_ha;
use crate::ground::relief::Relief;
use crate::ground::bounds_of;
use crate::woods::stands::{SHADE_YEARS, planted_years};
use crate::{PatchKey, things};
use base::*;
use land::Use;
use record::Sight;
use std::collections::BTreeMap;

/// The number of the step a figure is on, each step so many times as large as the last.
fn step(x: f64, by: f64) -> u64 { if x <= 1.0e-9 { 0 } else { (maths::ln(x) / maths::ln(by)).round() as i64 as u64 ^ 0x5eb } }

/// Everything that decides where things are in a patch.
pub(crate) fn shape(sight: &Sight, relief: &Relief, key: PatchKey, when: When) -> u64 {
    let bounds = bounds_of(key);
    let (land, board) = (&sight.land, &sight.board);
    let mut mark = stir(things::changed(sight, &bounds, when.day), relief.rivers.len() as u64);
    // Trees and climate reach over the edge a little, and nobody sees by how much.
    let close = bounds.grown(100.0);
    let ring = Ring(vec![close.lo, Spot::new(close.hi.x, close.lo.y), close.hi, Spot::new(close.lo.x, close.hi.y)]);
    let (fine, seen_close) = (key.size <= crate::ground::net::LAST_FINE, key.size <= 1);
    let mut laws: BTreeMap<Option<TownId>, bool> = BTreeMap::new();
    for id in land.tracts_in(&ring) {
        let t = &land.tracts[id];
        mark = stir(mark, id.0 as u64);
        if t.is_water() { continue; }
        let parts = if fine { 260.0 } else { 24.0 };
        for h in &t.held {
            mark = stir(mark, (h.what as u64) << 32 | (h.m2 as f64 / t.area_m2.max(1) as f64 * parts).round() as u64);
            // What grows up is looked at again every other year.
            if fine && matches!(h.what, Use::Planted | Use::Idle) { mark = stir(mark, (when.day.years_since(h.since) / 2.0) as i64 as u64); }
        }
        // A month later the stumps are forgotten, and rails go where the wood for them has gone.
        if fine { mark = stir(mark, (board.afield.get(id).map_or(0.0, |a| a.felled.0) as f64 * 10_000.0 / t.area_m2.max(1) as f64 * 40.0).round() as u64); }
        if !fine { mark = stir(mark, (planted_years(t, when.day) >= SHADE_YEARS) as u64); }
        let Some(l) = board.tracts.get(id) else { continue };
        let ha = t.area_m2 as f64 / 10_000.0;
        mark = stir(mark, step(l.timber_m3 as f64 / ha + 1.0, if fine { 1.05 } else { 1.25 }));
        if !fine { continue; }
        mark = stir(mark, field_ha(t, Some(l)).to_bits());
        mark = stir(mark, l.market.map_or(0, |m| m.0 as u64 + 1));
        let open = *laws.entry(l.market).or_insert_with(|| board.effects.to(l.market, "law.common", None).unwrap_or(1.0) > 0.5);
        mark = stir(mark, open as u64);
        if seen_close {
            mark = stir(mark, crate::fields::work::is_felled(sight, id) as u64);
            // Herds are in other fields next month.
            if !l.herds.is_empty() {
                mark = stir(mark, sight.day.month().0 as u64);
                // Some of them graze on what rests of the ploughland.
                mark = stir(mark, crate::fields::work::resting_eighths(sight, id) as u64);
            }
            for (h, heads) in &l.herds { mark = stir(mark, (h.0 as u64) << 32 | (*heads / 4.0) as u64); }
            mark = stir(mark, (l.wild * 10.0) as u64 | ((l.machines > 0.7) as u64) << 8);
        }
    }
    if fine {
        // Ground that was dug, and lakes that were made.
        let dug = land.shaped.iter().enumerate().filter(|(_, s)| s.edge.bounds().grown(60.0).meets(&bounds)).fold(0u64, |m, (i, _)| stir(m, i as u64));
        let lakes = land.lakes.iter().filter(|(_, p)| p.dam.is_some() && p.edge.bounds().meets(&bounds)).fold(0u64, |m, (i, _)| stir(m, i.0 as u64));
        mark = stir(stir(mark, dug), lakes);
        // Gardens reach as far as the town does.
        let wide = bounds.grown(4000.0);
        for (id, t) in board.towns.iter().filter(|(_, t)| t.gone.is_none() && wide.holds(t.middle)) { mark = stir(stir(mark, id.0 as u64), step(t.built_m2 as f64, 1.15)); }
    }
    mark
}
