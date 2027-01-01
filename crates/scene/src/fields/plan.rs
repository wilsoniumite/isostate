//! How one tract is laid out: which piece of it is ploughed, mown, grazed, wooded or wild.
//!
//! The economy knows only how much of a tract is used for what. The picture cuts the tract
//! in two, each half in two again, and so on down to a field, and then hands the pieces
//! out. The cuts run along the slope or across it and bend with it, or go by the stream
//! where the land is flat.
//!
//! **Why nothing jumps.** The cuts belong to the piece of land as it was on the first day
//! and never move. Where farms grow larger the last cuts are left out, one hedge after
//! another, as hedges really were. Where more is ploughed one more piece is handed to the
//! plough, the next best one. A tract that was split keeps the fields it had.

use super::fence::{Fence, Fences};
use crate::When;
use crate::ground::grain::{sway, unit};
use crate::ground::poly::{Lean, Poly, Side};
use crate::ground::relief::{Relief, weights};
use crate::ground::sky::{FARMS, share};
use crate::woods::stands::{Stock, planted_years};
use base::*;
use board::TractLine;
use land::{Land, SiteUse, Tract, Use};
use record::Sight;

/// The most cuts one inside the other.
const DEEPEST: u8 = 10;

/// Directions of a tract: `u` runs along the slope, `v` up it, bent so that lines of one
/// `v` follow the lie of the land. Metres.
#[derive(Clone, Debug)]
struct Frame { from: [f64; 2], along: [f64; 2], slope: f64, high: f64, bends: f64, key: Key }

impl Frame {
    fn of(land: &Land, root: &Tract) -> Frame {
        let (x, y) = root.middle.m();
        const LOOK_M: f64 = 260.0;
        let high = |dx: f64, dy: f64| land.terrain.height_at(Spot::from_m(x + dx, y + dy)).unwrap_or(root.height_m as f64);
        let east = (high(LOOK_M, 0.0) - high(-LOOK_M, 0.0)) / (2.0 * LOOK_M);
        let north = (high(0.0, LOOK_M) - high(0.0, -LOOK_M)) / (2.0 * LOOK_M);
        let slope = maths::hypot(east, north);
        let uphill = maths::atan2(north, east);
        // On level ground fields go by the stream, or by the way the wind of chance blows
        // over the country at large.
        let river = root.river.and_then(|r| land.reaches.get(r)).and_then(|r| {
            let (_, along, far) = r.line.nearest(root.middle)?;
            (far < 900.0).then(|| r.line.at(along)).flatten().map(|a| a.1)
        });
        let flat = river.unwrap_or_else(|| sway([x, y], 9000.0, key_of("lie of the fields")) * maths::PI);
        let angle = if slope > 0.012 { uphill - maths::PI / 2.0 } else { flat };
        Frame { from: [x, y], along: [maths::cos(angle), maths::sin(angle)], slope, high: high(0.0, 0.0), bends: maths::ease(0.01, 0.03, slope), key: root.key }
    }
    fn uv(&self, at: [f64; 2], natural: f64) -> [f64; 2] {
        let (dx, dy) = (at[0] - self.from[0], at[1] - self.from[1]);
        let u = dx * self.along[0] + dy * self.along[1];
        let v = -dx * self.along[1] + dy * self.along[0];
        // How far uphill the next spot of the same height lies.
        let rest = (natural - self.high - self.slope * v) / self.slope.max(0.03);
        let bend = 45.0 * maths::tanh(rest / 45.0) * self.bends;
        [u + 14.0 * sway(at, 410.0, self.key), v + bend + 14.0 * sway(at, 470.0, self.key.and(1))]
    }
}

#[derive(Clone, Copy, Debug)]
enum Next { Lot(u16), Cut(u16) }

/// A straight line in the directions of the tract.
#[derive(Clone, Debug)]
struct Cut { line: Lean, more: Next, less: Next, m2: f64 }

/// The cuts that lie round one lot, and on which side of each it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Path { n: usize, cuts: [(u16, bool); DEEPEST as usize + 2] }

impl Path {
    /// For whoever asks for no fences.
    pub const NONE: Path = Path { n: 0, cuts: [(0, false); DEEPEST as usize + 2] };
    fn with(mut self, cut: u16, more: bool) -> Path {
        if self.n < self.cuts.len() { self.cuts[self.n] = (cut, more); self.n += 1; }
        self
    }
    pub fn cuts(&self) -> &[(u16, bool)] { &self.cuts[..self.n] }
}

/// One field, wood or stretch of open ground.
#[derive(Clone, Debug)]
pub(crate) struct Lot {
    pub what: Use,
    pub key: Key,
    pub m2: f64,
    pub middle: [f64; 2],
    /// Its place among the ploughed or the mown ground of the tract, 0 to 1: decides its crop, and
    /// when its turn comes.
    pub place: f64,
    /// How far it reaches in the directions of the tract: from the least `u` and `v` to the most.
    pub reach: [f64; 4],
    /// The last ground that was taken under the plough here, or laid down to grass.
    pub newest: bool,
    /// An open field is ploughed in strips, each with a crop of its own: where the first
    /// begins, how wide they are.
    pub strips: Option<[f64; 2]>,
    pub fence: Fence,
    /// Only a cut through at least so much ground has a fence on it.
    range_m2: f64,
    /// For gardens and yards of a town: 0 in the middle, 1 at the edge.
    pub outer: f64,
    /// Which way its rows run and its own shade, as the drawing takes them
    /// ([`crate::GroundMesh::tone`]).
    pub tone: [u8; 2],
    /// Where it lies to be ploughed, mown and so on; kept while the lots are handed out.
    lies: Lies,
}

#[derive(Clone, Copy, Debug, Default)]
struct Lies { free: f64, damp: f64, steep: f64, river_m: f64, market_km: f64, street_m: f64 }

#[derive(Clone, Debug)]
pub(crate) struct Plan {
    pub tract: TractId,
    frame: Frame,
    cuts: Vec<Cut>,
    first: Next,
    pub lots: Vec<Lot>,
    pub stock: Stock,
    /// Years since the last trees were planted in rows here.
    pub planted: f64,
}

/// A corner in the directions of the tract and on the sheet.
type Corner = [f64; 4];

impl Plan {
    /// Its fields under the plough and its meadows, each with its place in the order of the tract and
    /// how much of that ground it is.
    pub fn order(&self) -> [super::crops::Order; 2] {
        [Use::Plough, Use::Meadow].map(|what| {
            let list: Vec<&Lot> = self.lots.iter().filter(|l| l.what == what).collect();
            let all = list.iter().map(|l| l.m2).sum::<f64>().max(1.0);
            list.iter().map(|l| (l.at(), (l.m2 / all) as f32)).collect()
        })
    }

    /// From afar no field is asked for that is smaller than `least_m2`: the last cuts are left out then, and each
    /// use lies where it is found when one comes closer.
    pub fn of(sight: &Sight, relief: &Relief, id: TractId, when: When, stock: Stock, least_m2: f64) -> Option<Plan> {
        let land = &*sight.land;
        let t = land.tracts.get(id)?;
        let mut root = t;
        while let Some(r) = root.from.and_then(|p| land.tracts.get(p)) { root = r; }
        let line = sight.board.tracts.get(id);
        let frame = Frame::of(land, root);
        let corners = |ring: &Ring| -> Vec<Corner> {
            // From afar nobody sees each corner of its edge.
            let each = if least_m2 > 0.0 { (ring.0.len() / 12).max(1) } else { 1 };
            ring.0
                .iter()
                .step_by(each)
                .map(|s| {
                    let (x, y) = s.m();
                    let uv = frame.uv([x, y], land.terrain.height_at(*s).unwrap_or(root.height_m as f64));
                    [uv[0], uv[1], x, y]
                })
                .collect()
        };
        let mut plan = Plan { tract: id, frame: frame.clone(), cuts: Vec::new(), first: Next::Lot(0), lots: Vec::new(), stock, planted: planted_years(t, when.day) };
        let mine = corners(&t.edge);
        let farmed = share(t, &FARMS);
        let settled = farmed + share(t, &[Use::Planted, Use::Common, Use::Wood, Use::Town]);
        if settled < 0.002 {
            // Wild country. Nobody has drawn a line in it.
            let what = if t.m2_of(Use::Idle) > t.m2_of(Use::Wild) { Use::Idle } else { Use::Wild };
            plan.lots.push(Lot { what, ..Lot::bare(root.key, &mine) });
            return Some(plan);
        }
        let ways = Ways::of(sight, t, line, farmed);
        let mut whole = if t.from.is_some() { corners(&root.edge) } else { mine.clone() };
        tidy(&mut whole);
        let size_m2 = (if ways.strips { 45_000.0 } else { ways.size_ha * 10_000.0 }).max(least_m2.min(t.area_m2 as f64 / 6.0));
        plan.first = plan.halve(&whole, &mine, root.key, size_m2, 0).unwrap_or(Next::Lot(0));
        if plan.lots.is_empty() { plan.lots.push(Lot::bare(root.key, &mine)); }
        plan.look_round(sight, relief, t, line, when, least_m2 > 0.0);
        plan.hand_out(t, least_m2 > 0.0);
        plan.finish(sight, t, &ways, when, least_m2 > 0.0);
        Some(plan)
    }

    /// Cuts a piece in two and each half again, until a field is left. `whole` is the piece
    /// as it was on the first day and decides where the cut runs; `mine` is what of it lies
    /// in this tract today.
    fn halve(&mut self, whole: &[Corner], mine: &[Corner], key: Key, size_m2: f64, deep: u8) -> Option<Next> {
        if area(mine, 2) < 60.0 { return None; }
        let m2 = area(whole, 0);
        if deep >= DEEPEST || m2 < size_m2 * (0.75 + 0.8 * unit(key, 1)) || self.lots.len() > 60_000 {
            self.lots.push(Lot::bare(key, mine));
            return Some(Next::Lot(self.lots.len() as u16 - 1));
        }
        let ends = |k: usize| whole.iter().fold((f64::MAX, f64::MIN), |(lo, hi), c| (lo.min(c[k]), hi.max(c[k])));
        let ((u0, u1), (v0, v1)) = (ends(0), ends(1));
        // Fields lie longer along the slope than up it.
        let across = u1 - u0 > (v1 - v0) * (1.35 + 0.9 * unit(key, 2));
        let aslant = 0.13 * (unit(key, 3) * 2.0 - 1.0);
        let (c, s) = (maths::cos(aslant), maths::sin(aslant));
        let (east, north) = if across { (c, s) } else { (-s, c) };
        let share = 0.5 + 0.15 * (unit(key, 4) * 2.0 - 1.0);
        let middle = [maths::lerp(u0, u1, if across { share } else { 0.5 }), maths::lerp(v0, v1, if across { 0.5 } else { share })];
        let line = Lean { east, north, level: -(east * middle[0] + north * middle[1]) };
        let (w_more, w_less) = (part(whole, &line, 1.0), part(whole, &line, -1.0));
        let (m_more, m_less) = (part(mine, &line, 1.0), part(mine, &line, -1.0));
        let n = self.cuts.len();
        self.cuts.push(Cut { line, more: Next::Lot(0), less: Next::Lot(0), m2 });
        let more = self.halve(&w_more, &m_more, key.and(11), size_m2, deep + 1);
        let less = self.halve(&w_less, &m_less, key.and(12), size_m2, deep + 1);
        match (more, less) {
            (Some(a), Some(b)) => {
                (self.cuts[n].more, self.cuts[n].less) = (a, b);
                Some(Next::Cut(n as u16))
            }
            // The other half lies in another tract by now.
            (a, b) => a.or(b),
        }
    }

    pub fn uv(&self, at: [f64; 2], natural: f64) -> [f64; 2] { self.frame.uv(at, natural) }

    /// The spot with these measures, from the lie of the land there.
    pub fn sheet(&self, uv: [f64; 2], natural: impl Fn([f64; 2]) -> f64) -> [f64; 2] {
        let f = &self.frame;
        let back = |u: f64, v: f64| [u * f.along[0] - v * f.along[1], u * f.along[1] + v * f.along[0]];
        let d = back(uv[0], uv[1]);
        let mut at = [f.from[0] + d[0], f.from[1] + d[1]];
        for _ in 0..3 {
            let now = f.uv(at, natural(at));
            let d = back(uv[0] - now[0], uv[1] - now[1]);
            at = [at[0] + d[0], at[1] + d[1]];
        }
        at
    }

    /// The place in `lots` of the one a spot lies in.
    pub fn number(&self, uv: [f64; 2]) -> usize {
        let mut next = self.first;
        loop {
            match next {
                Next::Lot(l) => return l as usize,
                Next::Cut(c) => {
                    let c = &self.cuts[c as usize];
                    next = if c.line.at(uv) >= 0.0 { c.more } else { c.less };
                }
            }
        }
    }
    pub fn lot(&self, uv: [f64; 2]) -> Option<&Lot> { self.lots.get(self.number(uv)) }

    /// Takes a piece of ground apart into its lots. `u` and `v` tell how the directions of
    /// the tract change over the piece.
    pub fn part(&self, piece: Poly, u: &Lean, v: &Lean, out: &mut Vec<(Poly, u16, Path)>) {
        self.go(self.first, piece, u, v, Path::NONE, out);
    }
    fn go(&self, next: Next, piece: Poly, u: &Lean, v: &Lean, path: Path, out: &mut Vec<(Poly, u16, Path)>) {
        match next {
            Next::Lot(l) => out.push((piece, l, path)),
            Next::Cut(c) => {
                let cut = &self.cuts[c as usize];
                let (more, less) = piece.cut(&self.on_ground(c, u, v), Side::Field(c));
                if let Some(p) = more { self.go(cut.more, p, u, v, path.with(c, true), out); }
                if let Some(p) = less { self.go(cut.less, p, u, v, path.with(c, false), out); }
            }
        }
    }
    /// Metres from a cut, over ground on which `u` and `v` change like this.
    pub fn on_ground(&self, cut: u16, u: &Lean, v: &Lean) -> Lean {
        let l = &self.cuts[cut as usize].line;
        Lean { east: l.east * u.east + l.north * v.east, north: l.east * u.north + l.north * v.north, level: l.east * u.level + l.north * v.level + l.level }
    }
    /// Does a lot put a fence on one of the cuts round it?
    pub fn fenced(&self, lot: &Lot, cut: u16) -> bool { lot.fence != Fence::None && self.cuts[cut as usize].m2 >= lot.range_m2 }

    // ------------------------------------------------------------ handing out

    fn look_round(&mut self, sight: &Sight, relief: &Relief, t: &Tract, line: Option<&TractLine>, when: When, from_afar: bool) {
        let land = &*sight.land;
        let bounds = t.edge.bounds();
        let river = t.river.and_then(|r| land.reaches.get(r)).filter(|_| t.m2_of(Use::Meadow) > 0);
        let market = line.and_then(|l| l.market).and_then(|m| sight.board.towns.get(m)).map(|t| t.middle);
        let streets: Vec<&Line> = land.streets_in(&bounds.grown(500.0), when.day).into_iter().map(|s| &land.streets[s].line).collect();
        for l in &mut self.lots {
            let at = Spot::from_m(l.middle[0], l.middle[1]);
            let mut lies = Lies { free: l.m2, river_m: 2000.0, street_m: 2000.0, ..Lies::default() };
            if let Some(k) = land.terrain.triangle_at(at) {
                let (w, c) = (weights(&land.terrain, k as u32, at), land.terrain.triangles[k]);
                for i in 0..3 {
                    let v = c[i] as usize;
                    lies.damp += land.terrain.damp[v] as f64 / 255.0 * w[i];
                    lies.steep += maths::hypot(relief.lean[v][0] as f64, relief.lean[v][1] as f64) * w[i];
                }
            }
            if let Some((_, _, far)) = river.and_then(|r| r.line.nearest(at)) { lies.river_m = far; }
            if let Some(m) = market { lies.market_km = at.far(m) / 1000.0; }
            for s in &streets { if let Some((_, _, far)) = s.nearest(at) { lies.street_m = lies.street_m.min(far); } }
            l.lies = lies;
            l.tone[1] = shade(l.key);
            if from_afar { continue; }
            // The rows run where `v` stays the same, one way through the whole field.
            const STEP_M: f64 = 30.0;
            let v = |dx: f64, dy: f64| {
                let p = [l.middle[0] + dx, l.middle[1] + dy];
                land.terrain.height_at(Spot::from_m(p[0], p[1])).map(|h| self.frame.uv(p, h)[1])
            };
            if let (Some(w), Some(e), Some(s), Some(n)) = (v(-STEP_M, 0.0), v(STEP_M, 0.0), v(0.0, -STEP_M), v(0.0, STEP_M)) {
                l.tone[0] = (maths::atan2(w - e, n - s).rem_euclid(maths::PI) / maths::PI * 255.0) as u8;
            }
        }
        // What stands under walls and rails is not there for the plough. From afar it makes no difference that one could see.
        for id in if from_afar { Vec::new() } else { land.sites_in(&bounds, when.day) } {
            let s = &land.sites[id];
            if matches!(s.what, SiteUse::Reservoir) { continue; }
            let spots = spread(&s.edge);
            let each = s.edge.area_m2() / spots.len().max(1) as f64;
            for p in spots {
                if !t.edge.holds(p) { continue; }
                let (x, y) = p.m();
                let Some(natural) = land.terrain.height_at(p) else { continue };
                let n = self.number(self.frame.uv([x, y], natural));
                if let Some(l) = self.lots.get_mut(n) { l.lies.free -= each; }
            }
        }
        for l in &mut self.lots { l.lies.free = l.lies.free.max(0.0); }
    }

    /// Gives every use the lots that suit it best until it has as much as it holds. The
    /// order is that in which a village takes its land.
    fn hand_out(&mut self, t: &Tract, from_afar: bool) {
        // The same whim over a stretch of country, so that like comes to lie by like.
        let (woods, country) = (key_of("woods"), key_of("how land is taken"));
        let held = |u: Use| t.m2_of(u) as f64;
        // The wood comes first among what grows: it stood there before anybody ploughed, and it stays
        // where it is when a farmer lays a field down to grass.
        const ORDER: [Use; 9] = [Use::Town, Use::Wood, Use::Orchard, Use::Meadow, Use::Plough, Use::Common, Use::Pasture, Use::Planted, Use::Idle];
        let wants: f64 = ORDER.iter().map(|u| held(*u)).sum::<f64>() + held(Use::Wild);
        let there: f64 = self.lots.iter().map(|l| l.lies.free).sum();
        let fits = if wants > 0.0 { (there / wants).min(1.5) } else { 1.0 };
        let mut left: Vec<usize> = (0..self.lots.len()).collect();
        for what in ORDER {
            let mut need = held(what) * fits;
            if need < 400.0 { continue; }
            let worth = |l: &Lot| {
                let (i, whim) = (&l.lies, sway(l.middle, 520.0, country) * 0.5 + unit(l.key, 20) * 0.25);
                match what {
                    Use::Town => i.street_m / 100.0,
                    Use::Orchard => i.market_km * 0.5 + i.steep * 2.0 + i.street_m / 1500.0 + whim,
                    Use::Meadow => i.river_m / 260.0 + (1.0 - i.damp) * 2.0 + i.steep * 4.0 + whim * 0.4,
                    Use::Plough => i.steep * 9.0 + i.market_km * 0.35 + (i.damp - 0.6).max(0.0) * 3.0 + whim,
                    // Cattle are driven out in the morning and home at night, so grass lies by the
                    // village, and what is left wild lies far from it.
                    Use::Common => 1.0 - i.steep * 3.0 + whim * 2.0 - 2.5 * (1.0 - i.street_m / 500.0).max(0.0),
                    Use::Pasture => i.market_km * 0.3 + (0.7 - i.damp).max(0.0) + whim - 2.5 * (1.0 - i.street_m / 500.0).max(0.0),
                    Use::Planted => 1.0 - i.steep * 3.0 + whim * 2.0,
                    // Where trees stand of themselves the wood was left, but not at anybody's door:
                    // what grew there was burnt long ago.
                    Use::Wood => crate::ground::grain::patches(l.middle, crate::woods::WAVE_M, woods) - i.steep + 2.0 * (1.0 - i.street_m / 260.0).max(0.0),
                    _ => whim,
                }
            };
            left.sort_by_cached_key(|i| { let l = &self.lots[*i]; (Milli::of(worth(l)), l.key) });
            let mut taken = 0;
            for i in &left {
                let free = self.lots[*i].lies.free;
                // The last one is taken if that comes nearer to the truth than leaving it. A
                // first clearing is shown even where it is smaller than any lot.
                let first = taken == 0 && need > free * 0.12;
                // From afar there are so few that each use would have a whole one too many. There chance decides, and over
                // some tracts together each has what it holds.
                if if from_afar { need < free * unit(self.lots[*i].key, 21) } else { need < free * 0.5 && !first } { break; }
                self.lots[*i].what = what;
                need -= free;
                taken += 1;
                if need <= 0.0 { break; }
            }
            if matches!(what, Use::Plough | Use::Pasture) && taken > 0 { self.lots[left[taken - 1]].newest = true; }
            left.drain(..taken);
        }
        // Whatever is over is open country, or belongs to the largest use there is.
        let rest = if held(Use::Wild) + held(Use::Idle) > 0.0 { Use::Wild } else { ORDER.into_iter().max_by(|a, b| held(*a).total_cmp(&held(*b))).unwrap_or(Use::Wild) };
        for i in left { self.lots[i].what = rest; }
    }

    fn finish(&mut self, sight: &Sight, t: &Tract, ways: &Ways, when: When, from_afar: bool) {
        // The order of the ploughland among its crops is drawn once for good, and that in which the
        // meadows are mown.
        for what in [Use::Plough, Use::Meadow] {
            let mut list: Vec<usize> = (0..self.lots.len()).filter(|i| self.lots[*i].what == what).collect();
            list.sort_by_key(|i| self.lots[*i].key.and(30));
            let all: f64 = list.iter().map(|i| self.lots[*i].m2).sum();
            let mut gone = 0.0;
            for i in list {
                let l = &mut self.lots[i];
                // One of the few that are seen from afar stands for all, and any crop of the tract may be on it.
                l.place = if from_afar { unit(l.key, 31) } else { ((gone + l.m2 / 2.0) / all.max(1.0)).clamp(0.0, 0.9999) };
                gone += l.m2;
            }
        }
        let town = sight.board.towns.iter().filter(|(_, o)| o.gone.is_none()).map(|(_, o)| (o.middle.far(t.middle), o)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|o| o.1);
        let fences = Fences::of(sight, t, ways.size_ha, ways.farmed, self.stock.open + self.stock.cut, when);
        for l in &mut self.lots {
            if ways.strips && l.what == Use::Plough {
                l.strips = Some([unit(l.key, 41) * 20.0, 13.0 + 9.0 * unit(l.key, 42)]);
            }
            l.range_m2 = match l.what {
                Use::Pasture => ways.range_ha * 10_000.0 * (0.7 + 0.7 * unit(l.key, 43)),
                _ => 0.0,
            };
            l.fence = fences.round(l.what, l.strips.is_some(), l.key);
            if let (Use::Town, Some(o)) = (l.what, town) {
                let half = maths::sqrt(o.built_m2.max(10_000) as f64 / maths::PI);
                let (x, y) = o.middle.m();
                l.outer = maths::hypot(l.middle[0] - x, l.middle[1] - y) / half.max(80.0);
            }
        }
    }
}

/// The shade of a field among its neighbours. Nought is kept for what is no field.
pub(crate) fn shade(key: Key) -> u8 { 1 + (unit(key, 60) * 254.0) as u8 }

/// Fractions have no order of their own. A thousandth is near enough for one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Milli(i64);
impl Milli { fn of(x: f64) -> Milli { Milli((x * 1000.0) as i64) } }

/// Hectares in one field of a tract, as whoever farms there says it on the board. Where nobody
/// has said it yet, a field is what one pair of hands can mind among its others: small where many
/// work close together, wide where one minds a hundred hectares from a tractor. In steps of a
/// tenth, because nobody moves a hedge for less.
pub(crate) fn field_ha(t: &Tract, line: Option<&TractLine>) -> f64 {
    let said = line.map_or(0.0, |l| l.field_ha as f64);
    let ha = if said > 0.0 && said.is_finite() {
        said
    } else {
        let ha = |u: Use| t.m2_of(u) as f64 / 10_000.0;
        let minded = ha(Use::Plough) + ha(Use::Meadow) + ha(Use::Orchard) + ha(Use::Pasture) * 0.25;
        let hands = line.map_or(0.0, |l| l.hands as f64) / minded.max(1.0);
        if hands > 0.0 { (0.22 / hands).clamp(0.8, 34.0) } else { 2.5 }
    };
    let tenth = maths::ln(1.1);
    maths::exp((maths::ln(ha) / tenth).round() * tenth)
}

/// How the farms of a tract go about it: what the size of a field and its fence follow.
struct Ways { size_ha: f64, range_ha: f64, strips: bool, farmed: f64 }

impl Ways {
    fn of(sight: &Sight, t: &Tract, line: Option<&TractLine>, farmed: f32) -> Ways {
        let size_ha = field_ha(t, line);
        let farmed = farmed as f64;
        // Far out grass costs next to nothing, and so a fence goes round a great deal of it.
        let range_ha = (size_ha * 1.5 * (1.0 + 11.0 * (1.0 - farmed) * (1.0 - farmed))).clamp(1.5, 90.0);
        // Where a village still has its common, its corn stands in strips in open fields.
        let town = line.and_then(|l| l.market);
        let open = sight.board.effects.to(town, "law.common", None).unwrap_or(1.0) > 0.5;
        let strips = open && t.m2_of(Use::Common) as f64 > t.area_m2 as f64 * 0.01 && size_ha < 5.0 && farmed > 0.25;
        Ways { size_ha, range_ha, strips, farmed }
    }
}

impl Lot {
    /// Its place in the order of the tract, as the ground and the hands on it know it.
    pub fn at(&self) -> u16 { (self.place * 65535.0) as u16 }
    /// Into how many bands the work divides it, one beside the other across its rows: about so many
    /// metres each. An open field has its strips.
    pub fn bands(&self, each_m: f64) -> usize {
        let deep = self.reach[3] - self.reach[1];
        match self.strips { Some([_, wide]) => (deep / wide).ceil().max(1.0) as usize, None => ((deep / each_m).round() as usize).clamp(1, 12) }
    }
    /// The strip of an open field at this `v`, if somebody has another crop on it than the rest of the
    /// field: where that crop stands among those of the tract.
    pub fn odd(&self, v: f64) -> Option<f64> {
        // The last ground that was won goes to nobody by himself yet: its trees are still burning.
        let [from, wide] = self.strips.filter(|_| !self.newest)?;
        let key = self.key.and(900).and(((v - from) / wide).floor() as i64 as u64);
        (unit(key, 1) < 0.14).then(|| unit(key, 2))
    }
    /// How far through the field the work has come when it is at this `v`: in half of the fields it
    /// begins at the other side.
    pub fn within(&self, v: f64) -> f64 {
        let on = ((v - self.reach[1]) / (self.reach[3] - self.reach[1]).max(1.0)).clamp(0.0, 1.0);
        if unit(self.key, 44) < 0.5 { 1.0 - on } else { on }
    }

    fn bare(key: Key, mine: &[Corner]) -> Lot {
        Lot { what: Use::Wild, key, m2: area(mine, 2), middle: heart(mine), place: 0.0, reach: reach(mine), newest: false, strips: None, fence: Fence::None, range_m2: 0.0, outer: 1.0, tone: [0; 2], lies: Lies::default() }
    }
}

// ---------------------------------------------------------------- outlines

fn tidy(ring: &mut Vec<Corner>) { ring.dedup_by(|a, b| a[2] == b[2] && a[3] == b[3]); }

/// Area of an outline, by the pair of figures that begins at `k`. Never below nought.
fn area(ring: &[Corner], k: usize) -> f64 {
    let mut twice = 0.0;
    for i in 0..ring.len() {
        let (a, b) = (&ring[i], &ring[(i + 1) % ring.len()]);
        twice += (a[k] - ring[0][k]) * (b[k + 1] - ring[0][k + 1]) - (b[k] - ring[0][k]) * (a[k + 1] - ring[0][k + 1]);
    }
    (twice / 2.0).max(0.0)
}

/// From the least to the most of both directions of the tract.
fn reach(ring: &[Corner]) -> [f64; 4] { ring.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, c| [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[0]), b[3].max(c[1])]) }

/// The middle of its ground, on the sheet.
fn heart(ring: &[Corner]) -> [f64; 2] {
    let Some(o) = ring.first() else { return [0.0, 0.0] };
    let (mut x, mut y, mut twice) = (0.0, 0.0, 0.0);
    for i in 0..ring.len() {
        let (a, b) = (&ring[i], &ring[(i + 1) % ring.len()]);
        let t = (a[2] - o[2]) * (b[3] - o[3]) - (b[2] - o[2]) * (a[3] - o[3]);
        x += t * (a[2] + b[2] - 2.0 * o[2]) / 3.0;
        y += t * (a[3] + b[3] - 2.0 * o[3]) / 3.0;
        twice += t;
    }
    if twice.abs() < 1.0e-9 { [o[2], o[3]] } else { [o[2] + x / twice, o[3] + y / twice] }
}

/// The part of an outline on one side of a line. Where it has bays the halves may hang
/// together by a thread; their areas are right all the same.
fn part(ring: &[Corner], line: &Lean, side: f64) -> Vec<Corner> {
    let mut out = Vec::with_capacity(ring.len() / 2 + 4);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (va, vb) = (line.at([a[0], a[1]]) * side, line.at([b[0], b[1]]) * side);
        if va >= 0.0 { out.push(a); }
        if (va > 0.0 && vb < 0.0) || (va < 0.0 && vb > 0.0) {
            let t = va / (va - vb);
            out.push([0, 1, 2, 3].map(|k| a[k] + (b[k] - a[k]) * t));
        }
    }
    out
}

/// Spots over an outline, each standing for as much of it as the next. A road has them
/// along its sides.
fn spread(ring: &Ring) -> Vec<Spot> {
    let b = ring.bounds();
    let (wide, tall) = (b.hi.x as f64 - b.lo.x as f64, b.hi.y as f64 - b.lo.y as f64);
    let m2 = ring.area_m2();
    let mut out = Vec::new();
    if m2 > 0.0 && wide * tall / 1.0e4 < m2 * 12.0 {
        for j in 0..6 {
            for i in 0..6 {
                let s = Spot::new((b.lo.x as f64 + wide * (i as f64 + 0.5) / 6.0) as i32, (b.lo.y as f64 + tall * (j as f64 + 0.5) / 6.0) as i32);
                if ring.holds(s) { out.push(s); }
            }
        }
    }
    if out.is_empty() {
        let n = ring.0.len();
        for i in 0..n {
            let (p, q) = (ring.0[i], ring.0[(i + 1) % n]);
            let parts = (p.far(q) / 60.0).ceil().max(1.0) as i32;
            out.extend((0..parts).map(|k| p.toward(q, (k as f64 + 0.5) / parts as f64)));
        }
    }
    out
}
