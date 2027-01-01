//! A town as it is seen from afar (design page 16, "How large a house is" and "The camera").
//!
//! From so high that one house cannot be told from the next a town has to stay a town: one
//! patch of ground with its roofs on it, that is found before the woods and the farms round it.
//!
//! * **One ground.** All its streets, plots and yards lie on one warm grey outline, and no meadow
//!   shines through between two houses.
//! * **Closed rows.** Houses side by side are one long roof, and from further off a gap in the
//!   row is closed as well. So the middle is a mass of roofs and the rim comes apart.
//! * **Fewer and larger.** From further off a row is taller, and as deep as its plots are. It still
//!   faces its own street.
//! * **Marks.** A few things of a town say what it is: its church, its tallest chimneys, a tower.
//!   They stand out by up to three times.
//! * **Its true size.** Nothing is drawn outside the outline that a town has. A small town is a small
//!   thing from afar and its name is there to find it by (Stella, 23 December 2026); how the towns
//!   grow in three hundred years is what this view has to tell.
//!
//! Only the picture knows of it. What is drawn answers a click as the thing it stands for.

use super::houses::joins;
use super::index::Here;
use super::places::{Place, Plot, box4, meets_house};
use super::put::*;
use crate::ground::near::{Near, off_stretch};
use crate::inner::Moved;
use base::geo::Bounds;
use base::*;
use kit::Style;
use land::{Site, SiteUse, Wet};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The first size of patch in which a town is seen from afar.
pub(super) const FROM_SIZE: u8 = 3;
/// So far from where it stands may something reach that belongs to a town, in metres.
pub(crate) const REACHES_M: f64 = 320.0;

/// How many times as large as from near by a roof is drawn in a patch of a size.
pub(crate) fn larger(size: u8) -> f64 { match size { 0..=2 => 1.0, 3 => 1.12, 4 => 1.55, 5 => 2.4, 6 => 3.8, _ => 6.0 } }

/// The same for what a town is known by: its church and its chimneys.
pub(super) fn marks_larger(size: u8) -> f64 { match size { 0..=2 => 1.0, 3 => 1.12, 4 => 1.6, 5 => 2.3, _ => 3.0 } }

/// The same for a shop or an office that has a house of its own. They stand side by side as it is,
/// so they get broader by less than a roof does; how much taller they are is in [`taller`].
fn towers_larger(size: u8) -> f64 { match size { 0..=3 => 1.0, 4 => 1.2, 5 => 1.6, _ => 2.0 } }

/// From so high the middle of a city would be flat: its towers stand up more than they do.
pub(super) fn taller(size: u8) -> f32 { match size { 0..=3 => 1.0, 4 => 1.5, 5 => 1.7, _ => 1.8 } }

/// A gap in a row that is seen no more, in metres.
fn closes_m(size: u8) -> f64 { match size { 0..=3 => 5.0, 4 => 12.0, 5 => 30.0, 6 => 60.0, _ => 100.0 } }

/// The longest roof.
fn longest_m(size: u8) -> f64 { match size { 0..=3 => 70.0, 4 => 90.0, 5 => 125.0, 6 => 170.0, _ => 260.0 } }

/// Where a town or a village lies, and how far it reaches.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reach { pub middle: Spot, pub round_m: f64, pub town: Option<TownId> }

impl Reach {
    /// `of` is the town whose own streets these are, and none if they are a village's.
    pub fn of(plots: &[Plot], town: Option<(TownId, Spot)>, around: &Bounds) -> Reach {
        let middle = town.map(|t| t.1).unwrap_or_else(|| {
            let n = plots.len().max(1) as f64;
            let (x, y) = plots.iter().fold((0.0, 0.0), |s, p| { let (x, y) = p.at.m(); (s.0 + x / n, s.1 + y / n) });
            if plots.is_empty() { around.lo.toward(around.hi, 0.5) } else { Spot::from_m(x, y) }
        });
        let mut far: Vec<f64> = plots.iter().map(|p| p.at.far(middle)).collect();
        far.sort_by(f64::total_cmp);
        let round_m = far.get(far.len() * 9 / 10).copied().unwrap_or(0.0) + 40.0;
        Reach { middle, round_m, town: town.map(|t| t.0) }
    }
}

/// One roof.
#[derive(Clone, Copy, Debug)]
pub(super) struct Block {
    /// The house among those it stands for that gives it its walls, its roof and its name.
    pub plot: u32,
    /// Its middle, the way it runs, and which way it looks.
    pub at: Spot,
    pub angle: f64,
    pub faces: f64,
    /// Metres on the sheet, along and across.
    pub long: f64,
    pub deep: f64,
    pub storeys: f64,
    /// One great house that keeps its own form, and not a row.
    pub great: bool,
    /// How long and how deep it may be on its own plots.
    pub room: [f64; 2],
}

/// All that is drawn of a place in patches of one size.
#[derive(Default)]
pub(super) struct Seen {
    pub blocks: Vec<Block>,
    pub ground: Vec<Ring>,
    /// Its yards: how much larger each is, or none if it is not seen from there.
    pub yards: BTreeMap<SiteId, Option<Moved>>,
}

/// What nothing may be drawn on, however large it is seen.
struct Shut { near: Near, stretches: Vec<([f64; 2], [f64; 2], f64)>, taken: Vec<(Frame, Oblong)>, near_taken: Near }

impl Shut {
    fn of(here: &Here, around: &Bounds, size: u8) -> Shut {
        let sight = here.sight;
        let wide = around.grown(200.0);
        let mut s = Shut { near: Near::over(box4(&wide), 60.0), stretches: Vec::new(), taken: Vec::new(), near_taken: Near::over(box4(&wide), 40.0) };
        let mut lay = |line: &[Spot], half: f64| {
            for w in line.windows(2) {
                let b = Bounds::of(w).grown(half);
                if !b.meets(&wide) { continue; }
                s.near.put(box4(&b), s.stretches.len() as u32);
                s.stretches.push(({ let m = w[0].m(); [m.0, m.1] }, { let m = w[1].m(); [m.0, m.1] }, half));
            }
        };
        for (id, _) in here.ix.reaches_in(&wide.grown(400.0)) {
            let r = &sight.land.reaches[id];
            // A brook that is not drawn there keeps no more than its bed, or a town had a bare lane through
            // it and no water to be seen.
            let bed = r.bed_m() as f64 / 2.0;
            lay(&r.line.0, if crate::water::is_drawn(&sight.land, id, size) { crate::water::half_m(r, size).min(bed + 60.0) + 2.0 } else { bed });
        }
        // A railway keeps its bed. Roads run through the town as its streets.
        let bars = |k: &facts::WayKind| matches!(k.medium, facts::Medium::Rail | facts::Medium::Canal) && k.wide_m > 5.0;
        for id in sight.ways.links_in(&wide, sight.day) {
            let l = &sight.ways.links[id];
            if !sight.facts.way_kinds.get(l.kind).is_some_and(bars) || sight.ways.is_natural(id) { continue; }
            let half = super::around::half_way(sight, id).max(super::ways::least_half_m(size));
            for line in super::around::above_ground(l) { lay(&line, half); }
        }
        for (_, k, plan, half) in super::around::rising(here, &wide) {
            if !bars(k) { continue; }
            for line in super::around::over_ground(&plan.line, &plan.pieces) { lay(&line, half.max(super::ways::least_half_m(size))); }
        }
        s
    }

    fn is_free(&self, here: &Here, f: &Frame, o: &Oblong) -> bool {
        let ring = f.ring(*o);
        let around = box4(&ring.bounds());
        for i in self.near_taken.meeting(around) {
            let (g, p) = &self.taken[i as usize];
            if meets_house(f, o, g, p) { return false; }
        }
        let [u, v] = o.middle();
        let mut looks: Vec<[f64; 2]> = ring.0.iter().map(|s| { let m = s.m(); [m.0, m.1] }).collect();
        for t in [0.25, 0.5, 0.75] { looks.push(f.metres(o.u0 + o.wide() * t, o.v0)); looks.push(f.metres(o.u0 + o.wide() * t, o.v1)); }
        looks.push(f.metres(u, v));
        for i in self.near.meeting(around) {
            let (a, b, half) = self.stretches[i as usize];
            if looks.iter().any(|p| off_stretch(a, b, *p).0 < half) { return false; }
        }
        looks.iter().all(|p| here.sight.land.under(Spot::from_m(p[0], p[1])).is_some_and(|u| !matches!(u.wet, Wet::Sea | Wet::Lake(_))))
    }

    fn take(&mut self, f: Frame, o: Oblong) {
        self.near_taken.put(box4(&f.ring(o).bounds()), self.taken.len() as u32);
        self.taken.push((f, o));
    }
}

/// What is seen of a place in patches of a size.
pub(super) fn seen(here: &Here, place: &Place, size: u8) -> Seen {
    let reach = &place.reach;
    let mut out = Seen::default();
    let around = place.around.grown(150.0);
    let mut shut = Shut::of(here, &around, size);
    out.yards = yards(here, place, size, &mut shut);
    out.ground = ground(here, place, size, &out.yards);

    let mut all = great(place);
    all.extend(rows(place, reach, size));
    let times = larger(size);
    let village = reach.town.is_none();
    // Of a village no more is left in the end than says that one lies there.
    let few = if village && size > 5 { 0.5 } else { 1.0 };
    for b in all {
        if few < 1.0 && !luck(place.plots[b.plot as usize].key, "a roof of a village").happens(few) { continue; }
        // As deep as it may be, and where the next row is in the way less.
        let times = if b.great || size <= FROM_SIZE { times } else { times * (1.0 + 0.3 * inner(b.at.far(reach.middle), reach)) };
        for part in [1.0, 0.72, 0.5] {
            let less = if part < 1.0 { 0.85 } else { 1.0 };
            let (long, deep) = if b.great { (b.long * times * less, b.deep * times * less) } else { (b.long, (b.deep * times * part).max(b.deep * 0.9)) };
            let (long, deep) = (long.min(b.room[0].max(b.long * less)), deep.min(b.room[1].max(b.deep * less)));
            // It stands at its own street, and grows away from it.
            let back = b.at.step(b.faces + maths::PI, (deep - b.deep) / 2.0);
            let f = Frame::new(back, b.angle);
            let o = Oblong::about(0.0, 0.0, long, deep);
            if !shut.is_free(here, &f, &o) { continue; }
            shut.take(f, o);
            out.blocks.push(Block { at: back, long, deep, ..b });
            break;
        }
    }
    out
}

/// Houses that nobody takes for a row: a tower, a slab, a block round its court.
fn is_great(p: &Plot) -> bool { p.storeys >= 6 || matches!(p.body.style, Style::CourtBlock | Style::Tower | Style::Slab | Style::BalconyFlats | Style::SteppedFlats | Style::LowFlats) }

fn great(place: &Place) -> Vec<Block> {
    let mut out: Vec<Block> = place
        .plots
        .iter()
        .enumerate()
        .filter(|(_, p)| is_great(p) && p.rising.is_none() && p.fell.is_none())
        .map(|(i, p)| {
            let faces = p.angle - p.side * QUARTER;
            let (long, deep) = (p.body.wide * LARGE, p.body.deep * LARGE);
            let room = [p.body.front, p.deep - p.body.back];
            let room = if p.body.endways { [room[1], room[0]] } else { room };
            Block { plot: i as u32, at: p.stands(), angle: if p.body.endways { p.angle + QUARTER } else { p.angle }, faces: if p.body.endways { faces + QUARTER } else { faces }, long, deep, storeys: p.storeys as f64, great: true, room }
        })
        .collect();
    // The tallest first: they are what one knows a city by.
    out.sort_by(|a, b| (b.storeys * b.long * b.deep).total_cmp(&(a.storeys * a.long * a.deep)).then(a.plot.cmp(&b.plot)));
    out
}

/// Houses side by side as one roof each.
fn rows(place: &Place, reach: &Reach, size: u8) -> Vec<Block> {
    let mut lines: BTreeMap<(StreetId, bool, i64), Vec<u32>> = BTreeMap::new();
    for (i, p) in place.plots.iter().enumerate() {
        if is_great(p) || p.rising.is_some() || p.fell.is_some() { continue; }
        // A court is not seen from so high, behind what stands before it.
        if p.behind > 0.0 && size > FROM_SIZE { continue; }
        lines.entry((p.street, p.side > 0.0, (p.behind / 6.0) as i64)).or_default().push(i as u32);
    }
    let (gap_m, long_m) = (closes_m(size), longest_m(size));
    let mut out: Vec<Block> = Vec::new();
    for mut list in lines.into_values() {
        list.sort_by(|a, b| place.plots[*a as usize].along.total_cmp(&place.plots[*b as usize].along));
        let mut run: Vec<u32> = Vec::new();
        for i in list {
            let p = &place.plots[i as usize];
            let goes_on = run.last().is_some_and(|l| {
                let (q, first) = (&place.plots[*l as usize], &place.plots[run[0] as usize]);
                let gap = p.along - half_front(p) - q.along - half_front(q);
                // A villa keeps its garden longer than a cottage in a row its yard.
                // Toward the market nothing is open but the streets.
                let most = if joins(p.body.style) && joins(q.body.style) { gap_m } else { gap_m * 0.45 } * (1.0 + 1.6 * inner(p.at.far(reach.middle), reach));
                gap <= most
                    && (p.along + half_front(p) - first.along + half_front(first)) <= long_m
                    && off(p.angle, first.angle).abs() < 0.3
                    && (p.storeys as f64 - q.storeys as f64).abs() <= if size > 4 { 9.0 } else { 1.0 }
            });
            if !goes_on { out.extend(row(place, &run)); run.clear(); }
            run.push(i);
        }
        out.extend(row(place, &run));
    }
    // The long ones first, and those nearer to the middle among equals.
    out.sort_by_cached_key(|b| ((-b.long * 0.1).round() as i64, b.at.far(reach.middle) as i64, b.plot));
    out
}

/// 1 about the market of a town, 0 where its last streets are.
fn inner(far: f64, reach: &Reach) -> f64 { if reach.town.is_none() { 0.0 } else { 1.0 - maths::ease(0.12, 0.7, far / reach.round_m.max(1.0)) } }

fn half_front(p: &Plot) -> f64 { let g = p.ground(); g.wide() / 2.0 }

fn row(place: &Place, run: &[u32]) -> Option<Block> {
    let (first, last) = (&place.plots[*run.first()? as usize], &place.plots[*run.last()? as usize]);
    let (a, b) = (first.frame().spot(-half_front(first), 0.0), last.frame().spot(half_front(last), 0.0));
    let angle = toward(a, b);
    let n = run.len() as f64;
    let (mut deep, mut back, mut floors, mut wide, mut plot_m) = (0.0f64, 0.0, 0.0, 0.0, 0.0f64);
    for i in run {
        let p = &place.plots[*i as usize];
        deep = deep.max(p.body.reach - p.body.back);
        plot_m = plot_m.max(p.deep - p.body.back);
        back += (p.behind + p.body.back) / n;
        floors += p.storeys as f64 * p.body.wide;
        wide += p.body.wide;
    }
    // Whoever has most of the front gives the row its walls and its roof.
    let plot = *run.iter().max_by(|a, b| place.plots[**a as usize].body.wide.total_cmp(&place.plots[**b as usize].body.wide).then(b.cmp(a)))?;
    let faces = angle - first.side * QUARTER;
    let out = angle + first.side * QUARTER;
    let front = a.toward(b, 0.5).step(out, back);
    let long = a.far(b).max(6.0);
    Some(Block { plot, at: front.step(out, deep / 2.0), angle, faces, long, deep, storeys: (floors / wide.max(0.1)).round().max(1.0), great: false, room: [long, plot_m] })
}

// ---------------------------------------------------------------- yards

/// How a yard of a town is known from afar.
fn is_mark(here: &Here, site: &Site) -> Option<u8> {
    let all = &here.sight.facts;
    match site.what {
        SiteUse::Public(b) => match all.builds.get(b).map_or("", |b| b.name.as_str()) {
            "church" => Some(0),
            "town_hall" => Some(1),
            _ => None,
        },
        SiteUse::Works | SiteUse::Mine => Some(2),
        _ => None,
    }
}

/// A house of business in a street of the middle, and how many storeys its floors make on its ground.
pub(super) fn storeys_of_business(here: &Here, id: SiteId) -> Option<f64> {
    let (sight, site) = (here.sight, &here.sight.land.sites[id]);
    if !matches!(site.what, SiteUse::Works) { return None; }
    if here.ix.works_on.get(&id).map_or(0, |w| w.len()) + here.ix.beside.contains_key(&id) as usize != 1 { return None; }
    let floors: f64 = here.ix.parts_on(&sight.board, id).map(|p| sight.facts.builds.get(p.0).filter(|b| matches!(b.kind, facts::BuildKind::Office | facts::BuildKind::Shop) && b.name != "studio").map_or(f64::MIN, |b| b.floor_m2 * p.2 as f64 * (b.storeys[0].max(1) + b.storeys[1].max(1)) as f64 / 2.0)).sum();
    let storeys = floors / site.edge.area_m2().max(1.0);
    (storeys > 0.8).then_some(storeys)
}

/// Which yards are drawn, where, and how much larger: from further off only the church, the great
/// works and the parks are left.
fn yards(here: &Here, place: &Place, size: u8, shut: &mut Shut) -> BTreeMap<SiteId, Option<Moved>> {
    let (sight, reach) = (here.sight, &place.reach);
    let mut out = BTreeMap::new();
    let near = |s: &Site| if reach.town.is_some() { s.town == reach.town && s.edge.middle().far(reach.middle) < reach.round_m * 1.5 + 350.0 } else { s.edge.middle().far(reach.middle) < reach.round_m + 200.0 };
    let mut list: Vec<(u8, i64, SiteId)> = Vec::new();
    let mut towers: Vec<(i64, SiteId)> = Vec::new();
    for id in sight.land.sites_in(&place.around.grown(YARDS_M), sight.day) {
        let s = &sight.land.sites[id];
        if matches!(here.looks(id), SiteUse::Way(_) | SiteUse::Reservoir) || !near(s) { continue; }
        let far = s.edge.middle().far(reach.middle);
        let floor: f64 = here.ix.parts_on(&sight.board, id).map(|p| sight.facts.builds.get(p.0).map_or(0.0, |b| b.floor_m2 * p.2 as f64)).sum();
        // The church in the middle before the others, the works with the most floor, the largest park. And
        // before any works what stands in the middle, the tallest first.
        if let Some(storeys) = storeys_of_business(here, id) { towers.push(((-storeys * 100.0) as i64, id)); continue; }
        let first = match is_mark(here, s) { Some(2) => (-floor - s.edge.area_m2() * 1.0e-3) as i64, Some(_) => far as i64, None => -(s.edge.area_m2() as i64) };
        list.push((is_mark(here, s).unwrap_or(3), first, id));
    }
    list.sort_unstable();
    towers.sort_unstable();
    let many = match size { 0..=4 => usize::MAX, 5 => 70, 6 => 30, _ => 10 };
    for (n, (_, id)) in towers.into_iter().enumerate() {
        let s = &sight.land.sites[id];
        let times = towers_larger(size);
        let m = Moved { from: s.edge.middle(), apart: 1.0, larger: times };
        out.insert(id, (n < many).then_some(m));
        if n >= many { continue; }
        let (f, o) = oblong_of(&Ring(s.edge.0.iter().map(|p| m.of(*p)).collect()));
        shut.take(f, o);
    }
    let village = reach.town.is_none();
    // How many churches, halls and works are left, and how large the least of the other yards is.
    let (most, least_m2): ([usize; 3], f64) = match size {
        0..=3 => ([usize::MAX; 3], 0.0),
        4 => ([usize::MAX, 2, 40], 2500.0),
        5 => ([4, 1, 9], 12_000.0),
        6 => ([1, 0, 4], 40_000.0),
        _ => ([1, 0, 2], 200_000.0),
    };
    let mut met = [0usize; 3];
    for (kind, _, id) in list {
        let s = &sight.land.sites[id];
        out.insert(id, None);
        let mark = kind < 3;
        if mark {
            met[kind as usize] += 1;
            if met[kind as usize] > most[kind as usize] || (village && size > 4) { continue; }
        } else if s.edge.area_m2() < least_m2 { continue; }
        let middle = s.edge.middle();
        let park = matches!(s.what, SiteUse::Park);
        // A yard keeps its ground, and what stands in it grows no further than that allows. Only a church
        // stands out, and the chimneys of a works (`works::from_afar`).
        let larger = if kind == 0 { marks_larger(size) } else if park { 1.0 } else { larger(size).min(1.15) };
        let m = Moved { from: middle, apart: 1.0, larger };
        let ring = Ring(s.edge.0.iter().map(|p| m.of(*p)).collect());
        let (f, o) = oblong_of(&ring);
        if size > FROM_SIZE && !park && !shut.is_free(here, &f, &Oblong { u0: o.u0 * 0.7, v0: o.v0 * 0.7, u1: o.u1 * 0.7, v1: o.v1 * 0.7 }) && !(kind == 0 && met[0] == 1) { continue; }
        shut.take(f, o);
        out.insert(id, Some(m));
    }
    out
}

/// The oblong round an outline, along its longest side.
fn oblong_of(r: &Ring) -> (Frame, Oblong) {
    let n = r.0.len();
    let Some((a, c)) = (0..n).map(|i| (r.0[i], r.0[(i + 1) % n])).max_by(|x, y| x.0.far(x.1).total_cmp(&y.0.far(y.1))) else { return (Frame::new(Spot::default(), 0.0), Oblong::default()) };
    let f = Frame::new(r.middle(), toward(a, c));
    let mut o = Oblong { u0: f64::MAX, v0: f64::MAX, u1: f64::MIN, v1: f64::MIN };
    for s in &r.0 {
        let [u, v] = f.uv(*s);
        o = Oblong { u0: o.u0.min(u), v0: o.v0.min(v), u1: o.u1.max(u), v1: o.v1.max(v) };
    }
    (f, o)
}

// ---------------------------------------------------------------- the ground

/// The ground of a place as one shape: its streets with their plots, its yards, and what is shut in
/// between them. Rivers and the sea are cut out of it by whoever lays the ground.
fn ground(here: &Here, place: &Place, size: u8, yards: &BTreeMap<SiteId, Option<Moved>>) -> Vec<Ring> {
    let land = &here.sight.land;
    let each = match size { 0..=3 => 14.0, 4 => 22.0, 5 => 34.0, 6 => 55.0, _ => 90.0 };
    // Gaps no wider than twice this are closed.
    let closes = match size { 0..=3 => 34.0, 4 => 48.0, 5 => 70.0, _ => 110.0 };
    let margin = 3.0 * each + closes;
    let around = place.around.grown(margin + 60.0);
    let ((w, s), (e, n)) = (around.lo.m(), around.hi.m());
    let each = f64::max(each, ((e - w).max(n - s)) / 900.0);
    let (wide, tall) = (((e - w) / each).ceil() as usize + 1, ((n - s) / each).ceil() as usize + 1);
    let mut on = vec![false; wide * tall];
    let mut mark = |x: f64, y: f64, r: f64| {
        let (i0, i1) = ((((x - r - w) / each).floor().max(0.0)) as usize, (((x + r - w) / each).ceil() as usize).min(wide - 1));
        let (j0, j1) = ((((y - r - s) / each).floor().max(0.0)) as usize, (((y + r - s) / each).ceil() as usize).min(tall - 1));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (cx, cy) = (w + (i as f64 + 0.5) * each, s + (j as f64 + 0.5) * each);
                if (cx - x).powi(2) + (cy - y).powi(2) <= r * r { on[j * wide + i] = true; }
            }
        }
    };
    for p in &place.plots {
        // From the paving to the end of its plot.
        let f = p.frame();
        let deep = (p.deep + 4.0).max(each);
        let steps = (deep / each).ceil() as i32;
        for k in 0..=steps {
            let c = f.metres(0.0, p.side * deep * k as f64 / steps.max(1) as f64);
            mark(c[0], c[1], (p.body.front / 2.0 + 3.0).max(each * 0.75));
        }
    }
    // A yard of which nothing is seen from there would be an empty floor.
    for id in yards.iter().filter(|y| y.1.is_some() || size <= FROM_SIZE).map(|y| *y.0) {
        let site = &land.sites[id];
        let b = site.edge.bounds();
        let ((x0, y0), (x1, y1)) = (b.lo.m(), b.hi.m());
        let (mut y, step) = (y0, each * 0.8);
        while y <= y1 {
            let mut x = x0;
            while x <= x1 {
                if site.edge.holds(Spot::from_m(x, y)) { mark(x, y, each * 0.75); }
                x += step;
            }
            y += step;
        }
    }
    let r = (closes / each).round().max(1.0) as i64;
    let closed = shrunk(&spread(&on, wide, tall, r), wide, tall, r);
    outlines(&closed, wide, tall)
        .into_iter()
        .map(|ring| Ring(ring.into_iter().map(|[x, y]| Spot::from_m(w + x * each, s + y * each)).collect()))
        .filter(|r| r.0.len() >= 3 && r.area_m2() > 900.0)
        .collect()
}

/// Every square within so many of one that is marked, in a round.
fn spread(on: &[bool], wide: usize, tall: usize, r: i64) -> Vec<bool> {
    let far = distances(on, wide, tall);
    far.into_iter().map(|d| d <= (r * r) as f32).collect()
}
/// Those that are further than so many from one that is not.
fn shrunk(on: &[bool], wide: usize, tall: usize, r: i64) -> Vec<bool> {
    let off: Vec<bool> = on.iter().map(|o| !o).collect();
    let far = distances(&off, wide, tall);
    far.into_iter().map(|d| d > (r * r) as f32).collect()
}

/// The square of how far each square is from the nearest that is marked, exactly: first along
/// the rows, then across them.
fn distances(on: &[bool], wide: usize, tall: usize) -> Vec<f32> {
    const FAR: f32 = 1.0e9;
    let mut along = vec![FAR; wide * tall];
    for j in 0..tall {
        let row = j * wide;
        let mut last = FAR;
        for i in 0..wide {
            last = if on[row + i] { 0.0 } else { last + 1.0 };
            along[row + i] = last;
        }
        last = FAR;
        for i in (0..wide).rev() {
            last = if on[row + i] { 0.0 } else { last + 1.0 };
            along[row + i] = along[row + i].min(last);
        }
    }
    // No gap that is closed is wider than this.
    const REACH: i64 = 9;
    let mut out = vec![FAR; wide * tall];
    for j in 0..tall as i64 {
        for d in -REACH..=REACH {
            let k = j + d;
            if k < 0 || k >= tall as i64 { continue; }
            for i in 0..wide {
                let a = along[k as usize * wide + i];
                let at = &mut out[j as usize * wide + i];
                *at = at.min(a * a + (d * d) as f32);
            }
        }
    }
    out
}

/// The edges of what is marked, without the holes in it, smoothed: corners in squares.
fn outlines(on: &[bool], wide: usize, tall: usize) -> Vec<Vec<[f64; 2]>> {
    let is = |i: i64, j: i64| i >= 0 && j >= 0 && (i as usize) < wide && (j as usize) < tall && on[j as usize * wide + i as usize];
    // Each edge between a square that is marked and one that is not, the marked one to its left.
    let mut next: BTreeMap<(i64, i64), Vec<(i64, i64)>> = BTreeMap::new();
    for j in 0..tall as i64 {
        for i in 0..wide as i64 {
            if !is(i, j) { continue; }
            if !is(i, j - 1) { next.entry((i, j)).or_default().push((i + 1, j)); }
            if !is(i + 1, j) { next.entry((i + 1, j)).or_default().push((i + 1, j + 1)); }
            if !is(i, j + 1) { next.entry((i + 1, j + 1)).or_default().push((i, j + 1)); }
            if !is(i - 1, j) { next.entry((i, j + 1)).or_default().push((i, j)); }
        }
    }
    let mut out = Vec::new();
    while let Some((&start, _)) = next.iter().next() {
        let mut ring: Vec<(i64, i64)> = vec![start];
        let mut at = start;
        let mut came = (0i64, 0i64);
        loop {
            let Some(ways) = next.get_mut(&at) else { break };
            // Where two squares touch at a corner the way that turns left stays with its own.
            let k = if ways.len() > 1 { (0..ways.len()).max_by_key(|k| { let d = (ways[*k].0 - at.0, ways[*k].1 - at.1); came.0 * d.1 - came.1 * d.0 }).unwrap_or(0) } else { 0 };
            let to = ways.swap_remove(k);
            if ways.is_empty() { next.remove(&at); }
            came = (to.0 - at.0, to.1 - at.1);
            at = to;
            if at == start { break; }
            ring.push(at);
        }
        let twice: i64 = (0..ring.len()).map(|i| { let (a, b) = (ring[i], ring[(i + 1) % ring.len()]); a.0 * b.1 - b.0 * a.1 }).sum();
        // A hole turns the other way.
        if twice <= 6 { continue; }
        out.push(eased(ring.into_iter().map(|p| [p.0 as f64, p.1 as f64]).collect()));
    }
    out
}

/// Steps taken off: every corner drawn to the middle of those round it, and then only as many as
/// say the shape.
fn eased(ring: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let n = ring.len();
    if n < 12 { return ring; }
    let mut p = ring;
    for _ in 0..3 {
        p = (0..n).map(|i| { let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); [(a[0] + 2.0 * b[0] + c[0]) / 4.0, (a[1] + 2.0 * b[1] + c[1]) / 4.0] }).collect();
    }
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(n / 2);
    for (i, q) in p.iter().enumerate() {
        // One that lies on the line between the last and the next says nothing.
        if let Some(last) = out.last() {
            let next = p[(i + 1) % n];
            let (long, bent) = (maths::hypot(next[0] - last[0], next[1] - last[1]), ((next[0] - last[0]) * (q[1] - last[1]) - (next[1] - last[1]) * (q[0] - last[0])).abs());
            if long < 14.0 && bent < 0.22 * long.max(0.1) { continue; }
        }
        out.push(*q);
    }
    out
}

/// Kept with the place, so that every patch of a size asks for the same, for as long as the yards round it are the same.
/// They lie further out than what decides where its houses stand (`places::mark`): a works that opens beyond the last
/// house changes nothing in the streets, and is seen from afar all the same. And whoever turns back to an earlier day
/// must not find one there that nobody has built yet.
pub(super) fn of(here: &Here, place: &Place, size: u8) -> Arc<Seen> {
    let mark = yards_mark(here, place);
    if let Ok(known) = place.afar.lock() { if let Some((_, s)) = known.get(&size).filter(|k| k.0 == mark) { return s.clone(); } }
    let new = Arc::new(seen(here, place, size));
    if let Ok(mut known) = place.afar.lock() { known.insert(size, (mark, new.clone())); }
    new
}

/// How far beyond the last houses of a place its yards lie.
const YARDS_M: f64 = 400.0;

/// One number for all the yards that a place could have.
fn yards_mark(here: &Here, place: &Place) -> u64 {
    let (sight, mut k) = (here.sight, Key(0xafa7));
    for id in sight.land.sites_in(&place.around.grown(YARDS_M), sight.day) {
        let s = &sight.land.sites[id];
        if matches!(s.what, SiteUse::Way(_)) { continue; }
        k = k.and(id.0 as u64).and(s.edge.twice_area() as u64);
        k = here.ix.parts_on(&sight.board, id).fold(k, |k, p| k.and(p.2.to_bits() as u64));
    }
    k.0
}
