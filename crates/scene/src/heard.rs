//! What is heard (design page 16, "Sound"): how much of what is in view, and how near.
//!
//! The view is looked over at some spots of the window, and each tells what lies there. What
//! is nearer counts for more, because it is louder.

use crate::ground::sky::{FARMS, share};
use crate::pick::aim::Aim;
use crate::water::by_month;
use crate::woods::stands::stock;
use crate::{Eye, Heard, Stage};
use base::*;
use board::{ProjectState, WorksState};
use facts::Medium;
use glam::dvec3;
use land::Use;
use record::Sight;
use std::collections::BTreeMap;

/// Spots looked at, across and down.
const LOOKS: [i32; 2] = [9, 6];

pub(crate) fn heard(stage: &Stage, sight: &Sight, eye: &Eye) -> Heard {
    let (land, board) = (&sight.land, &sight.board);
    let hills = stage.inside.hills as f64;
    let ground = land.height(Spot::from_m(eye.at[0], eye.at[1])) as f64 * hills;
    let aim = Aim::of(eye, ground);
    let far = eye.far.max(1.0);
    let season = stage.inside.season().unwrap_or(sight.day.of_year() as f32 / 365.0);

    // In the south spring comes half a year later, and the birds with it.
    let north = if land.region.middle.lat < 0.0 { (season + 0.5).fract() } else { season };

    let mut out = Heard { year: sight.day.year(), season: north, ..Heard::default() };
    // A street at a hundred metres is loud; at a hundred kilometres one hears the wind.
    out.height = (maths::log10(far / 80.0) / 3.5).clamp(0.0, 1.0) as f32;

    let mut all = 0.0f32;
    let mut stocks: BTreeMap<TractId, f32> = BTreeMap::new();
    for j in 0..LOOKS[1] {
        for i in 0..LOOKS[0] {
            let way = aim.toward([(i as f32 + 0.5) / LOOKS[0] as f32, (j as f32 + 0.5) / LOOKS[1] as f32]);
            if way.y > -0.02 { continue; }
            let t = (aim.stands.y - ground) / -way.y;
            if t > far * 6.0 { continue; }
            let p = aim.stands + way * t;
            let much = (far / t.max(far * 0.3)).min(1.5) as f32;
            all += much;
            let at = Spot::from_m(p.x, p.z);
            let Some(id) = land.tract_at(at) else {
                // Beyond the region lies the sea.
                out.sea += much;
                continue;
            };
            let tract = &land.tracts[id];
            if tract.is_water() {
                if tract.by_sea { out.sea += much } else { out.river += much * 0.5 }
                continue;
            }
            let trees = *stocks.entry(id).or_insert_with(|| stock(&sight.facts, tract, board.tracts.get(id)).share);
            out.woods += much * trees;
            out.fields += much * share(tract, &FARMS);
            out.town += much * share(tract, &[Use::Town, Use::Site]);
            if let Some((_, off)) = land.river_from(at) { out.river += much * (1.0 - off as f32 / 250.0).clamp(0.0, 1.0); }
            let month = season * 12.0;
            out.rain += much * ((by_month(&tract.rain_mm, month) - 25.0) / 150.0).clamp(0.0, 1.0) * if by_month(&tract.warmth_c, month) > 1.0 { 1.0 } else { 0.0 };
            // Warm is where even the coldest month is mild: from ten degrees on a little, from
            // eighteen altogether.
            let coldest = tract.warmth_c.iter().copied().fold(f32::INFINITY, f32::min);
            out.warm += much * ((coldest - 10.0) / 8.0).clamp(0.0, 1.0);
            // It blows over open and high ground.
            out.wind += much * (0.25 + tract.height_m / 1500.0 + 0.3 * (1.0 - trees)).clamp(0.0, 1.0);
        }
    }
    if all > 0.0 { for s in [&mut out.woods, &mut out.fields, &mut out.town, &mut out.sea, &mut out.river, &mut out.rain, &mut out.wind, &mut out.warm] { *s = (*s / all).clamp(0.0, 1.0); } }
    out.wind = out.wind.max(out.height * 0.7);

    // How loud something is that stands at a spot: nought out of view and far away.
    let loud = |at: Spot, carries_m: f64| -> f32 {
        let (x, y) = at.m();
        // Most of a region is out of earshot, and is not asked for its height.
        if maths::hypot(x - aim.stands.x, y - aim.stands.z) > carries_m * 6.0 { return 0.0; }
        let p = dvec3(x, land.height(at) as f64 * hills, y);
        let off = (p - aim.stands).length();
        if off > carries_m * 6.0 { return 0.0; }
        let seen = aim.on_window(p).is_some_and(|(w, _)| (-0.1..=1.1).contains(&w[0]) && (-0.1..=1.1).contains(&w[1]));
        let near = (carries_m / (carries_m + off)) as f32;
        near * near * if seen { 1.0 } else { 0.35 }
    };
    let mut trades: BTreeMap<GoodId, f32> = BTreeMap::new();
    for (_, w) in board.works.iter() {
        // One that is closed is silent.
        if !matches!(w.state, WorksState::Running | WorksState::Slack) { continue; }
        // A workshop without a yard of its own is somewhere in the streets of its town.
        let Some(at) = w.site.and_then(|s| land.sites.get(s)).map(|s| s.gate).or_else(|| board.towns.get(w.town).map(|t| t.middle)) else { continue };
        let Some(good) = w.makes.first().and_then(|m| sight.facts.recipes.get(m.recipe)).and_then(|r| r.makes.first()).map(|m| m.0) else { continue };
        let much = loud(at, 900.0) * (w.hands / 60.0).sqrt().min(2.0) * (0.3 + 0.7 * w.busy.clamp(0.0, 1.0));
        if much > 0.01 { *trades.entry(good).or_default() += much; }
    }
    out.works = trades.into_iter().map(|(g, m)| (g, m.min(1.0))).collect();
    out.works.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out.works.truncate(6);

    for (_, p) in board.projects.iter() {
        if p.state != ProjectState::Rising { continue; }
        let at = p.site.and_then(|s| land.sites.get(s)).map(|s| s.gate).or_else(|| board.towns.get(p.town).map(|t| t.middle));
        if let Some(at) = at { out.building += loud(at, 500.0) * (p.hands / 20.0).sqrt().min(1.0); }
    }
    for (_, t) in board.towns_alive().filter(|(_, t)| t.harbour) { out.harbour += loud(t.middle, 1500.0); }
    if far < 30_000.0 {
        let view = base::geo::Bounds::of(&[Spot::from_m(eye.at[0], eye.at[1])]).grown((far * 1.5).min(12_000.0));
        for l in sight.ways.links_in(&view, sight.day) {
            let l = &sight.ways.links[l];
            if sight.facts.way_kinds.get(l.kind).is_none_or(|k| k.medium != Medium::Rail) { continue; }
            let busy = ((l.tonnes[0] + l.tonnes[1] + (l.people[0] + l.people[1]) * 0.1) / 2000.0).clamp(0.05, 1.0);
            let Some((at, _, _)) = l.line.nearest(Spot::from_m(eye.at[0], eye.at[1])) else { continue };
            out.trains = out.trains.max(loud(at, 1200.0) * busy);
        }
    }
    out.building = out.building.min(1.0);
    out.harbour = out.harbour.min(1.0);
    out
}
