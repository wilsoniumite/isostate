//! Finding things by place: what stands in which box of a wide sheet of boxes. The boxes
//! are a drawer to look things up in and nothing more; no rule can tell where they lie.
//!
//! A copy of the land is handed to the picture every so often, so each list here is
//! shared between copies until one of them is changed.

use crate::{Land, SiteUse, Tract, ask, shapes};
use base::geo::Bounds;
use base::*;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Boxes of one size over a sheet. What lies beyond the sheet is kept in the boxes at its
/// border.
#[derive(Clone, Debug)]
pub(crate) struct Cells<T> {
    lo: Spot,
    wide: i64,
    tall: i64,
    step: i64,
    boxes: Vec<Vec<T>>,
}

impl<T> Default for Cells<T> {
    fn default() -> Self { Self { lo: Spot::default(), wide: 0, tall: 0, step: 1, boxes: Vec::new() } }
}

impl<T: Copy + Ord> Cells<T> {
    pub fn over(area: &Bounds, step_m: f64) -> Self {
        let step = ((step_m * geo::CM_IN_M) as i64).max(1);
        let along = |lo: i32, hi: i32| ((hi as i64 - lo as i64).max(0) / step + 1).max(1);
        let (wide, tall) = (along(area.lo.x, area.hi.x), along(area.lo.y, area.hi.y));
        Self { lo: area.lo, wide, tall, step, boxes: (0..wide * tall).map(|_| Vec::new()).collect() }
    }

    fn cell(&self, s: Spot) -> (i64, i64) {
        (
            (s.x as i64 - self.lo.x as i64).div_euclid(self.step).clamp(0, (self.wide - 1).max(0)),
            (s.y as i64 - self.lo.y as i64).div_euclid(self.step).clamp(0, (self.tall - 1).max(0)),
        )
    }

    fn put_in(&mut self, x: i64, y: i64, what: T) {
        let b = &mut self.boxes[(y * self.wide + x) as usize];
        if b.last() != Some(&what) { b.push(what); }
    }

    /// Into every box that meets these bounds.
    pub fn put(&mut self, around: &Bounds, what: T) {
        if self.boxes.is_empty() || around.lo.x > around.hi.x { return; }
        let ((x0, y0), (x1, y1)) = (self.cell(around.lo), self.cell(around.hi));
        for y in y0..=y1 {
            for x in x0..=x1 { self.put_in(x, y, what); }
        }
    }

    /// Into every box that a line comes near. A long railway fills few boxes this way.
    pub fn put_line(&mut self, line: &[Spot], near_m: f64, what: T) {
        for w in line.windows(2) {
            // A long straight stretch is taken in pieces no longer than a box.
            let n = (w[0].far(w[1]) * geo::CM_IN_M / self.step as f64).ceil().max(1.0) as i32;
            for i in 0..n {
                let (a, b) = (w[0].toward(w[1], i as f64 / n as f64), w[0].toward(w[1], (i + 1) as f64 / n as f64));
                self.put(&Bounds::of(&[a, b]).grown(near_m), what);
            }
        }
    }

    /// Into every box an outline touches or covers.
    pub fn put_ring(&mut self, ring: &Ring, what: T) {
        if self.boxes.is_empty() || ring.0.is_empty() { return; }
        let around = ring.bounds();
        let ((x0, y0), (x1, y1)) = (self.cell(around.lo), self.cell(around.hi));
        if (x1 - x0 + 1) * (y1 - y0 + 1) <= 9 { return self.put(&around, what); }
        let mut round = ring.0.clone();
        round.push(ring.0[0]);
        self.put_line(&round, 0.0, what);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let middle = Spot::new(
                    (self.lo.x as i64 + x * self.step + self.step / 2) as i32,
                    (self.lo.y as i64 + y * self.step + self.step / 2) as i32,
                );
                if ring.holds(middle) { self.put_in(x, y, what); }
            }
        }
    }

    pub fn at(&self, s: Spot) -> &[T] {
        if self.boxes.is_empty() { return &[]; }
        let (x, y) = self.cell(s);
        &self.boxes[(y * self.wide + x) as usize]
    }

    /// Whatever may meet these bounds, each once, in order. A little too much, never too
    /// little.
    pub fn meeting(&self, around: &Bounds) -> Vec<T> {
        if self.boxes.is_empty() || around.lo.x > around.hi.x { return Vec::new(); }
        let ((x0, y0), (x1, y1)) = (self.cell(around.lo), self.cell(around.hi));
        let mut out = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 { out.extend_from_slice(&self.boxes[(y * self.wide + x) as usize]); }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The nearest thing by a measure in metres, looking outward ring by ring until
    /// nothing nearer can come. `far` gives None for what does not count.
    pub fn nearest(&self, s: Spot, far: impl FnMut(T) -> Option<f64>) -> Option<(T, f64)> { self.nearest_within(s, f64::INFINITY, far) }

    /// The same, but it gives up once nothing can come any more that lies as near as this.
    /// What it finds may still lie farther away.
    pub fn nearest_within(&self, s: Spot, most_m: f64, mut far: impl FnMut(T) -> Option<f64>) -> Option<(T, f64)> {
        if self.boxes.is_empty() { return None; }
        let (cx, cy) = self.cell(s);
        let step_m = self.step as f64 / geo::CM_IN_M;
        let mut best: Option<(T, f64)> = None;
        let mut seen: Vec<T> = Vec::new();
        for ring in 0..=self.wide.max(self.tall) {
            let looked_m = (ring - 1) as f64 * step_m;
            if looked_m > most_m || best.is_some_and(|b| b.1 <= looked_m) { break; }
            for y in (cy - ring).max(0)..=(cy + ring).min(self.tall - 1) {
                let whole = (y - cy).abs() == ring;
                let mut x = cx - ring;
                while x <= cx + ring {
                    if x >= 0 && x < self.wide {
                        for &t in &self.boxes[(y * self.wide + x) as usize] {
                            if seen.contains(&t) { continue; }
                            if seen.len() < 64 { seen.push(t); }
                            if let Some(d) = far(t) {
                                if best.is_none_or(|b| d < b.1 || (d == b.1 && t < b.0)) { best = Some((t, d)); }
                            }
                        }
                    }
                    // Inside the ring everything has been looked at already.
                    x += if whole { 1 } else { (2 * ring).max(1) };
                }
            }
        }
        best
    }
}

/// Everything that is looked for by place.
#[derive(Clone, Debug, Default)]
pub(crate) struct Near {
    /// The tracts of the first day. Those cut from them are found through them.
    pub tracts: Arc<Cells<TractId>>,
    /// All sites, gone ones too.
    pub sites: Arc<Cells<SiteId>>,
    pub streets: Arc<Cells<StreetId>>,
    pub reaches: Arc<Cells<ReachId>>,
    /// Where land meets lake or sea.
    pub shore: Arc<Cells<Spot>>,
    /// Lakes made by people.
    pub ponds: Arc<Cells<LakeId>>,
    /// Places in `Land::shaped`, in the order things were done, each with how far it reaches. In a town every house and works has levelled its ground, three hundred in one box in 1836, and
    /// whoever looks at a spot passes them all: so what is not there is told from the list itself.
    pub shaped: Arc<Cells<(u32, Bounds)>>,
    /// Who may hold something in which tract. Whoever held it once may still stand here.
    pub who: Arc<BTreeSet<(Party, TractId)>>,
    /// The same of sites, and of houses by their street.
    pub yards: Arc<BTreeSet<(Party, SiteId)>>,
    pub houses: Arc<BTreeSet<(Party, StreetId)>>,
}

/// How far from an outline a bank or a cutting can reach, in metres.
pub(crate) const BANK_REACHES_M: f64 = 60.0;

impl Near {
    pub fn put_site(&mut self, id: SiteId, what: SiteUse, edge: &Ring) {
        let sites = Arc::make_mut(&mut self.sites);
        match what {
            SiteUse::Way(_) => {
                let mut round = edge.0.clone();
                round.extend(edge.0.first().copied());
                sites.put_line(&round, 0.0, id);
            }
            _ => sites.put_ring(edge, id),
        }
    }
    pub fn put_shape(&mut self, at: u32, edge: &Ring) {
        let reaches = edge.bounds().grown(BANK_REACHES_M);
        Arc::make_mut(&mut self.shaped).put(&reaches, (at, reaches));
    }
    pub fn put_holders(&mut self, id: TractId, tract: &Tract) {
        for h in &tract.held { self.put_holder(h.holder, id); }
    }
    pub fn put_holder(&mut self, who: Party, id: TractId) {
        note(&mut self.who, who, id);
    }
    pub fn put_yard(&mut self, who: Party, id: SiteId) { note(&mut self.yards, who, id); }
    pub fn put_houses(&mut self, who: Party, id: StreetId) { note(&mut self.houses, who, id); }
    /// Whatever somebody may have of a kind, in the order of the ids.
    pub fn all_of<T: Id + Ord>(list: &BTreeSet<(Party, T)>, who: Party) -> Vec<T> {
        list.range((who, T::new(0))..=(who, T::new(u32::MAX as usize))).map(|x| x.1).collect()
    }
    pub fn held_by(&self, who: Party) -> Vec<TractId> {
        self.who.range((who, TractId(0))..=(who, TractId(u32::MAX))).map(|w| w.1).collect()
    }
}

fn note<T: Ord + Copy>(list: &mut Arc<BTreeSet<(Party, T)>>, who: Party, id: T) {
    if who != Party::Nobody && !list.contains(&(who, id)) { Arc::make_mut(list).insert((who, id)); }
}

/// Fills every drawer from what the land holds.
pub(crate) fn wake(land: &mut Land) {
    if land.terrain.finder.starts.is_empty() && !land.terrain.triangles.is_empty() {
        Arc::make_mut(&mut land.terrain).wake();
    }
    let mut area = land.region.outline.bounds();
    for (_, t) in land.tracts.iter().filter(|(_, t)| t.from.is_none()) {
        let b = t.edge.bounds();
        area = area.with(b.lo).with(b.hi);
    }
    if area.lo.x > area.hi.x { return; }
    let area = area.grown(100.0);

    let mut tracts = Cells::over(&area, 2_000.0);
    let mut shore = Cells::over(&area, 2_000.0);
    for (id, t) in land.tracts.iter().filter(|(_, t)| t.from.is_none()) {
        tracts.put(&t.edge.bounds(), id);
        // The shore is where a piece of water has land beside it. It is found from the first
        // day's tracts alone, so a land read back has the same shore as one lived through.
        if !ask::lies_under_water(land, t) { continue; }
        let mut round: Vec<TractId> = t.beside.iter().map(|b| ask::as_of(land, b.tract, crate::cut::LONG_AGO)).collect();
        round.sort_unstable();
        round.dedup();
        for b in round {
            let other = &land.tracts[b];
            if ask::lies_under_water(land, other) { continue; }
            for (p, q) in shapes::shared(&t.edge, &other.edge) {
                shore.put(&Bounds::of(&[p]), p);
                shore.put(&Bounds::of(&[q]), q);
            }
        }
    }
    let mut reaches = Cells::over(&area, 2_000.0);
    for (id, r) in land.reaches.iter() { reaches.put_line(&r.line.0, r.bed_m() as f64 / 2.0, id); }
    let mut streets = Cells::over(&area, 1_000.0);
    for (id, s) in land.streets.iter() { streets.put_line(&s.line.0, 0.0, id); }
    let mut ponds = Cells::over(&area, 2_000.0);
    for (id, p) in land.lakes.iter().filter(|(_, p)| p.dam.is_some()) { ponds.put(&p.edge.bounds(), id); }

    land.near = Near {
        tracts: Arc::new(tracts),
        sites: Arc::new(Cells::over(&area, 1_000.0)),
        streets: Arc::new(streets),
        reaches: Arc::new(reaches),
        shore: Arc::new(shore),
        ponds: Arc::new(ponds),
        shaped: Arc::new(Cells::over(&area, 1_000.0)),
        who: Arc::default(),
        yards: Arc::default(),
        houses: Arc::default(),
    };
    for (id, s) in land.sites.iter() {
        land.near.put_site(id, s.what, &s.edge);
        if s.gone.is_none() { land.near.put_yard(s.holder, id); }
    }
    for (id, s) in land.streets.iter().filter(|(_, s)| s.gone.is_none()) { for h in &s.houses { land.near.put_houses(h.owner, id); } }
    for (i, s) in land.shaped.iter().enumerate() { land.near.put_shape(i as u32, &s.edge); }
    for (id, t) in land.tracts.iter().filter(|(_, t)| t.into.is_empty()) { land.near.put_holders(id, t); }
}
