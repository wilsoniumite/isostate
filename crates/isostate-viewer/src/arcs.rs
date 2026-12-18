//! Trade as arcs between towns, and the works and mines as symbols
//! (docs/designs/map-views.md, piece 6).
//!
//! **Trade.** The Flows row's Trade measure draws one arc for each pair of
//! towns that traded the trail's good in the year, from the seller to the
//! buyer: wide where it leaves and narrow where it arrives, so a reader sees
//! which way the good went without an arrow, and as wide as the square root of
//! the quantity, on the year's widest. An arc bows to its right as it goes, so
//! the two ways between a pair lie apart. The figures are the books' flows
//! (`Holds::flows`, the core's `accounts::Flow`), the same rows the books'
//! `sent` and `received` add up: a town's arcs out sum to what it sent, its
//! arcs in to what it received (`sums`, held by a test). The arcs are a thin,
//! dark ink a little see-through, never as wide as a town's disc, so the
//! colour under them still reads; and only the largest are drawn (`drawn`).
//!
//! **Works and mines.** The Firms row puts a small square at each square of
//! the map that holds a works or a pit, as large in area as what it can make
//! in a year (a works' capacity, a pit's year's raising) at its good's first
//! price, in the goods group's own colour (`goods_list::group_colour`) with an
//! ink edge. A square of the map with several works takes their sum and the
//! colour of the greatest. They are a few hundred nodes of the interface,
//! drawn as the towns' discs are (marks.rs).

use bevy::prelude::*;

use crate::meshkit::{self, Builder};
use crate::overlay::{MapOverlay, Row, M};
use crate::replay::Replay;
use crate::world;
use crate::Data;

/// One flow of the books between two towns in a year: the seller, the buyer, the good and the
/// quantity, in the good's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flow {
    pub from: u16,
    pub to: u16,
    pub good: u16,
    pub qty: f32,
}

/// The books' flows between towns of a recorded run, year by year: `off` the rows each books'
/// year starts at (one more than the years), `key` (seller, buyer, good) and `val` (quantity,
/// worth, carting) a row each, the books' first year `first` years after the run's.
pub fn flows_of_books(off: &[i32], key: &[i32], val: &[f32], first: usize, ny: usize) -> Vec<Vec<Flow>> {
    let rows = key.len() / 3;
    if off.is_empty() || val.len() != rows * 3 || key.len() != rows * 3 {
        return Vec::new();
    }
    let mut out = vec![Vec::new(); ny];
    for b in 0..off.len() - 1 {
        let (lo, hi) = (off[b].max(0) as usize, (off[b + 1].max(0) as usize).min(rows));
        let Some(slot) = out.get_mut(first + b) else { break };
        *slot = (lo..hi).map(|i| Flow { from: key[i * 3] as u16, to: key[i * 3 + 1] as u16, good: key[i * 3 + 2] as u16, qty: val[i * 3] }).filter(|f| f.from != f.to && f.qty > 0.0).collect();
    }
    out
}

/// The year's flows of the core's books, as a game hands them over.
pub fn flows_of(trade: &[isostate_core::accounts::Flow]) -> Vec<Flow> {
    trade.iter().filter(|f| f.from != f.to && f.qty > 0.0).map(|f| Flow { from: f.from, to: f.to, good: f.good, qty: f.qty }).collect()
}

/// The arcs of good `g` in year `k`: seller, buyer and quantity, a pair of towns at a time.
pub fn arcs(r: &Replay, k: usize, g: usize) -> Vec<(usize, usize, f32)> {
    let mut out: Vec<(usize, usize, f32)> = Vec::new();
    for f in r.holds.flows.get(k).into_iter().flatten().filter(|f| f.good as usize == g) {
        let (a, b) = (f.from as usize, f.to as usize);
        match out.iter_mut().find(|x| x.0 == a && x.1 == b) {
            Some(x) => x.2 += f.qty,
            None => out.push((a, b, f.qty)),
        }
    }
    out
}

/// The arcs drawn of those of a year: the largest, none under `FAINT` of the largest and no more
/// than `MOST`, the smallest first so that the largest lie on top. (Coal in 1900 on planet 7 has
/// some seven hundred arcs; drawn all, they hide the colour under them.)
pub fn drawn(mut arcs: Vec<(usize, usize, f32)>) -> Vec<(usize, usize, f32)> {
    let top = arcs.iter().map(|a| a.2).fold(0.0f32, f32::max);
    arcs.retain(|a| a.2 >= top * FAINT);
    arcs.sort_by(|x, y| y.2.total_cmp(&x.2));
    arcs.truncate(MOST);
    arcs.reverse();
    arcs
}

/// Arcs carrying less than this share of the year's largest are not drawn.
pub const FAINT: f32 = 1.0 / 40.0;
/// The most arcs drawn in a year.
pub const MOST: usize = 120;

/// What each town's arcs of good `g` in year `k` add up to: what went out of it, and what came in.
#[cfg_attr(not(test), allow(dead_code))]
pub fn sums(r: &Replay, k: usize, g: usize) -> Vec<(f64, f64)> {
    let mut out = vec![(0.0f64, 0.0f64); r.n_towns.max(r.holds.made_towns)];
    for (a, b, q) in arcs(r, k, g) {
        if let Some(x) = out.get_mut(a) {
            x.0 += q as f64;
        }
        if let Some(x) = out.get_mut(b) {
            x.1 += q as f64;
        }
    }
    out
}

/// The widest an arc is drawn where it leaves, over the whole region, in squares; the narrowest.
const WIDE: f32 = 0.55;
const NARROW: f32 = 0.05;
/// How much of an arc's width is left where it arrives.
const ARRIVES: f32 = 0.18;
/// How far an arc bows to its right, as a share of its length.
const BOW: f32 = 0.16;
/// How far above the ground an arc lies, over the traffic's ribbons, and how high its middle rises
/// as a share of its length.
const LIFT: f32 = 0.05;
const RISE: f32 = 0.05;
/// How many lengths an arc is drawn in.
const PIECES: usize = 24;
/// The arcs' ink: a dark umber, half see-through, so the colour under them reads.
const INK: [f32; 4] = [0.22, 0.14, 0.09, 0.55];

/// The arcs of good `g` in year `k`, `near` times as wide as over the whole region.
pub fn lay(r: &Replay, g: &world::Ground, cen: &[(f32, f32)], k: usize, good: usize, near: f32) -> Builder {
    let mut b = Builder::default();
    let arcs = drawn(arcs(r, k, good));
    let top = arcs.iter().map(|a| a.2).fold(0.0f32, f32::max);
    if top <= 0.0 {
        return b;
    }
    let at = |t: usize| r.header.towns.get(t).and_then(|tw| cen.get(tw.node)).map(|&(x, z)| Vec2::new(x, z));
    for (i, (from, to, q)) in arcs.into_iter().enumerate() {
        let (Some(p0), Some(p1)) = (at(from), at(to)) else { continue };
        let d = p1 - p0;
        let len = d.length();
        if len < 1e-3 {
            continue;
        }
        let right = Vec2::new(-d.y, d.x) / len;
        let mid = (p0 + p1) * 0.5 + right * (BOW * len);
        let w0 = (NARROW + (WIDE - NARROW) * (q / top).sqrt()) * near;
        let up = 1e-5 * i as f32;
        let pts: Vec<(Vec3, f32)> = (0..=PIECES)
            .map(|j| {
                let t = j as f32 / PIECES as f32;
                // a quadratic curve through the bowed middle
                let p = p0 * (1.0 - t) * (1.0 - t) + mid * 2.0 * t * (1.0 - t) + p1 * t * t;
                let y = world::height_at(g, p.x, p.y).max(0.0) + LIFT + RISE * len * 4.0 * t * (1.0 - t) + up;
                (Vec3::new(p.x, y, p.y), w0 * (1.0 - (1.0 - ARRIVES) * t))
            })
            .collect();
        for j in 0..PIECES {
            let ((a, wa), (c, wc)) = (pts[j], pts[j + 1]);
            let dir = (c - a).with_y(0.0).normalize_or_zero();
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            let (a0, a1) = (a - side * wa * 0.5, a + side * wa * 0.5);
            let (c0, c1) = (c - side * wc * 0.5, c + side * wc * 0.5);
            b.quad(a0, c0, c1, a1, INK);
        }
    }
    b
}

/// The arcs' entity.
#[derive(Component)]
struct Arcs;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, draw.after(crate::overlay::paint));
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
    commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(Builder::default()))), MeshMaterial3d(mat), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster, Arcs));
}

/// The arcs laid again when the year, the good, the run or the camera's step changes, while the
/// Flows row holds the trade; hidden otherwise. A year's arcs are a few hundred at most, laid
/// here in well under a millisecond.
fn draw(ov: Res<MapOverlay>, tl: Res<crate::Timeline>, data: Res<Data>, orbit: Res<crate::Orbit>, mut meshes: ResMut<Assets<Mesh>>, mut q: Query<(&Mesh3d, &mut Visibility), With<Arcs>>, mut drawn: Local<Option<(usize, usize, usize, i32)>>) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    let Ok((mesh, mut vis)) = q.single_mut() else { return };
    if ov.stack.get(Row::Flows) != Some(M::TRADE) {
        vis.set_if_neq(Visibility::Hidden);
        *drawn = None;
        return;
    }
    let r = &data.r;
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let (step, near) = crate::traffic::nearer(orbit.dist);
    let key = (k, ov.good, r.filled, step);
    if *drawn != Some(key) {
        *drawn = Some(key);
        if let Some(mut m) = meshes.get_mut(&mesh.0) {
            *m = meshkit::into_mesh(lay(r, &data.g, &data.cen, k, ov.good, near));
        }
    }
    vis.set_if_neq(Visibility::Inherited);
}

/// The works and pits of year `k` as the Firms row draws them: each square of the map that holds
/// any, with what they can make in a year at their goods' first prices and the colour of the
/// greatest's goods group.
pub fn works_and_pits(r: &Replay, k: usize) -> Vec<(usize, f32, [u8; 3])> {
    let year = r.y0 + k as i32;
    let price = |g: usize| r.header.goods.get(g).and_then(|g| g.price).filter(|p| *p > 0.0).unwrap_or(1.0) as f64;
    let colour = |g: usize| {
        let c = r.goods.of_real(g).map(|b| crate::goods_list::group_colour(&r.goods.key, r.goods.key.group_of[b])).unwrap_or(Color::srgb(0.4, 0.35, 0.3));
        let s = c.to_srgba();
        [(s.red * 255.0) as u8, (s.green * 255.0) as u8, (s.blue * 255.0) as u8]
    };
    // by square: the sum, and the greatest with its good
    let mut by: std::collections::BTreeMap<usize, (f64, f64, usize)> = std::collections::BTreeMap::new();
    let mut add = |c: usize, v: f64, g: usize| {
        let e = by.entry(c).or_insert((0.0, 0.0, g));
        e.0 += v;
        if v > e.1 {
            (e.1, e.2) = (v, g);
        }
    };
    for (f, firm) in r.header.firms.iter().enumerate() {
        let (Some(&first), Some(&len), Some(&off)) = (r.firm_first.get(f), r.firm_len.get(f), r.firm_off.get(f)) else { continue };
        if (k as i32) < first || k as i32 >= first + len {
            continue;
        }
        let Some(&cap) = r.firm_k.get(off.max(0) as usize + (k as i32 - first) as usize) else { continue };
        let Some(g) = r.header.methods.get(firm.method).map(|m| m.out) else { continue };
        if cap > 0.0 {
            add(firm.cell, cap as f64 * price(g), g);
        }
    }
    for w in r.workings.get(k).into_iter().flatten().filter(|w| w.opened > 0 && w.opened <= year && w.out > 0.0) {
        let Some(g) = r.holds.sectors.iter().find(|s| s.class == w.class).map(|s| s.good) else { continue };
        add(w.cell as usize, w.out as f64 * price(g), g);
    }
    by.into_iter().map(|(c, (v, _, g))| (c, v as f32, colour(g))).collect()
}
