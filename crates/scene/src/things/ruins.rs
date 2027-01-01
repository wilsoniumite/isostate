//! What is left when the walls are down and the ground was given back: a flooded pit, a
//! green tip, the walls of an engine house, a floor in the grass. After some decades nobody
//! can tell.

use super::around::{Around, all_of};
use super::index::Here;
use super::put::*;
use super::given;
use super::seen;
use crate::GroundInk;
use crate::inner::Bench;
use base::*;
use board::Thing;
use kit::{Detail, Ink, MinePart, PieceWhat};
use land::{HeapPlace, Site, SiteUse};

pub(super) fn put(b: &mut Bench, here: &Here) {
    let land = &here.sight.land;
    heaps(b, here);
    for (id, around) in &here.ix.left {
        if !around.meets(&b.bounds) { continue; }
        let site = &land.sites[*id];
        let Some(gone) = site.gone else { continue };
        // Whoever built there since has cleared it.
        let near = Around::of(here, around);
        if near.yards.iter().any(|y| y.1.overlaps(&site.edge)) || !near.is_free(here.sight, site.edge.middle(), site.gate.toward(site.edge.middle(), 0.4), &all_of) { continue; }
        let age = (here.year - gone.year()).max(0) as f64;
        match site.what {
            // What the villages dug was filled with rubbish before the fence went. The ground was no works'.
            SiteUse::Pit if !matches!(site.holder, Party::Works(_) | Party::Project(_)) => floor_in_the_grass(b, *id, site, age, false),
            SiteUse::Pit => flooded(b, site),
            SiteUse::Mine | SiteUse::Tip => shaft(b, *id, site, age),
            _ => floor_in_the_grass(b, *id, site, age, true),
        }
    }
}

/// What lies behind a town or on the spot where something was given up, as large as it is and of the colour of what is most
/// of it. The tips of mines stand with their mines.
fn heaps(b: &mut Bench, here: &Here) {
    let (land, facts) = (&here.sight.land, &here.sight.facts);
    for (id, h) in land.heaps.iter() {
        if matches!(h.place, HeapPlace::Works(_) | HeapPlace::Bank(_)) { continue; }
        let tonnes = h.tonnes(&|g| facts.goods[g].weight_t);
        if tonnes < 20.0 { continue; }
        let steep = given::TIP_STEEP.value;
        // By steps, so that a week's ashes draw nothing anew. Several beside one another rather than one like a hill.
        // Of a town's rubbish only what its own streets threw away lies here; the villages have theirs behind their barns.
        let towns_own = match h.place {
            HeapPlace::Town(t) => here.sight.board.towns.get(t).map_or(1.0, |t| t.people as f64 / (t.people as f64 + t.country as f64).max(1.0)),
            _ => 1.0,
        };
        let left = seen::steps(tonnes * towns_own / 1.4);
        let own = luck(h.key, "a heap");
        let most = h.stuffs.iter().zip(facts.stuffs.all.rows()).max_by(|a, b| a.0.total_cmp(b.0)).map_or("", |x| x.1.name.as_str());
        let ink = match most {
            "ash" | "dung" | "food" | "clay" => Ink::Mud,
            "brick" => Ink::RedBrick,
            "stone" | "limestone" | "lime" => Ink::GreyStone,
            "coal" | "slag" => Ink::Coal,
            "rust" | "iron" => Ink::Ore,
            "sand" | "glass" => Ink::Sand,
            _ => Ink::Gravel,
        };
        let largest = (left / (0.3 * steep)).cbrt().clamp(2.0, 26.0);
        let whole = geo::Bounds::of(&[0, 1, 2, 3].map(|k| h.at.step(maths::TAU * k as f64 / 4.0, 4.0 * largest * LARGE)));
        // One that lies in the next patch may keep a garden away that reaches into this one.
        if !whole.grown(70.0).meets(&b.bounds) { continue; }
        // Not on a road and not in a yard: where there is no room for a large one there are several small ones, further round.
        let near = Around::of(here, &whole);
        let mut lie: Vec<(Spot, f64)> = Vec::new();
        let mut rest = left;
        for wide in [largest, 0.6 * largest, 0.35 * largest].into_iter().filter(|w| *w >= 2.0) {
            let ring = |at: Spot| Ring((0..8).map(|i| at.step(maths::TAU * i as f64 / 8.0, wide * LARGE / 2.0)).collect());
            let spots = std::iter::once(h.at).chain((1..40).map(|k| h.at.step(k as f64 * maths::TAU * 0.381_966 + maths::TAU * own.unit(), 0.62 * wide * LARGE * (k as f64).sqrt())));
            for at in spots {
                if rest <= 0.0 || lie.len() >= 8 { break; }
                if lie.iter().any(|l| l.0.far(at) < 0.42 * (l.1 + wide) * LARGE) { continue; }
                if !near.is_free_ring(here.sight, &ring(at), &all_of) || !land.tract_at(at).is_some_and(|t| !land.tracts[t].is_water()) { continue; }
                rest -= 0.3 * steep * wide * wide * wide;
                lie.push((at, wide));
            }
        }
        for (n, (at, wide)) in lie.into_iter().enumerate() {
            let foot = Ring((0..8).map(|i| at.step(maths::TAU * i as f64 / 8.0, wide * LARGE / 2.0)).collect());
            b.tipped.push(foot.clone());
            if !touches(b, &foot.0) { continue; }
            b.taken.push((foot, GroundInk::Scree));
            let own = own.nth(n as i64);
            Item::new(PieceWhat::Heap { ink, wide: dm(wide, 2.0) }, at, own.between(0.0, maths::TAU), Thing::Heap(id)).turn(turn_of(own)).put(b);
        }
    }
}

/// A round of water with steep sides, a little below the land.
fn flooded(b: &mut Bench, site: &Site) {
    let middle = site.edge.middle();
    let own = luck(site.key, "an old pit");
    let half = (site.edge.area_m2() / maths::PI).sqrt() * 0.72;
    if half < 5.0 { return; }
    let ring = |by: f64| -> Vec<Spot> {
        (0..16).map(|i| {
            let at = middle.step(maths::TAU * i as f64 / 16.0, half * by * own.nth(i).between(0.82, 1.0));
            if site.edge.holds(at) { at } else { middle.toward(at, 0.7) }
        }).collect()
    };
    let (rim, water) = (ring(1.0), ring(0.84));
    b.taken.push((Ring(rim.clone()), GroundInk::Lake));
    if !touches(b, &rim) { return; }
    let low = rim.iter().map(|s| b.ground(*s)).fold(f32::MAX, f32::min);
    let tract = tract_of(b, middle);
    between(b, &rim, low, &water, low - 3.5, GroundInk::Scree, tract);
    round_floor(b, middle, &water, low - 3.2, GroundInk::Lake, tract);
}

/// A tip that birches have taken, and four walls beside it.
fn shaft(b: &mut Bench, id: SiteId, site: &Site, age: f64) {
    let own = luck(site.key, "an old mine");
    let of = Thing::Site(id);
    let middle = site.edge.middle();
    let wide = (site.edge.area_m2().sqrt() * 0.4 / LARGE).clamp(6.0, 60.0);
    let tip = middle.toward(site.edge.0[own.below(site.edge.0.len() as u64) as usize], 0.35);
    let ring = |at: Spot, r: f64| Ring((0..8).map(|i| at.step(maths::TAU * i as f64 / 8.0, r)).collect());
    b.taken.push((ring(tip, wide * LARGE / 2.0), if age > given::TIP_GREEN.value { GroundInk::Spoil } else { GroundInk::Scree }));
    Item::new(PieceWhat::Mine(MinePart::Tip { wide: dm(wide, 2.0), tall: dm(wide * given::TIP_STEEP.value, 1.0), green: age > given::TIP_GREEN.value }), tip, 0.0, of).turn(turn_of(own)).put(b);
    let walls = site.gate.toward(middle, 0.5);
    if walls.far(tip) > wide * LARGE / 2.0 + 14.0 {
        b.taken.push((ring(walls, 13.0), GroundInk::DryGrass));
        Item::new(PieceWhat::Ruin { wide: 60, deep: 50, tall: 70 }, walls, own.between(0.0, maths::TAU), of).turn(turn_of(own)).put(b);
    }
}

/// Where a works stood: its floor, going green from the edges, and for some years what is left of its `walls`.
fn floor_in_the_grass(b: &mut Bench, id: SiteId, site: &Site, age: f64, walls: bool) {
    if age > given::TIP_GREEN.value { return; }
    let middle = site.edge.middle();
    let share = 0.75 * (1.0 - age / given::TIP_GREEN.value / 1.4);
    let ring = Ring(site.edge.0.iter().map(|s| middle.toward(*s, share)).collect());
    b.taken.push((ring, GroundInk::Scree));
    if b.detail == Detail::Far || !walls { return; }
    let own = luck(site.key, "what is left of the walls");
    let wide = (site.edge.area_m2().sqrt() * share * 0.4 / LARGE).clamp(4.0, 14.0);
    if age < 12.0 { Item::new(PieceWhat::Ruin { wide: dm(wide, 1.0), deep: dm(wide * 0.6, 1.0), tall: 25 }, middle, toward(site.edge.0[0], site.edge.0[1 % site.edge.0.len()]), Thing::Site(id)).turn(turn_of(own)).put(b); }
}
