//! The cut through the ground (design page 19, "The slice").
//!
//! The land is opened along a line. On the face one sees the layers of rock with their
//! names, ore at its true depth, and what people have dug: shafts, the worked-out part of
//! a seam, tunnels. The first end of the line is at the left hand of whoever looks.
//!
//! The face is made of upright strips from column to column. A layer that is missing in one
//! of two columns runs out to nothing between them, as real ones do.

use crate::ground::sky::rock_inks;
use crate::{GroundInk, GroundMesh, Label, LARGER, SliceFace, WIDER};
use base::geo::{Bounds, cross};
use base::*;
use board::{Thing, WorksState};
use facts::Catalogue;
use land::Lode;
use planet::Layer;
use record::Sight;
use std::collections::BTreeMap;
use ways::PieceWhat;

/// Columns along the cut, at least and at most, and metres between them in between.
const COLUMNS: [usize; 2] = [40, 280];
const APART_M: f64 = 30.0;
/// A seam thinner than this share of the depth shown is drawn as thick as this, or nobody
/// would see it.
const THINNEST: f64 = 1.0 / 220.0;
/// Below what is known the last rock goes on.
const FOR_EVER_M: f32 = 1.0e6;

/// One upright line through the land.
struct Column {
    at: Spot,
    /// Metres from the first end.
    along: f64,
    top: f64,
    layers: Vec<Layer>,
}

/// The plane of the cut: how to get from metres along and metres down to a point.
struct Face { from: Spot, angle: f64, times: f64, deep: f64 }

impl Face {
    /// `before` is how far a thing lies before the face, toward whoever looks.
    fn point(&self, along: f64, top: f64, down: f64, before: f64) -> [f32; 3] {
        let (c, s) = (maths::cos(self.angle), maths::sin(self.angle));
        // The right hand of the line is where the player stands.
        let (east, north) = (along * c + before * s, along * s - before * c);
        [east as f32, (top - down.min(self.deep) * self.times) as f32, -north as f32]
    }
    fn looks(&self) -> [f32; 3] { [maths::sin(self.angle) as f32, 0.0, maths::cos(self.angle) as f32] }
    fn on_sheet(&self, along: f64, top: f64, down: f64) -> [f64; 3] {
        let (x, y) = self.from.m();
        [x + along * maths::cos(self.angle), y + along * maths::sin(self.angle), top - down.min(self.deep) * self.times]
    }
    /// Four corners as one sees them: upper left, lower left, lower right, upper right.
    fn quad(&self, mesh: &mut GroundMesh, corners: [[f32; 3]; 4], ink: GroundInk) {
        let first = mesh.points.len() as u32;
        for c in corners {
            mesh.points.push(c);
            mesh.faces.push(self.looks());
            mesh.inks.push(ink);
            mesh.tract.push(u32::MAX);
        }
        mesh.corners.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
}

pub(crate) fn slice(sight: &Sight, from: Spot, to: Spot, deep_m: f32, times: f32, unknown_too: bool) -> SliceFace {
    let long = from.far(to);
    let ends = [from.m(), to.m()].map(|(x, y)| [x, y]);
    let mut out = SliceFace { ends, ground: GroundMesh::default(), labels: Vec::new(), tunnels: Vec::new() };
    if long < 1.0 || deep_m <= 0.0 { return out; }
    let angle = maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64);
    let face = Face { from, angle, times: times.max(0.1) as f64, deep: deep_m as f64 };
    let n = ((long / APART_M) as usize).clamp(COLUMNS[0], COLUMNS[1]);
    let columns: Vec<Column> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let at = from.toward(to, t);
            Column { at, along: long * t, top: sight.land.height(at) as f64, layers: sight.land.layers(at) }
        })
        .collect();
    let mut names = Names { long, list: Vec::new() };
    ores(sight, &face, &columns, unknown_too, &mut out, &mut names);
    layers(sight, &face, &columns, &mut out, &mut names);
    worked_out(sight, &face, &columns, unknown_too, &mut out);
    shafts(sight, &face, &columns, unknown_too, &mut out);
    tunnels(sight, &face, &columns, to, &mut out);
    out.labels.extend(names.list.into_iter().map(|n| n.label));
    out
}

// ---------------------------------------------------------------- names

/// Names that have found a place, so that no two lie on each other.
struct Names { long: f64, list: Vec<Named> }
struct Named { along: f64, drawn: f64, label: Label }

impl Names {
    fn put(&mut self, face: &Face, along: f64, top: f64, down: f64, label: Label) {
        let drawn = down * face.times;
        let (wide, high) = (self.long * 0.11, face.deep * face.times * 0.05);
        if self.list.iter().any(|n| (n.along - along).abs() < wide && (n.drawn - drawn).abs() < high) { return; }
        self.list.push(Named { along, drawn, label: Label { at: face.on_sheet(along, top, down), ..label } });
    }
}

fn metres(from: f64, to: f64) -> String {
    let n = |m: f64| { let m = m.round().max(0.0) as u32; if m >= 1000 { format!("{},{:03}", m / 1000, m % 1000) } else { m.to_string() } };
    if to - from < 1.5 { format!("{} m", n(from)) } else { format!("{}–{} m", n(from), n(to)) }
}

// ---------------------------------------------------------------- rock

/// What a layer is known by along the cut: its age, its rock, and which of its like it is.
type Known = (u8, RockId, usize);

fn known(layers: &[Layer], i: usize) -> Known {
    let l = &layers[i];
    (l.age, l.rock, layers[..i].iter().filter(|o| o.age == l.age && o.rock == l.rock).count())
}

/// From where to where a layer lies in a column. One that is missing there has no thickness,
/// just below the last of its neighbours that is there.
fn extent(of: Known, here: &Column, other: &Column, place: usize) -> [f64; 2] {
    let find = |k: Known, c: &Column| (0..c.layers.len()).find(|i| known(&c.layers, *i) == k);
    if let Some(i) = find(of, here) {
        let l = &here.layers[i];
        let to = if i + 1 == here.layers.len() { FOR_EVER_M } else { l.to_m };
        return [l.from_m as f64, to as f64];
    }
    let above = (0..place).rev().find_map(|j| find(known(&other.layers, j), here)).map_or(0.0, |i| here.layers[i].to_m as f64);
    [above, above]
}

fn layers(sight: &Sight, face: &Face, columns: &[Column], out: &mut SliceFace, names: &mut Names) {
    let inks = rock_inks(&sight.facts);
    let ink = |r: RockId| inks.get(r.index()).copied().unwrap_or(GroundInk::Rock3);
    // The thickest place of every layer, for its name.
    let mut thickest: Vec<(Known, f64, usize)> = Vec::new();
    for (c, w) in columns.windows(2).enumerate() {
        let (a, b) = (&w[0], &w[1]);
        if a.layers.is_empty() && b.layers.is_empty() { continue; }
        // Every layer of either column, those of the left in their order and what only the
        // right one has after them. Each lies where it lies, so the order does not matter.
        let mut all: Vec<(Known, [f64; 2], [f64; 2])> = Vec::new();
        for i in 0..a.layers.len() { let k = known(&a.layers, i); all.push((k, extent(k, a, b, i), extent(k, b, a, i))); }
        for i in 0..b.layers.len() {
            let k = known(&b.layers, i);
            if all.iter().any(|o| o.0 == k) { continue; }
            all.push((k, extent(k, a, b, i), extent(k, b, a, i)));
        }
        for (k, l, r) in all {
            let clip = |e: [f64; 2]| [e[0].min(face.deep), e[1].min(face.deep)];
            let (l, r) = (clip(l), clip(r));
            let thick = (l[1] - l[0]).max(r[1] - r[0]);
            if thick <= 0.01 { continue; }
            let corners = [face.point(a.along, a.top, l[0], 0.0), face.point(a.along, a.top, l[1], 0.0), face.point(b.along, b.top, r[1], 0.0), face.point(b.along, b.top, r[0], 0.0)];
            face.quad(&mut out.ground, corners, ink(k.1));
            let left = l[1] - l[0];
            match thickest.iter_mut().find(|t| t.0 == k) {
                Some(t) if t.1 >= left => {}
                Some(t) => (t.1, t.2) = (left, c),
                None => thickest.push((k, left, c)),
            }
        }
    }
    thickest.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    for (k, thick, c) in thickest {
        // A name has to have room in what it names.
        if thick < face.deep * 0.035 { continue; }
        let at = &columns[c];
        let Some(rock) = sight.facts.rocks.get(k.1) else { continue };
        let [from, to] = extent(k, at, at, 0);
        let to = to.min(face.deep);
        let label = Label { at: [0.0; 3], text: format!("rock.{}", rock.name), of: Thing::Region, weight: (thick / face.deep) as f32, under: Some(metres(from, to)), lie: None };
        names.put(face, at.along, at.top, (from + to) / 2.0, label);
    }
}

// ---------------------------------------------------------------- ore

/// The colour of an ore on the face. What burns is black, what is soft and light is white
/// like salt, stone is stone, and metals have the colours of rust and earth, each its own.
fn ore_ink(all: &Catalogue, id: OreId) -> GroundInk {
    let Some(o) = all.ores.get(id) else { return GroundInk::OreRust };
    let good = all.goods.get(o.good);
    if good.is_some_and(|g| g.burns.is_some()) { return GroundInk::Coal; }
    if good.is_some_and(|g| g.family == "stone") { return GroundInk::Rock5; }
    if o.hardness < 3.0 && o.density < 3000.0 { return GroundInk::Salt; }
    const METALS: [GroundInk; 4] = [GroundInk::OreRust, GroundInk::OreGold, GroundInk::OreGreen, GroundInk::OreGrey];
    METALS[(o.key.0 % METALS.len() as u64) as usize]
}

/// Top and bottom of a bed under a spot. It thins out toward its edge.
fn seam(sight: &Sight, bed: BedId, l: &Lode, at: Spot, least: f64) -> Option<[f64; 2]> {
    if !l.edge.holds(at) { return None; }
    let top = sight.land.lode_top_m(bed, at)?;
    let n = l.edge.0.len();
    let off = (0..n)
        .map(|i| {
            let ((ax, ay), (bx, by), (x, y)) = (l.edge.0[i].m(), l.edge.0[(i + 1) % n].m(), at.m());
            crate::ground::near::off_stretch([ax, ay], [bx, by], [x, y]).0
        })
        .fold(f64::MAX, f64::min);
    let half = maths::sqrt(l.edge.area_m2() / maths::PI).max(1.0);
    let thick = (l.bed.thick_m as f64).max(least) * maths::ease(0.0, 0.25, off / half).max(0.15);
    Some([top, top + thick])
}

/// The beds a cut may meet.
fn beds<'a>(sight: &'a Sight, columns: &[Column]) -> impl Iterator<Item = (BedId, &'a Lode)> {
    let around = Bounds::of(&[columns[0].at, columns[columns.len() - 1].at]);
    sight.land.beds.iter().filter(move |(_, l)| l.edge.bounds().meets(&around))
}

fn ores(sight: &Sight, face: &Face, columns: &[Column], unknown_too: bool, out: &mut SliceFace, names: &mut Names) {
    let least = face.deep * THINNEST;
    // A hand before the rock, so that the two never flicker through each other.
    let before = (face.deep * face.times * 0.0006).clamp(0.3, 4.0);
    for (id, l) in beds(sight, columns) {
        let found = sight.board.lodes.get(id).is_some_and(|b| b.found.is_some());
        if !found && !unknown_too { continue; }
        let ink = ore_ink(&sight.facts, l.bed.ore);
        let there: Vec<Option<[f64; 2]>> = columns.iter().map(|c| seam(sight, id, l, c.at, least)).collect();
        let mut middle: Option<(f64, usize)> = None;
        for (i, w) in there.windows(2).enumerate() {
            let (Some(a), Some(b)) = (w[0], w[1]) else { continue };
            if a[0] >= face.deep && b[0] >= face.deep { continue; }
            if middle.is_none_or(|m| a[1] - a[0] > m.0) { middle = Some((a[1] - a[0], i)); }
            // Dashed where nobody has found it.
            if !found && i % 4 >= 2 { continue; }
            let (l, r) = (&columns[i], &columns[i + 1]);
            face.quad(
                &mut out.ground,
                [face.point(l.along, l.top, a[0], before), face.point(l.along, l.top, a[1], before), face.point(r.along, r.top, b[1], before), face.point(r.along, r.top, b[0], before)],
                ink,
            );
        }
        let (Some((_, i)), Some(ore)) = (middle, sight.facts.ores.get(l.bed.ore)) else { continue };
        let Some([top, foot]) = there[i] else { continue };
        let label = Label { at: [0.0; 3], text: format!("ore.{}", ore.name), of: Thing::Bed(id), weight: if found { 1.0 } else { 0.6 }, under: Some(metres(top, top + l.bed.thick_m as f64)), lie: None };
        names.put(face, columns[i].along, columns[i].top, (top + foot) / 2.0, label);
    }
}

// ---------------------------------------------------------------- what people dug

/// Where a spot lies beside the cut: metres along it and metres off it.
fn beside(columns: &[Column], at: Spot) -> Option<(f64, f64)> {
    let line = Line(vec![columns[0].at, columns[columns.len() - 1].at]);
    line.nearest(at).map(|(_, along, off)| (along, off))
}

fn column_at(columns: &[Column], along: f64) -> &Column {
    let n = columns.len() - 1;
    let i = (along / columns[n].along.max(1.0) * n as f64).round().clamp(0.0, n as f64) as usize;
    &columns[i]
}

/// How far beside the cut a shaft may stand that is drawn in it.
fn near_to(columns: &[Column]) -> f64 { (columns[columns.len() - 1].along * 0.012).clamp(60.0, 700.0) }

/// What has been taken out of each seam, dark: over as much of its ground as ore is missing from it, whoever dug there. It lies round the mines that
/// stand on it, or the pits of the villages; and round its middle where nobody digs any more, for where the old shafts were is on no page.
fn worked_out(sight: &Sight, face: &Face, columns: &[Column], unknown_too: bool, out: &mut SliceFace) {
    let near = near_to(columns);
    let before = (face.deep * face.times * 0.0012).clamp(0.6, 8.0);
    let least = face.deep * THINNEST;
    let (mut mines, mut pits): (BTreeMap<BedId, Vec<(Spot, f64)>>, BTreeMap<BedId, Vec<(Spot, f64)>>) = Default::default();
    for w in sight.board.works.rows().iter().filter(|w| w.state != WorksState::Rising) {
        if let (Some(bed), Some(site)) = (w.lode, w.site.and_then(|s| sight.land.sites.get(s))) { mines.entry(bed).or_default().push((site.edge.middle(), w.depth_m as f64)); }
    }
    for c in &sight.board.commons { pits.entry(c.bed).or_default().push((c.at, c.depth_m as f64)); }
    let mut mesh = GroundMesh::default();
    for (bed, l) in beds(sight, columns) {
        if sight.board.lodes.get(bed).is_none_or(|b| b.found.is_none()) && !unknown_too { continue; }
        let left = l.left.iter().map(|a| a.to_f64()).sum::<f64>();
        let gone = if l.had_t > 0.0 { (1.0 - left / l.had_t).clamp(0.0, 1.0) } else { 0.0 };
        if gone <= 0.0 { continue; }
        let from = mines.remove(&bed).or_else(|| pits.remove(&bed)).unwrap_or_else(|| vec![(l.edge.middle(), f64::INFINITY)]);
        let half = maths::sqrt(l.edge.area_m2() * gone / maths::PI / from.len() as f64);
        for (at, down) in from {
            let Some((along, off)) = beside(columns, at) else { continue };
            for pair in columns.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                let reaches = if off <= near { b.along >= along - half && a.along <= along + half } else { a.at.far(at).min(b.at.far(at)) <= half };
                if !reaches { continue; }
                let (Some(sa), Some(sb)) = (seam(sight, bed, l, a.at, least), seam(sight, bed, l, b.at, least)) else { continue };
                // Nobody has been deeper than the shaft.
                if sa[0].max(sb[0]) > down + 5.0 { continue; }
                let part = |s: [f64; 2]| [maths::lerp(s[0], s[1], 0.15), maths::lerp(s[0], s[1], 0.85)];
                let (sa, sb) = (part(sa), part(sb));
                face.quad(&mut mesh, [face.point(a.along, a.top, sa[0], before), face.point(a.along, a.top, sa[1], before), face.point(b.along, b.top, sb[1], before), face.point(b.along, b.top, sb[0], before)], GroundInk::Tar);
            }
        }
    }
    if !mesh.points.is_empty() { out.tunnels.push(mesh); }
}

/// The shafts of the mines that stand at the cut.
fn shafts(sight: &Sight, face: &Face, columns: &[Column], unknown_too: bool, out: &mut SliceFace) {
    let before = (face.deep * face.times * 0.0012).clamp(0.6, 8.0);
    let wide = (3.0 * LARGER as f64).max(columns[columns.len() - 1].along / 700.0);
    for (id, w) in sight.board.works.iter() {
        let (Some(bed), Some(site)) = (w.lode, w.site.and_then(|s| sight.land.sites.get(s))) else { continue };
        let Some((along, off)) = beside(columns, site.edge.middle()) else { continue };
        if off > near_to(columns) || w.state == WorksState::Rising || (sight.board.lodes.get(bed).is_none_or(|b| b.found.is_none()) && !unknown_too) { continue; }
        let here = column_at(columns, along);
        let down = (w.depth_m as f64).min(face.deep);
        if down > 1.0 {
            let mut mesh = GroundMesh::default();
            face.quad(
                &mut mesh,
                [face.point(along - wide / 2.0, here.top, 0.0, before), face.point(along - wide / 2.0, here.top, down, before), face.point(along + wide / 2.0, here.top, down, before), face.point(along + wide / 2.0, here.top, 0.0, before)],
                GroundInk::Tar,
            );
            out.tunnels.push(mesh);
        }
        out.labels.push(Label { at: face.on_sheet(along, here.top, 0.0), text: w.name.clone(), of: Thing::Works(id), weight: 1.0, under: (down > 1.0).then(|| format!("{:.0} m", w.depth_m)), lie: None });
    }
}

/// Tunnels of canals, railways and roads, where the cut goes through them.
fn tunnels(sight: &Sight, face: &Face, columns: &[Column], to: Spot, out: &mut SliceFace) {
    let before = (face.deep * face.times * 0.0012).clamp(0.6, 8.0);
    for id in sight.ways.links_in(&Bounds::of(&[face.from, to]).grown(1.0), sight.day) {
        let l = &sight.ways.links[id];
        let Some(k) = sight.facts.way_kinds.get(l.kind) else { continue };
        let mut gone = 0.0;
        for (i, w) in l.line.0.windows(2).enumerate() {
            let step = w[0].far(w[1]);
            let from = gone;
            gone += step;
            if !cross(w[0], w[1], face.from, to) { continue; }
            // How far along the way the cut goes through it, by the areas on either side.
            let (p, q) = (w[0].side(face.from, to).unsigned_abs() as f64, w[1].side(face.from, to).unsigned_abs() as f64);
            let t = if p + q > 0.0 { p / (p + q) } else { 0.5 };
            let at = from + step * t;
            if !l.pieces.iter().any(|p| p.what == PieceWhat::Tunnel && (p.from_m as f64..=p.to_m as f64).contains(&at)) { continue; }
            let (Some(a), Some(b)) = (l.level_m.get(i), l.level_m.get(i + 1)) else { continue };
            let level = maths::lerp(*a as f64, *b as f64, t);
            let Some((along, _)) = beside(columns, w[0].toward(w[1], t)) else { continue };
            let here = column_at(columns, along);
            let half = k.wide_m * WIDER as f64 / 2.0;
            let floor = here.top - level;
            if floor <= 0.0 { continue; }
            let roof = (floor - half * 1.6 / face.times).max(0.0);
            let mut mesh = GroundMesh::default();
            face.quad(&mut mesh, [face.point(along - half, here.top, roof, before), face.point(along - half, here.top, floor, before), face.point(along + half, here.top, floor, before), face.point(along + half, here.top, roof, before)], GroundInk::Tar);
            out.tunnels.push(mesh);
        }
    }
}
