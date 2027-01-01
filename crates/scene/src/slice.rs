//! The cut through the ground (design page 19, "The slice").
//!
//! The land is opened along a line. On the face one sees the layers of rock with their
//! names, ore at its true depth, and what people have dug: shafts, the worked-out part of
//! a seam, tunnels. The first end of the line is at the left hand of whoever looks.
//!
//! The face is made of upright strips from column to column. A layer that is missing in one
//! of two columns runs out to nothing between them, as real ones do.

use crate::ground::relief::{Basin, basin};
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

/// Columns along the cut, at the most. They stand as many metres from one another as this, or twice or half as many and so on,
/// and always at the same spots of the land, so that the face stays as it is while the eye goes along it.
const COLUMNS: f64 = 280.0;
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
    /// How high the sea or a lake stands over it.
    water: Option<Basin>,
    layers: Vec<Layer>,
    /// A dashed line has a gap here. That hangs on the land as well, or the dashes would run along it with the eye.
    gap: bool,
}

/// How far it is from the first column to the last.
fn long_of(columns: &[Column]) -> f64 { columns[columns.len() - 1].along - columns[0].along }

/// The plane of the cut: how to get from metres along and metres down to a point.
///
/// `deep` is how far down one sees under the lowest ground of it. The foot is straight, so under a hill one sees further.
struct Face { from: Spot, angle: f64, times: f64, deep: f64, foot: f64 }

impl Face {
    /// How far down one sees under ground so high.
    fn deep_at(&self, top: f64) -> f64 { (top - self.foot) / self.times }
    /// `before` is how far a thing lies before the face, toward whoever looks.
    fn point(&self, along: f64, top: f64, down: f64, before: f64) -> [f32; 3] {
        let (c, s) = (maths::cos(self.angle), maths::sin(self.angle));
        // The right hand of the line is where the player stands.
        let (east, north) = (along * c + before * s, along * s - before * c);
        [east as f32, (top - down.min(self.deep_at(top)) * self.times) as f32, -north as f32]
    }
    /// How far before the plane of the cut a thing lies, so that no two flicker through each other: the rock a hand, since
    /// the edge of a patch of land may hang down in that very plane, the ores two, and what is hollow four.
    fn hands(&self, many: f64) -> f64 { (self.deep * self.times * 0.0003).clamp(0.15, 2.0) * many }
    fn looks(&self) -> [f32; 3] { [maths::sin(self.angle) as f32, 0.0, maths::cos(self.angle) as f32] }
    fn on_sheet(&self, along: f64, top: f64, down: f64) -> [f64; 3] {
        let (x, y) = self.from.m();
        [x + along * maths::cos(self.angle), y + along * maths::sin(self.angle), top - down.min(self.deep_at(top)) * self.times]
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
    let mut out = SliceFace { ends, ground: GroundMesh::default(), labels: Vec::new(), tunnels: Vec::new(), foot_m: 0.0, times: times.max(0.1) as f64 };
    if long < 1.0 || deep_m <= 0.0 { return out; }
    let angle = maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64);
    let land = &*sight.land;
    let Some([begins, ends]) = over_land(&land.region.outline, from, to) else { return out };
    let columns: Vec<Column> = standing(from, angle, [begins * long, ends * long])
        .into_iter()
        .map(|(along, gap)| {
            let t = along / long;
            let at = from.toward(to, t);
            let top = land.height(at) as f64;
            let water = land.terrain.triangle_at(at).and_then(|t| basin(land, t as u32)).filter(|b| b.level > top);
            Column { at, along: long * t, top, water, layers: land.layers(at), gap }
        })
        .collect();
    let (times, deep) = (out.times, deep_m as f64);
    let foot = columns.iter().map(|c| c.top).fold(f64::INFINITY, f64::min) - deep * times;
    out.foot_m = foot;
    let face = Face { from, angle, times, deep, foot };
    let mut names = Names { long, list: Vec::new() };
    ores(sight, &face, &columns, unknown_too, &mut out, &mut names);
    layers(sight, &face, &columns, &mut out, &mut names);
    waters(&face, &columns, &mut out);
    worked_out(sight, &face, &columns, unknown_too, &mut out);
    shafts(sight, &face, &columns, unknown_too, &mut out);
    tunnels(sight, &face, &columns, to, &mut out);
    out.labels.extend(names.list.into_iter().map(|n| n.label));
    out
}

/// Where the columns stand, in metres along the line: at both its ends, and between them at spots that hang on the land and not on the line's first end.
fn standing(from: Spot, angle: f64, [begins, ends]: [f64; 2]) -> Vec<(f64, bool)> {
    let (x, y) = from.m();
    let first = x * maths::cos(angle) + y * maths::sin(angle);
    let mut apart = APART_M / 64.0;
    while (ends - begins) / apart > COLUMNS { apart *= 2.0; }
    let (a, b) = (((first + begins) / apart).floor() as i64 + 1, ((first + ends) / apart).ceil() as i64);
    let at = |k: i64| (k as f64 * apart - first, k.rem_euclid(4) >= 2);
    std::iter::once((begins, at(a - 1).1)).chain((a..b).map(at)).chain(std::iter::once((ends, at(b).1))).collect()
}

/// How good a place is for a name, 0 to 1, so far along: in the middle of the view it is read best, and it stays there while the eye goes on.
fn reads(face_long: f64, along: f64) -> f64 { let off = 2.0 * along / face_long - 1.0; 1.0 - 0.75 * off * off }

/// From where to where the line runs over the region, in shares of it. Beyond its edge there is no land to be cut.
fn over_land(region: &Ring, from: Spot, to: Spot) -> Option<[f64; 2]> {
    if region.0.is_empty() { return Some([0.0, 1.0]); }
    let meets = region.0.iter().enumerate().filter_map(|(n, a)| {
        let b = region.0[(n + 1) % region.0.len()];
        let (p, q) = (from.side(*a, b) as f64, to.side(*a, b) as f64);
        cross(*a, b, from, to).then(|| p / (p - q)).filter(|t| t.is_finite())
    });
    let all: Vec<f64> = meets.chain(region.holds(from).then_some(0.0)).chain(region.holds(to).then_some(1.0)).collect();
    let (first, last) = (all.iter().copied().fold(1.0, f64::min), all.iter().copied().fold(0.0, f64::max));
    (first < last).then_some([first, last])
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

/// How deep the foot of a layer lies.
fn foot(c: &Column, i: usize) -> f64 { if i + 1 == c.layers.len() { FOR_EVER_M as f64 } else { c.layers[i].to_m as f64 } }

/// The layers of two columns in one order that keeps to that of either, from the top down: for each its place in the
/// left one and in the right one. As many as may be are found in both.
fn together(a: &Column, b: &Column) -> Vec<(Option<usize>, Option<usize>)> {
    let (n, m) = (a.layers.len(), b.layers.len());
    let alike = |i: usize, j: usize| known(&a.layers, i) == known(&b.layers, j);
    // How many pairs there are to be had below each two places.
    let mut most = vec![vec![0; m + 1]; n + 1];
    for i in (0..n).rev() { for j in (0..m).rev() { most[i][j] = if alike(i, j) { most[i + 1][j + 1] + 1 } else { most[i + 1][j].max(most[i][j + 1]) }; } }
    let (mut i, mut j, mut out) = (0, 0, Vec::with_capacity(n + m));
    while i < n || j < m {
        if i < n && j < m && alike(i, j) { out.push((Some(i), Some(j))); (i, j) = (i + 1, j + 1); }
        else if j == m || i < n && most[i + 1][j] >= most[i][j + 1] { out.push((Some(i), None)); i += 1; }
        else { out.push((None, Some(j))); j += 1; }
    }
    out
}

fn layers(sight: &Sight, face: &Face, columns: &[Column], out: &mut SliceFace, names: &mut Names) {
    let inks = rock_inks(&sight.facts);
    let ink = |r: RockId| inks.get(r.index()).copied().unwrap_or(GroundInk::Rock3);
    let before = face.hands(1.0);
    // For the name of every layer a place where it is thick, and how well it reads there.
    let mut thickest: Vec<(Known, f64, usize)> = Vec::new();
    for (c, w) in columns.windows(2).enumerate() {
        let (a, b) = (&w[0], &w[1]);
        if a.layers.is_empty() || b.layers.is_empty() { continue; }
        // From the top down each begins where the last one ended, in either column. One that is missing in a column
        // has no thickness there. So nothing is left open between them, and nothing lies over another.
        let (mut l, mut r) = ([0.0; 2], [0.0; 2]);
        for (i, j) in together(a, b) {
            let Some(k) = i.map(|i| known(&a.layers, i)).or(j.map(|j| known(&b.layers, j))) else { continue };
            l = [l[1], i.map_or(l[1], |i| foot(a, i).min(face.deep_at(a.top)).max(l[1]))];
            r = [r[1], j.map_or(r[1], |j| foot(b, j).min(face.deep_at(b.top)).max(r[1]))];
            if (l[1] - l[0]).max(r[1] - r[0]) <= 0.0 { continue; }
            let corners = [face.point(a.along, a.top, l[0], before), face.point(a.along, a.top, l[1], before), face.point(b.along, b.top, r[1], before), face.point(b.along, b.top, r[0], before)];
            face.quad(&mut out.ground, corners, ink(k.1));
            let left = (l[1] - l[0]) * reads(names.long, a.along);
            match thickest.iter_mut().find(|t| t.0 == k) {
                Some(t) if t.1 >= left => {}
                Some(t) => (t.1, t.2) = (left, c),
                None => thickest.push((k, left, c)),
            }
        }
    }
    thickest.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    for (k, _, c) in thickest {
        let at = &columns[c];
        let Some(rock) = sight.facts.rocks.get(k.1) else { continue };
        let Some(i) = (0..at.layers.len()).find(|i| known(&at.layers, *i) == k) else { continue };
        let (from, to) = (at.layers[i].from_m as f64, foot(at, i).min(face.deep_at(at.top)));
        // A name has to have room in what it names.
        let thick = to - from;
        if thick < face.deep * 0.035 { continue; }
        let label = Label { at: [0.0; 3], text: format!("rock.{}", rock.name), of: Thing::Region, weight: (thick / face.deep) as f32, under: Some(metres(from, to)), lie: None };
        names.put(face, at.along, at.top, (from + to) / 2.0, label);
    }
}

// ---------------------------------------------------------------- water

/// The side of the sea and of lakes, from their surface down to the bottom.
fn waters(face: &Face, columns: &[Column], out: &mut SliceFace) {
    let before = face.hands(1.0);
    for w in columns.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let Some(over) = a.water.or(b.water) else { continue };
        let ink = if over.lake.is_some() { GroundInk::Lake } else { GroundInk::Deep };
        // Where the other column stands on the dry it ends at the shore between the two.
        let shore = ((over.level - a.top) / (b.top - a.top)).clamp(0.0, 1.0);
        let at = |t: f64| (maths::lerp(a.along, b.along, t), maths::lerp(a.top, b.top, t).min(over.level));
        let [(l, l_top), (r, r_top)] = [at(if a.water.is_some() { 0.0 } else { shore }), at(if b.water.is_some() { 1.0 } else { shore })];
        face.quad(&mut out.ground, [face.point(l, over.level, 0.0, before), face.point(l, l_top, 0.0, before), face.point(r, r_top, 0.0, before), face.point(r, over.level, 0.0, before)], ink);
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
    let before = face.hands(2.0);
    for (id, l) in beds(sight, columns) {
        let found = sight.board.lodes.get(id).is_some_and(|b| b.found.is_some());
        if !found && !unknown_too { continue; }
        let ink = ore_ink(&sight.facts, l.bed.ore);
        let there: Vec<Option<[f64; 2]>> = columns.iter().map(|c| seam(sight, id, l, c.at, least)).collect();
        let mut middle: Option<(f64, usize)> = None;
        for (i, w) in there.windows(2).enumerate() {
            let (Some(a), Some(b)) = (w[0], w[1]) else { continue };
            if a[0] >= face.deep_at(columns[i].top) && b[0] >= face.deep_at(columns[i + 1].top) { continue; }
            let thick = (a[1] - a[0]) * reads(names.long, columns[i].along);
            if middle.is_none_or(|m| thick > m.0) { middle = Some((thick, i)); }
            // Dashed where nobody has found it.
            if !found && columns[i].gap { continue; }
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
    line.nearest(at).map(|(_, along, off)| (columns[0].along + along, off))
}

fn column_at(columns: &[Column], along: f64) -> &Column {
    let n = columns.partition_point(|c| c.along < along).min(columns.len() - 1);
    if n > 0 && along - columns[n - 1].along < columns[n].along - along { &columns[n - 1] } else { &columns[n] }
}

/// How far beside the cut a shaft may stand that is drawn in it.
fn near_to(columns: &[Column]) -> f64 { (long_of(columns) * 0.012).clamp(60.0, 700.0) }

/// What has been taken out of each seam, dark: over as much of its ground as ore is missing from it, whoever dug there. It lies round the mines that
/// stand on it, or the pits of the villages; and round its middle where nobody digs any more, for where the old shafts were is on no page.
fn worked_out(sight: &Sight, face: &Face, columns: &[Column], unknown_too: bool, out: &mut SliceFace) {
    let near = near_to(columns);
    let before = face.hands(4.0);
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
        // A heap from which somebody takes gets lower, and not hollow.
        if gone <= 0.0 || l.heap.is_some() { continue; }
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
    let before = face.hands(4.0);
    let wide = (3.0 * LARGER as f64).max(long_of(columns) / 700.0);
    for (id, w) in sight.board.works.iter() {
        let (Some(bed), Some(site)) = (w.lode, w.site.and_then(|s| sight.land.sites.get(s))) else { continue };
        let Some((along, off)) = beside(columns, site.edge.middle()) else { continue };
        if off > near_to(columns) || w.state == WorksState::Rising || (sight.board.lodes.get(bed).is_none_or(|b| b.found.is_none()) && !unknown_too) { continue; }
        let here = column_at(columns, along);
        let down = (w.depth_m as f64).min(face.deep_at(here.top));
        if down > 1.0 {
            let mut mesh = GroundMesh::default();
            face.quad(
                &mut mesh,
                [face.point(along - wide / 2.0, here.top, 0.0, before), face.point(along - wide / 2.0, here.top, down, before), face.point(along + wide / 2.0, here.top, down, before), face.point(along + wide / 2.0, here.top, 0.0, before)],
                GroundInk::Tar,
            );
            out.tunnels.push(mesh);
        }
        // The pits and heaps of a town have no name of their own.
        if w.name.is_empty() { continue; }
        out.labels.push(Label { at: face.on_sheet(along, here.top, 0.0), text: w.name.clone(), of: Thing::Works(id), weight: 1.0, under: (down > 1.0).then(|| format!("{:.0} m", w.depth_m)), lie: None });
    }
}

/// Tunnels of canals, railways and roads, where the cut goes through them.
fn tunnels(sight: &Sight, face: &Face, columns: &[Column], to: Spot, out: &mut SliceFace) {
    let before = face.hands(4.0);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Where two columns differ in several layers at once, the wall between them had holes through which one saw the sea.
    #[test]
    fn the_wall_has_no_holes() {
        let column = |rocks: &[(u8, u32, f32)]| {
            let mut from_m = 0.0;
            let layers = rocks.iter().map(|(age, rock, thick)| { let l = Layer { rock: RockId(*rock), from_m, to_m: from_m + thick, age: *age }; from_m = l.to_m; l }).collect();
            Column { at: Spot::default(), along: 0.0, top: 0.0, water: None, layers, gap: false }
        };
        let (a, b) = (column(&[(5, 1, 40.0), (4, 2, 60.0), (3, 7, 10.0), (1, 9, 50.0)]), column(&[(5, 1, 20.0), (4, 3, 80.0), (3, 2, 5.0), (3, 7, 30.0), (1, 9, 50.0)]));
        let all = together(&a, &b);
        // Each layer of either has its one place, in the order in which it lies.
        assert_eq!(all.iter().filter_map(|p| p.0).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(all.iter().filter_map(|p| p.1).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
        // What is the same rock in both goes through, and what is not ends between them.
        assert_eq!(all.iter().filter(|p| p.0.is_some() && p.1.is_some()).count(), 3);
    }

    /// Past the edge of the region there is no land, and the wall ends where it does.
    #[test]
    fn the_wall_ends_with_the_region() {
        let region = Ring::rectangle(Spot::default(), 2000.0, 1000.0, 0.0);
        let over = |from: [f64; 2], to: [f64; 2]| over_land(&region, Spot::from_m(from[0], from[1]), Spot::from_m(to[0], to[1]));
        assert_eq!(over([-500.0, 0.0], [500.0, 0.0]), Some([0.0, 1.0]));
        assert_eq!(over([0.0, 100.0], [2000.0, 100.0]), Some([0.0, 0.5]));
        assert_eq!(over([-4000.0, 0.0], [4000.0, 0.0]), Some([0.375, 0.625]));
        assert_eq!(over([-4000.0, 900.0], [4000.0, 900.0]), None);
    }
}
