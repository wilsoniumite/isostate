//! The way-finder: the cheapest way between two places over the squares of
//! 125 m between them, as the roads' courses seek it (`docs/rules/courses.md`,
//! "A link's course"). It was part of `courses.rs` until 10 December 2026
//! and stands alone so that other ways can be put on it; the move changed
//! no rule and no number.
//!
//! - **The box** (`LandBox`): the squares in a box round the two places as
//!   the land has them: the natural ground, standing water, wet ground and
//!   the rivers' bands, and which squares are a town's (`LandBox::laid`). It
//!   reads the land only, and every kind of way's search starts from one.
//! - **The card** (`Card`): what the way's own book hands in to price the
//!   box with: what a length costs, the formation's width and ruling grade,
//!   the formations already made that the way may ride, what a town's square
//!   costs, and what the way does at standing water. The roads' card is
//!   `courses::road_card`; a box priced by a card is a `Field` (`Field::of`).
//! - **The search** (`seek`): a lane by the carter's way (`walk`), a built
//!   way by the builder's, which carries the formation's level from square
//!   to square (`walk_built`), each pulled taut and its corners dropped
//!   (`pull`, `drop_corners`). The searches read the card and no book.
//! - **The grade** (`grade`): a built course's formation that moves least
//!   earth within its ruling grade, and its bill.
//!
//! What a road is, its kinds, widths and ruling grades, its prices, the
//! ground square by square (`courses::know`: the land, read once and kept),
//! and what is built and kept, stay in `courses.rs`, which lays the box,
//! writes the roads' card, and calls the finder when a link's course is
//! found (`courses::lay`) and for its measures. The box and the card were
//! cut apart on 10 December 2026 (roads stage 5a); the cut moved no number.

use isostate_globe::m;
use crate::courses::{ground_at, index_made, made_level, quant, seg_dist, square_at, CourseBook, CELL_M, EARTH, FINE, ON_WAY, PAD, RES, SIDE, STEPS, WATER_SQ, WET};
use crate::crossings::{self, Fine, OnLand};
use crate::state::State;

#[derive(PartialEq)]
struct Reach(f32, u32);
impl Eq for Reach {}
impl Ord for Reach {
    fn cmp(&self, other: &Reach) -> std::cmp::Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}
impl PartialOrd for Reach {
    fn partial_cmp(&self, other: &Reach) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The box: the squares of 125 m in a box `PAD` round two places, as the
/// land has them before any way prices them. It reads the land only: the
/// ground the courses read once and keep square by square (`courses::know`)
/// and the land's own surface. A lake's number and level at a square are
/// the land's (`Fine::lake` and `Fine::lake_level` at the node nearest its
/// middle), which every search holds beside its box.
pub(crate) struct LandBox {
    pub(crate) x0: isize,
    pub(crate) y0: isize,
    pub(crate) x1: isize,
    pub(crate) y1: isize,
    pub(crate) nx: usize,
    pub(crate) ny: usize,
    /// Each square's ground as a way reads it (`courses::ground_at`): open,
    /// wet (marsh, ground too low to build on, or a river's band) or
    /// standing water (the sea or a lake).
    pub(crate) lie: Vec<u8>,
    /// Each square: a town's ground in neither of the two places' own cells.
    pub(crate) town: Vec<bool>,
    /// The natural ground's metres on the lattice of half squares over the
    /// box, `2 nx + 1` to a row: a square's middle at odd and odd, and the
    /// middle of every step the search takes on it.
    pub(crate) h2: Vec<f32>,
    /// The squares of the two places, where they lie in the box: never
    /// refused, since a place stands where it was chosen.
    pub(crate) ends: [Option<usize>; 2],
}

impl LandBox {
    /// The box round `a` and `b`; `own` are the two places' own cells,
    /// `town` tells a town's cell. The ground must be known (`courses::know`).
    pub(crate) fn laid(st: &State, a: (f32, f32), b: (f32, f32), own: [usize; 2], town: &[bool]) -> LandBox {
        let mut bx = LandBox::flat(st, a, b, own, town);
        let (w, h) = (st.world.W, st.world.H);
        let f = FINE as f32;
        let (x0, y0, nx, ny) = (bx.x0, bx.y0, bx.nx, bx.ny);
        let lf = st.world.landform.as_deref().expect("the new land");
        let l = OnLand { lf, w, h };
        let (hx, hy) = (2 * nx + 1, 2 * ny + 1);
        let mut h2 = vec![0.0f32; hx * hy];
        for j in 0..hy {
            for i in 0..hx {
                h2[j * hx + i] = if i % 2 == 1 && j % 2 == 1 {
                    square_at(&st.wc, w, (x0 + (i / 2) as isize) as usize, (y0 + (j / 2) as isize) as usize).0
                } else {
                    crossings::metres_at(&l, (x0 as f32 + 0.5 * i as f32) / f, (y0 as f32 + 0.5 * j as f32) / f)
                };
            }
        }
        bx.h2 = h2;
        bx
    }

    /// The box round `a` and `b` without its heights (`h2` empty): enough
    /// to price a straight length over it (`Field::length_price`), not to search.
    pub(crate) fn flat(st: &State, a: (f32, f32), b: (f32, f32), own: [usize; 2], town: &[bool]) -> LandBox {
        let (w, h) = (st.world.W, st.world.H);
        let f = FINE as f32;
        let (fw, fh) = ((w * FINE) as isize, (h * FINE) as isize);
        let (x0, y0) = ((((a.0.min(b.0) - PAD) * f).floor() as isize).max(0), (((a.1.min(b.1) - PAD) * f).floor() as isize).max(0));
        let (x1, y1) = ((((a.0.max(b.0) + PAD) * f).floor() as isize).min(fw - 1), (((a.1.max(b.1) + PAD) * f).floor() as isize).min(fh - 1));
        let (nx, ny) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        let n = nx * ny;
        let sq = |i: usize| ((x0 + (i % nx) as isize) as usize, (y0 + (i / nx) as isize) as usize);
        let lie = (0..n).map(|i| ground_at(&st.wc, w, sq(i).0, sq(i).1)).collect();
        let town = (0..n)
            .map(|i| {
                let c = (sq(i).1 / FINE) * w + sq(i).0 / FINE;
                !own.contains(&c) && town[c]
            })
            .collect();
        let at = |p: (f32, f32)| {
            let (sx, sy) = ((p.0 * f).floor() as isize, (p.1 * f).floor() as isize);
            (sx >= x0 && sx <= x1 && sy >= y0 && sy <= y1).then(|| (sy - y0) as usize * nx + (sx - x0) as usize)
        };
        LandBox { x0, y0, x1, y1, nx, ny, lie, town, h2: Vec::new(), ends: [at(a), at(b)] }
    }
}

/// What a way does at standing water (the sea and the lakes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Water {
    /// Refused: no way is found over it.
    Refused,
    /// Crossed, at `Card::ferry` a square.
    Ferried,
}

/// What a way's own book hands the finder to price a box with (the roads'
/// is `courses::road_card`). The searches read it, and nothing of the book.
pub(crate) struct Card {
    /// What a length over a square costs (the carter's way), as its rolling
    /// resistance against a worn way's: open ground, wet ground, a worn way.
    pub(crate) open: f32,
    pub(crate) wet: f32,
    pub(crate) worn: f32,
    /// Each square of the box: worn, a kept course passes over it (empty:
    /// none is).
    pub(crate) worn_sq: Vec<bool>,
    /// The kept courses' straight lengths about the box, in cells: a spot
    /// within `ON_WAY` of one is on a worn way (the straight lines read it so).
    pub(crate) segs: Vec<[f32; 4]>,
    /// A worn way's rolling resistance as a share of the load: a metre
    /// climbed is paid as half of `1 / r_way` metres of worn way
    /// (`Field::climb`).
    pub(crate) r_way: f32,
    /// The steepest a lane climbs, rise over run: refused beyond it, and
    /// None where the refusal is lifted.
    pub(crate) limit: Option<f32>,
    /// A built way's length's price, its formation's width and its ruling
    /// grade (the builder's way); None for a lane.
    pub(crate) build: Option<BuildStep>,
    /// The formations already made that this way rides, `[x0, y0, z0, x1,
    /// y1, z1]` between two of their samples (cells and metres): a built way
    /// reads the ground, wherever one passes within `ON_WAY`, as its earth
    /// moved has left it. The roads' card hands in every road's formation
    /// about the box; a railway's card would hand in the railways' alone.
    pub(crate) made: Vec<[f32; 6]>,
    /// A town's ground that is neither of the two places' own cells, for
    /// each cell of length (beside open ground's `open`).
    pub(crate) town: f32,
    /// What the way does at standing water, and what a square of it costs
    /// where it is crossed: everywhere where it is ferried, and at the two
    /// places' own squares always. Not a price, but enough to outweigh any
    /// way over the land of a box, so that a course crosses as little water
    /// as it can; a square costing half of it or more is standing water to
    /// the searches.
    pub(crate) water: Water,
    pub(crate) ferry: f32,
    /// Searched in full each time (`CourseBook::plain`, which a test sets).
    pub(crate) plain: bool,
    /// A built way's search kept to the squares whose middles lie within so
    /// many squares of the straight line between its two places (a
    /// railway's, whose courses are long in number and straight in kind);
    /// None, the whole box.
    pub(crate) corridor: Option<f32>,
    /// The corridor widened beside the straight line alone, in squares
    /// either side: the squares whose middles lie between its two places
    /// along it and within so many squares of it are read too, those beyond
    /// either place only within `corridor` (a railway's link sought again
    /// under its least radius, `rail_course::WIDER`). None, the corridor alone.
    pub(crate) flank: Option<f32>,
    /// A built way's least radius, metres (a railway's, where
    /// `ways.rail_radius` is on): no level of the builder's search turns
    /// from the step it came by more sharply than a curve of this radius
    /// turns between the two steps' middles. None (a road's), only the step
    /// straight back is refused.
    pub(crate) radius: Option<f32>,
    /// A built way that is never ferried (a railway's, where
    /// `ways.rail_round_water` is on): standing water in its box, which it
    /// refuses, does not free its levels from the grade's climb to the far
    /// place, nor does its own two squares' where a point stands in it. False
    /// (a road's, and the railway's while the switch sleeps): any standing
    /// water in the box frees them, as a ferry's crossing frees a road's level.
    pub(crate) round_water: bool,
}

/// The squares round two places as a way of one kind finds them (`seek`):
/// the box (`LandBox`) priced by the way's card (`Card`).
pub(crate) struct Field {
    pub(crate) x0: isize,
    pub(crate) y0: isize,
    pub(crate) x1: isize,
    pub(crate) y1: isize,
    pub(crate) nx: usize,
    pub(crate) ny: usize,
    /// The box priced square by square.
    pub(crate) carter: Carter,
    /// The card it is priced by.
    pub(crate) card: Card,
    /// For each square of the box, the pieces of the formations the way
    /// rides (`Card::made`) that come within `ON_WAY` of it (`Field::ground_at`).
    pub(crate) made_at: Vec<Vec<u32>>,
    /// A trunk road's link: the squares of the way its last search found
    /// (`Memo`), to guess the bound by; empty where there is none.
    pub(crate) along: Vec<(isize, isize)>,
    /// A built way's levels at its two ends, where they are held (a
    /// railway's points keep theirs: `rail_course`); None, the ground's there.
    pub(crate) ends: Option<[i32; 2]>,
    /// The interim cover term's ground (`Deep`), where the card's `deep` is
    /// finite and some sample could lie deeper (a railway's, where
    /// `ways.rail_bank_price` is on); None, no term.
    pub(crate) deep: Option<Deep>,
}

/// A built way's prices in the box (the builder's way), in hand-months.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BuildStep {
    /// a cell of length: its surface and its haul, and its surface alone
    pub(crate) lp: f32,
    pub(crate) surface: f32,
    /// its formation's width, metres, and the rise a metre of length its ruling grade allows
    pub(crate) b: f32,
    pub(crate) g: f32,
    /// A tunnel's price, hand-months a metre, and what each metre of its
    /// cover adds to it (its shafts); and a viaduct's, hand-months a metre
    /// for each metre of its height. A sample costs the least of its earth,
    /// a tunnel at its depth and a viaduct at its height (a railway's:
    /// `rail_course`). Infinite for a road, which neither tunnels nor bridges
    /// a valley on arches, and whose earth is then all there is.
    pub(crate) tunnel: f32,
    pub(crate) cover: f32,
    pub(crate) viaduct: f32,
    /// Rise and fall (a railway's, where `ways.rail_bank_price` is on): the
    /// grade a formation climbs or falls for nothing, its train's resistance
    /// on the level as a share of its weight (`free`), and what each metre a
    /// gap climbs or falls beyond `free`'s climb over it costs, hand-months
    /// (`rise`). Nought, none: a road's, and a railway's while off.
    pub(crate) rise: f32,
    pub(crate) free: f32,
    /// The deepest shaft the year could sink, metres: a sample of tunnel
    /// under more cover than this pays the interim cover term (`Deep`).
    /// Infinite, none.
    pub(crate) deep: f32,
    /// A tunnel's two ends (a railway's, where `ways.rail_bank_price` is
    /// on): hand-months charged once where a run of tunnel samples begins and
    /// once where it ends, a sample being a tunnel where that is its cheapest
    /// (`class`). Nought, none.
    pub(crate) end: f32,
}

impl BuildStep {
    /// What a sample whose formation stands `d` metres below the ground
    /// costs for `w` metres of way: the least of its earth (`earth_at`), a
    /// tunnel `d` under the ground and a viaduct `-d` over it. Where the
    /// structures have no price (a road) it is `earth_at` to the bit.
    pub(crate) fn earth(&self, d: f32, w: f32) -> f32 {
        let e = earth_at(self.b, d, w);
        if d > 0.0 && self.tunnel.is_finite() {
            e.min(w * (self.tunnel + self.cover * d))
        } else if d < 0.0 && self.viaduct.is_finite() {
            e.min(w * self.viaduct * -d)
        } else {
            e
        }
    }

    /// What a sample `d` metres below the ground is, by the cheapest of the
    /// three: a cutting or a bank (its earth), a tunnel or a viaduct.
    pub(crate) fn class(&self, d: f32) -> Leave {
        let e = earth_at(self.b, d, 1.0);
        if d > 0.0 && self.tunnel.is_finite() && self.tunnel + self.cover * d < e {
            Leave::Tunnel
        } else if d < 0.0 && self.viaduct.is_finite() && self.viaduct * -d < e {
            Leave::Viaduct
        } else {
            Leave::Earth
        }
    }

    /// The depth (and the height) to which a sample's cost, for `w` metres
    /// of way, stays within `room` hand-months: the deepest of its earth's
    /// and a tunnel's, and the highest of its earth's and a viaduct's, whose
    /// `d_earth` the caller has solved. Each of the three grows with depth or
    /// height, so the least of them is within the room wherever one is.
    fn reach_in(&self, room: f32, w: f32, d_earth: f32) -> (f32, f32) {
        let deep = if self.tunnel.is_finite() && w > 0.0 {
            let d = (room / w - self.tunnel) / self.cover;
            if d.is_nan() { d_earth } else { d_earth.max(d) }
        } else {
            d_earth
        };
        let high = if self.viaduct.is_finite() && w > 0.0 { d_earth.max(room / (w * self.viaduct)) } else { d_earth };
        (deep, high)
    }
}

/// How a built way leaves the ground at a sample, by the cheapest
/// (`BuildStep::class`): its own earth, a tunnel or a viaduct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    Earth,
    Tunnel,
    Viaduct,
}

/// The box as its card prices it, square by square (named for the carter's
/// way, which reads all of it; the builder's reads its open ground, its
/// towns and its heights).
pub(crate) struct Carter {
    /// each square's rolling resistance against a worn way's,
    /// and the same as though no way were worn there
    rr: Vec<f32>,
    pub(crate) open: Vec<f32>,
    /// a town's ground that is neither of the link's own cells, for each cell of length
    pub(crate) town: Vec<f32>,
    /// the ground's metres on the lattice of half squares over the box
    /// (`LandBox::h2`), as the formations the way rides have left it
    pub(crate) h2: Vec<f32>,
}

impl Field {
    /// The box `bx` priced by the card `card`: each square's resistance by
    /// its ground (standing water as the card says, the two places' own
    /// squares never refused), its town's price, and, for a built way, the
    /// ground as the formations it rides have left it.
    pub(crate) fn of(bx: LandBox, card: Card) -> Field {
        let LandBox { x0, y0, x1, y1, nx, ny, lie, town, mut h2, ends } = bx;
        let built = card.build.is_some();
        let f = FINE as f32;
        // the builder's way: for each square the pieces of the formations it rides that come
        // within `ON_WAY` of some spot of it
        let made_at = if built { index_made(&card.made, (x0, y0, x1, y1)) } else { Vec::new() };
        let resistance = |g: u8, worn: bool| match g {
            WATER_SQ => match card.water {
                Water::Refused => f32::INFINITY,
                Water::Ferried => card.ferry,
            },
            WET => card.wet,
            _ if worn => card.worn,
            _ => card.open,
        };
        let mut rr: Vec<f32> = lie.iter().enumerate().map(|(i, &g)| resistance(g, card.worn_sq.get(i).copied().unwrap_or(false))).collect();
        let mut open: Vec<f32> = lie.iter().map(|&g| resistance(g, false)).collect();
        let tw = town.iter().map(|&t| if t { card.town } else { 0.0 }).collect();
        // the two ends are never refused: a place stands where it was chosen
        for e in ends.into_iter().flatten() {
            rr[e] = rr[e].min(card.ferry);
            open[e] = open[e].min(card.ferry);
        }
        if built && !card.made.is_empty() {
            // the builder's way reads the ground as earth moved has left it
            let hx = 2 * nx + 1;
            for (k, z) in h2.iter_mut().enumerate() {
                let (i, j) = (k % hx, k / hx);
                let (x, y) = ((x0 as f32 + 0.5 * i as f32) / f, (y0 as f32 + 0.5 * j as f32) / f);
                let here = (((x * f).floor() as isize).clamp(x0, x1) - x0) as usize + (((y * f).floor() as isize).clamp(y0, y1) - y0) as usize * nx;
                if let Some(laid) = made_level(&card.made, &made_at[here], x, y) {
                    *z = laid;
                }
            }
        }
        let carter = Carter { rr, open, town: tw, h2 };
        Field { x0, y0, x1, y1, nx, ny, carter, card, made_at, along: Vec::new(), ends: None, deep: None }
    }

    /// The ground's metres at a spot as a way finds it: the level of a
    /// formation it rides where one passes within `ON_WAY` (the builder's
    /// way), the land's own elsewhere.
    fn ground_at<L: Fine + ?Sized>(&self, l: &L, x: f32, y: f32) -> f32 {
        if !self.card.made.is_empty() {
            if let Some(v) = self.square((x, y)) {
                if let Some(z) = made_level(&self.card.made, &self.made_at[v], x, y) {
                    return z;
                }
            }
        }
        crossings::metres_at(l, x, y)
    }

    /// What a piece of a lane `len` cells long that climbs or falls `dh`
    /// metres pays for it: half its rise and fall at a worn way's resistance,
    /// in cells of worn way (each metre between its ends is climbed once in
    /// the two journeys of a link hauled both ways), refused beyond the
    /// card's limit unless lifted. (A built way's climb is its earth, carried
    /// with its level: `carry`.)
    fn climb(&self, dh: f32, len: f32) -> Option<f32> {
        let dh = dh.abs();
        if self.card.limit.is_some_and(|limit| dh > limit * len * CELL_M) {
            return None;
        }
        Some(0.5 * dh / (self.card.r_way * CELL_M))
    }

    /// Whether a square whose resistance is `r` is standing water to the searches.
    fn water(&self, r: f32) -> bool {
        r >= 0.5 * self.card.ferry
    }

    /// What a cell of length costs, where its squares' resistance is `r` and
    /// the town's price `town`: for a lane their sum, in cells of worn way;
    /// for a built way its surface and haul,
    /// in hand-months, standing water crossed at the ferry's price times that, and a
    /// town's ground at as many times more as it is dearer than open ground
    /// for a carter.
    fn per_length(&self, r: f32, town: f32) -> f32 {
        match &self.card.build {
            Some(bs) => bs.lp * (if self.water(r) { r } else { 1.0 }) * (1.0 + town / self.card.open),
            None => r + town,
        }
    }

    /// The square of the box a spot in cells lies in.
    fn square(&self, p: (f32, f32)) -> Option<usize> {
        let f = FINE as f32;
        let (sx, sy) = ((p.0 * f).floor() as isize, (p.1 * f).floor() as isize);
        (sx >= self.x0 && sx <= self.x1 && sy >= self.y0 && sy <= self.y1).then(|| (sy - self.y0) as usize * self.nx + (sx - self.x0) as usize)
    }

    /// What the straight line between two spots costs, read every half
    /// square: each piece its length at the resistance of the squares at its
    /// two ends (a worn way's where it lies on a kept course) and the town's
    /// price, and its climb, read on the line itself.
    pub(crate) fn line<L: Fine + ?Sized>(&self, l: &L, p: (f32, f32), q: (f32, f32)) -> Option<f32> {
        let f = FINE as f32;
        let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
        let k = ((dist * f * 2.0).ceil() as usize).max(1);
        let len = dist / k as f32;
        let cw = &self.carter;
        {
            // a spot's resistance: its square's, and a worn way's where it lies on a kept course
            let r_at = |v: usize, x: f32, y: f32| {
                let r = cw.open[v];
                if r == self.card.open && self.card.segs.iter().any(|s| seg_dist(x, y, s) <= ON_WAY) { self.card.worn } else { r }
            };
            let first = self.square(p)?;
            let (mut prev, mut rp, mut h, mut total) = (first, r_at(first, p.0, p.1), self.ground_at(l, p.0, p.1), 0.0f32);
            for s in 1..=k {
                let t = s as f32 / k as f32;
                let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                let v = self.square((x, y))?;
                let rv = r_at(v, x, y);
                let r = 0.5 * (rp + rv);
                if !r.is_finite() {
                    return None;
                }
                let m = self.ground_at(l, x, y);
                total += len * self.per_length(r, 0.5 * (cw.town[prev] + cw.town[v])) + self.climb(m - h, len)?;
                (prev, rp, h) = (v, rv, m);
            }
            Some(total)
        }
    }
}

/// What `seek` found: the points between the two places, the corners the
/// true line dropped, whether the way over the squares touched the box's
/// edge, and whether a way was found at all; for a built way, the search's
/// sum along it at the levels it carried, the grade it held, whether the
/// ends lay further apart than the ruling grade climbs, and the levels the
/// search carried from its squares (for the measure).
#[derive(Default)]
pub(crate) struct Sought {
    pub(crate) mid: Vec<(f32, f32)>,
    /// A built way's levels at `a`, at each of `mid` and at `b`, as the search carried them.
    pub(crate) ks: Vec<i32>,
    pub(crate) dropped: usize,
    pub(crate) edge: bool,
    pub(crate) found: bool,
    pub(crate) sum: f32,
    pub(crate) g: f32,
    pub(crate) steep: bool,
    pub(crate) states: u64,
    /// A built way: the squares its search found the way over (none where it
    /// handed back the straight line).
    pub(crate) squares: Vec<(isize, isize)>,
    /// A built way: the way over the squares its search found, square of the
    /// box and level, before it was pulled taut (`pull`).
    pub(crate) path: Vec<(u32, i32)>,
    /// A built way with a least radius (`Card::radius`): the steps its
    /// search refused for turning too sharply (for the measure alone).
    pub(crate) refused: u64,
}

/// The cheapest way from `a` to `b` over the squares of the box `fd` (laid
/// round them, `Field::of`), pulled taut: its points between `a` and `b`
/// (not those two), and how many corners the true line dropped. Empty where
/// the two are in one square or no way is found. A way whose card has no
/// built way's prices (a lane) is found by the carter's way (`walk`); one
/// whose card has them (a turnpike or a trunk road) by the builder's, which
/// carries the formation's level (`walk_built`), bound by the bill of `old`,
/// the link's course kept before, where given. The box is handed back with it.
pub(crate) fn seek(st: &State, fd: Field, a: (f32, f32), b: (f32, f32), old: Option<&[(f32, f32)]>) -> (Sought, Field) {
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = OnLand { lf, w: st.world.W, h: st.world.H };
    let got = match &fd.card.build {
        Some(bs) => {
            // a built way's search is bound by the bill of the course kept before, graded
            let known = old.and_then(|p| grade(&fd, &land, p, bs.g, None)).map_or(f32::INFINITY, |g| g.bill);
            walk_built(&fd, &land, a, b, known)
        }
        None => walk(&fd, &land, a, b),
    };
    (got, fd)
}

// ---------------------------------------------------------------- the builder's level

/// A row of least costs by the formation's level, in hand-months: level `k`
/// lies `k * RES` metres above the sea, and the row holds levels `k0`,
/// `k0 + 1` and on (infinite where none reaches).
#[derive(Clone, Debug, Default)]
struct Row {
    k0: i32,
    c: Vec<f32>,
}

impl Row {
    fn pinned(k: i32) -> Row {
        Row { k0: k, c: vec![0.0] }
    }

    fn at(&self, k: i32) -> f32 {
        let i = k - self.k0;
        if i >= 0 && (i as usize) < self.c.len() { self.c[i as usize] } else { f32::INFINITY }
    }
}

/// A straight piece of built way as it is priced: read at its two ends and at
/// equal spaces between, in as many gaps as leave none longer than half the
/// search's longest step (a knight's move), and never fewer than two, so that
/// a step of the search is read at its two ends and its middle.
#[derive(Clone, Debug, Default)]
struct Piece {
    /// Each sample's spot (cells), the ground's metres there as earth moved
    /// has left it (`Field::ground_at`), and whether it is over standing water.
    at: Vec<(f32, f32)>,
    ground: Vec<f32>,
    water: Vec<bool>,
    /// The gaps between samples, metres.
    gaps: Vec<f32>,
    /// The square of the box each sample lies in.
    sq: Vec<u32>,
    /// Its length's price (surface and haul, the town's and the ferry's
    /// multiples; infinite where refused), and its surface over land, hand-months.
    price: f32,
    surface: f32,
}

/// Half the search's longest step (a knight's move), in squares: no gap of a
/// piece is longer. The root of the longest step's square, whole numbers that
/// `m::hypotf` would take the same root of (it was `m::hypotf` of each step
/// until 15 December 2026, six million times a run).
fn half_step() -> f32 {
    (STEPS.iter().map(|&(x, y)| x * x + y * y).max().unwrap_or(0) as f32).sqrt() / 2.0
}

/// The earth of a sample whose formation stands `d` metres below the ground
/// (negative: above it, a bank), for `w` metres of way: the formation's
/// width times the depth, and the side slopes' two triangles, at the hands a
/// cubic metre takes (`EARTH`), in hand-months.
fn earth_at(b: f32, d: f32, w: f32) -> f32 {
    w * EARTH * (b * d.abs() + SIDE * d * d)
}

/// How many levels a straight piece `dist` cells long climbs at grade `g`,
/// read in its gaps as `Piece` reads it, each gap's reach whole (`reach`).
pub(crate) fn straight_reach(g: f32, dist: f32) -> i32 {
    let n = ((dist * FINE as f32 / half_step() - 1e-3).ceil() as usize).max(2);
    n as i32 * reach(g, dist / n as f32 * CELL_M, false).unwrap_or(0)
}

/// How many levels the formation may change by over a gap of `gap` metres
/// at grade `g`; any where either end is over standing water.
fn reach(g: f32, gap: f32, water: bool) -> Option<i32> {
    if water { None } else { Some(((g * gap / RES) + 1e-4).floor() as i32) }
}

/// How many levels a formation climbs or falls for nothing over a gap of
/// `gap` metres (`BuildStep::free`): none where rise and fall has no price.
fn free_reach(bs: &BuildStep, gap: f32) -> i32 {
    if bs.rise > 0.0 { reach(bs.free, gap, false).unwrap_or(0) } else { 0 }
}

/// What a formation's rise and fall costs over a gap of `gap` metres where
/// it changes by `dk` levels: `BuildStep::rise` for each metre past the free
/// grade's reach, as `slide_g` sums it.
fn rise_cost(bs: &BuildStep, gap: f32, dk: i32) -> f32 {
    if bs.rise > 0.0 { bs.rise * RES * (dk.abs() - free_reach(bs, gap)).max(0) as f32 } else { 0.0 }
}

/// What a sample of a built way costs for `w` metres of it, its formation
/// at level `k` and the ground at `ground`, at square `sq` of the box: its
/// earth, a tunnel or a viaduct, the least (`BuildStep::earth`), and where it
/// lies deeper than the year's deepest shaft (`BuildStep::deep`) and the box
/// has the cover term's ground (`deep`), the tunnel with the interest on its
/// years of building (`Deep`). With no such ground, `BuildStep::earth` to the bit.
#[inline]
fn priced_at(bs: &BuildStep, deep: Option<&Deep>, sq: u32, ground: f32, k: i32, w: f32) -> f32 {
    let d = ground - k as f32 * RES;
    if d > bs.deep {
        if let Some(dp) = deep {
            let t = w * (bs.tunnel + bs.cover * d);
            return earth_at(bs.b, d, w).min(t + t * dp.share(sq, k as f32 * RES + bs.deep));
        }
    }
    bs.earth(d, w)
}

/// The interim cover term's ground, for a box and a year (docs/rules/rail-course.md,
/// "The cover beyond the era's deepest shaft"): a metre of tunnel whose cover passes
/// the year's deepest shaft (`BuildStep::deep`, D) is reached by no shaft, and is
/// driven from where a heading could start, the nearest square of the corridor
/// (`Field::within`) whose ground lies no more than D above the formation: a
/// portal, or a shaft the era could sink. Its money waits x / v years, x that
/// distance and v a face's pace, and pays interest at the railway's hurdle:
/// the tunnel's price times (1 + hurdle)^(x / v) - 1, that power less one being
/// the term's share. Where no square of the corridor lies within D of the
/// level, the heading starts at the nearer of the link's two points. Matter's
/// card of structures replaces it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Deep {
    /// For each square of the box, its run of `steps`: the squares of the
    /// corridor nearest it in turn whose ground is lower than every nearer
    /// one's, each as (its ground's metres, the share at its distance).
    at: Vec<(u32, u32)>,
    steps: Vec<(f32, f32)>,
    /// For each square of the box, the share at its distance to the nearer of the two points.
    end: Vec<f32>,
    /// ln(1 + hurdle), for the years read back from a share.
    lnh: f32,
}

impl Deep {
    /// The term's ground in the box `fd` for a link from `a` to `b`, a face
    /// driving `pace` metres a year and the money waiting at `hurdle`.
    pub(crate) fn of(fd: &Field, a: (f32, f32), b: (f32, f32), pace: f32, hurdle: f32) -> Deep {
        let f = FINE as f32;
        let (nx, n) = (fd.nx, fd.nx * fd.ny);
        let hx = 2 * nx + 1;
        let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
        let on = fd.within(a, b);
        let per_m = m::lnf(1.0 + hurdle) / pace;
        let share = |x: f32| m::expf(x * per_m) - 1.0;
        let cand: Vec<(usize, (f32, f32), f32)> = (0..n).filter(|&i| on[i]).map(|i| (i, mid(i), fd.carter.h2[(2 * (i / nx) + 1) * hx + 2 * (i % nx) + 1])).collect();
        let mut dp = Deep { at: Vec::with_capacity(n), steps: Vec::new(), end: Vec::with_capacity(n), lnh: m::lnf(1.0 + hurdle) };
        let mut near: Vec<(f32, f32)> = Vec::with_capacity(cand.len());
        for i in 0..n {
            let p = mid(i);
            near.clear();
            near.extend(cand.iter().map(|&(_, q, z)| (m::hypotf(q.0 - p.0, q.1 - p.1) * CELL_M, z)));
            near.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
            let first = dp.steps.len() as u32;
            let mut low = f32::INFINITY;
            for &(x, z) in &near {
                if z < low {
                    low = z;
                    dp.steps.push((z, share(x)));
                }
            }
            dp.at.push((first, dp.steps.len() as u32));
            dp.end.push(share(m::hypotf(a.0 - p.0, a.1 - p.1).min(m::hypotf(b.0 - p.0, b.1 - p.1)) * CELL_M));
        }
        dp
    }

    /// The term's share at square `sq` for a formation whose level plus D is `top` metres.
    #[inline]
    fn share(&self, sq: u32, top: f32) -> f32 {
        let (i, j) = self.at[sq as usize];
        for &(z, s) in &self.steps[i as usize..j as usize] {
            if z <= top {
                return s;
            }
        }
        self.end[sq as usize]
    }

    /// Whether some square of the corridor lies within D of the formation at square `sq`.
    pub(crate) fn reached(&self, sq: u32, top: f32) -> bool {
        let (i, j) = self.at[sq as usize];
        self.steps[i as usize..j as usize].iter().any(|&(z, _)| z <= top)
    }

    /// The years of building a share stands for: the distance x over the pace.
    pub(crate) fn years(&self, share: f32) -> f32 {
        m::lnf(1.0 + share) / self.lnh
    }

    /// The share at square `sq` for a formation whose level plus D is `top` metres, and whether
    /// some square of the corridor lies within D of it.
    pub(crate) fn share_at(&self, sq: u32, top: f32) -> f32 {
        self.share(sq, top)
    }

    /// The term's ground along a straight piece alone, with no box (a
    /// railway's route, `rail_course::route_prices`): the piece's samples,
    /// their ground `ground` and `gap` metres apart, stand for the squares, a
    /// sample's `sq` being its index. A heading starts at the nearest sample
    /// along the line itself whose ground lies no more than D above the
    /// formation, or where none does at the nearer of the piece's two ends.
    pub(crate) fn on_line(ground: &[f32], gap: f32, pace: f32, hurdle: f32) -> Deep {
        let n = ground.len();
        let per_m = m::lnf(1.0 + hurdle) / pace;
        let share = |x: f32| m::expf(x * per_m) - 1.0;
        let mut dp = Deep { at: Vec::with_capacity(n), steps: Vec::new(), end: Vec::with_capacity(n), lnh: m::lnf(1.0 + hurdle) };
        let mut near: Vec<(f32, f32)> = Vec::with_capacity(n);
        for i in 0..n {
            near.clear();
            near.extend((0..n).map(|j| ((i as f32 - j as f32).abs() * gap, ground[j])));
            near.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
            let first = dp.steps.len() as u32;
            let mut low = f32::INFINITY;
            for &(x, z) in &near {
                if z < low {
                    low = z;
                    dp.steps.push((z, share(x)));
                }
            }
            dp.at.push((first, dp.steps.len() as u32));
            dp.end.push(share(i.min(n - 1 - i) as f32 * gap));
        }
        dp
    }
}

/// `slide` with rise and fall priced: for each level `k` from `lo` to `hi`, the
/// least over the levels `j` of `src` within `r` of `k` of `src[j]` and `p`
/// for each level by which `j` lies further from `k` than `free`. Where `p` is
/// nought, or `free` reaches as far as `r`, `slide` itself. The band is read
/// as a window of `free` (`slide`) and then a bounded linear transform over
/// the `r - free` levels beyond it, which is exact: float addition keeps the
/// order, so the least of the window plus a level's price is the least of
/// each plus it. Each level's origin is the window's at the level it came
/// from, the lowest of equals in each pass.
#[allow(clippy::too_many_arguments)]
fn slide_g(src: &[f32], k0: i32, r: Option<i32>, free: i32, p: f32, lo: i32, hi: i32, out: &mut Vec<f32>, arg: &mut Vec<i32>, room: &mut Room) {
    let Some(r) = r.filter(|&r| p > 0.0 && free < r) else {
        return slide(src, k0, r, lo, hi, out, arg, room);
    };
    let big = r - free;
    let (mut m, mut ma) = (std::mem::take(&mut room.m1), std::mem::take(&mut room.a1));
    slide(src, k0, Some(free), lo - big, hi + big, &mut m, &mut ma, room);
    out.clear();
    arg.clear();
    let last = k0 + src.len() as i32 - 1;
    for k in lo..=hi {
        let mut best = (f32::INFINITY, k.clamp(k0, last));
        for d in -big..=big {
            let i = (k + d - (lo - big)) as usize;
            let c = m[i] + p * d.abs() as f32;
            if c < best.0 {
                best = (c, ma[i]);
            }
        }
        out.push(best.0);
        arg.push(best.1);
    }
    (room.m1, room.a1) = (m, ma);
}

/// `slide_g` with a tunnel's ends priced (`BuildStep::end`): from a sample whose ground is
/// `g0` to one whose ground is `g1`, a level that passes from a tunnel to no tunnel, or back,
/// pays `end` once, each sample's kind read at its own level (`BuildStep::class`, which
/// does not move with it). The levels of each kind at the first sample are windowed apart
/// (`slide_g`) and the two joined at each level, the other kind's with `end`: exact, as
/// `slide_g` is. Over standing water, or with no price, `slide_g` itself.
#[allow(clippy::too_many_arguments)]
fn slide_e(src: &[f32], k0: i32, r: Option<i32>, free: i32, p: f32, lo: i32, hi: i32, out: &mut Vec<f32>, arg: &mut Vec<i32>, room: &mut Room, bs: &BuildStep, g0: f32, w0: bool, g1: f32, w1: bool) {
    if !(bs.end > 0.0) || w0 || w1 || r.is_none() {
        return slide_g(src, k0, r, free, p, lo, hi, out, arg, room);
    }
    let tunnel = |g: f32, k: i32| bs.class(g - k as f32 * RES) == Leave::Tunnel;
    let (mut st, mut sn) = (std::mem::take(&mut room.st), std::mem::take(&mut room.sn));
    let (mut ot, mut at, mut on, mut an) = (std::mem::take(&mut room.ot), std::mem::take(&mut room.at), std::mem::take(&mut room.on), std::mem::take(&mut room.an));
    st.clear();
    sn.clear();
    for (j, &c) in src.iter().enumerate() {
        let t = tunnel(g0, k0 + j as i32);
        st.push(if t { c } else { f32::INFINITY });
        sn.push(if t { f32::INFINITY } else { c });
    }
    slide_g(&st, k0, r, free, p, lo, hi, &mut ot, &mut at, room);
    slide_g(&sn, k0, r, free, p, lo, hi, &mut on, &mut an, room);
    out.clear();
    arg.clear();
    for j in 0..ot.len() {
        let k = lo + j as i32;
        let (same, other) = if tunnel(g1, k) { ((ot[j], at[j]), (on[j], an[j])) } else { ((on[j], an[j]), (ot[j], at[j])) };
        let c = other.0 + bs.end;
        let got = if c < same.0 { (c, other.1) } else { same };
        out.push(got.0);
        arg.push(got.1);
    }
    (room.st, room.sn, room.ot, room.at, room.on, room.an) = (st, sn, ot, at, on, an);
}

/// For each level `k` from `lo` to `hi`, the least of `src` (whose first
/// level is `k0`) over the levels within `r` of `k` (all of them where `r` is
/// None), and the level it lies at, the lowest of equals.
#[allow(clippy::too_many_arguments)]
fn slide(src: &[f32], k0: i32, r: Option<i32>, lo: i32, hi: i32, out: &mut Vec<f32>, arg: &mut Vec<i32>, room: &mut Room) {
    out.clear();
    arg.clear();
    let n = src.len() as i32;
    let Some(r) = r else {
        let mut best = (f32::INFINITY, k0);
        for (i, &c) in src.iter().enumerate() {
            if c < best.0 {
                best = (c, k0 + i as i32);
            }
        }
        out.resize((hi - lo + 1).max(0) as usize, best.0);
        arg.resize((hi - lo + 1).max(0) as usize, best.1);
        return;
    };
    if n <= 2 * r + 1 {
        // src no wider than the window: every window holds a run of src from its first level
        // or one to its last, so the least of each is read from src's least so far from
        // either end
        let (pre, suf) = (&mut room.pre, &mut room.suf);
        pre.clear();
        suf.clear();
        suf.resize(n as usize, (f32::INFINITY, 0i32));
        let mut best = (f32::INFINITY, 0i32);
        for (i, &c) in src.iter().enumerate() {
            if c < best.0 {
                best = (c, i as i32);
            }
            pre.push(best);
        }
        let mut best = (f32::INFINITY, n - 1);
        for i in (0..n as usize).rev() {
            if src[i] <= best.0 {
                best = (src[i], i as i32);
            }
            suf[i] = best;
        }
        for k in lo..=hi {
            let (first, last) = ((k - r - k0).max(0), (k + r - k0).min(n - 1));
            let got = if first > last {
                (f32::INFINITY, k - k0)
            } else if first == 0 {
                pre[last as usize]
            } else {
                // the window runs to src's last level, since src is no wider than it
                suf[first as usize]
            };
            out.push(got.0);
            arg.push(got.1 + k0);
        }
        return;
    }
    // a window sliding up the levels, holding the costs of src and their indices, rising from
    // its front: a queue in a plain vector whose front is at `head` (no more than n are pushed)
    let q = &mut room.window;
    q.clear();
    let mut head = 0;
    let mut fed = (lo - r - k0).max(0);
    for k in lo..=hi {
        while fed < n && fed + k0 <= k + r {
            let c = src[fed as usize];
            while q.len() > head && q[q.len() - 1].0 > c {
                q.pop();
            }
            q.push((c, fed));
            fed += 1;
        }
        while head < q.len() && q[head].1 + k0 < k - r {
            head += 1;
        }
        match q.get(head) {
            Some(&(c, j)) => {
                out.push(c);
                arg.push(j + k0);
            }
            None => {
                out.push(f32::INFINITY);
                arg.push(k);
            }
        }
    }
}

/// Drops a row's costs above `bound` (and the infinite ones) from its two
/// ends, and marks those left between infinite.
fn trim(row: &mut Row, orig: &mut Vec<i32>, bound: f32) {
    let keep = |c: f32| c.is_finite() && c <= bound;
    let Some(first) = row.c.iter().position(|&c| keep(c)) else {
        row.c.clear();
        orig.clear();
        return;
    };
    let last = row.c.iter().rposition(|&c| keep(c)).unwrap();
    row.c.truncate(last + 1);
    orig.truncate(last + 1);
    row.c.drain(..first);
    orig.drain(..first);
    row.k0 += first as i32;
    for c in &mut row.c {
        if *c > bound {
            *c = f32::INFINITY;
        }
    }
}

/// What `carry` works in, kept from one piece to the next: the row it
/// hands back (`row`, and for each of its levels the level at the first
/// sample it came from, `orig`), and room to work.
#[derive(Default)]
struct Carried {
    row: Row,
    orig: Vec<i32>,
    next: Row,
    next_orig: Vec<i32>,
    out: Vec<f32>,
    arg: Vec<i32>,
    room: Room,
}

/// Room for `slide` to work in, kept from one call to the next.
#[derive(Default)]
struct Room {
    window: Vec<(f32, i32)>,
    pre: Vec<(f32, i32)>,
    suf: Vec<(f32, i32)>,
    /// `slide_g`'s window of the free reach, and the levels each came from
    m1: Vec<f32>,
    a1: Vec<i32>,
    /// `slide_e`'s row split by kind, and each kind's window and origins
    st: Vec<f32>,
    sn: Vec<f32>,
    ot: Vec<f32>,
    at: Vec<i32>,
    on: Vec<f32>,
    an: Vec<i32>,
}

/// Carries a row of least costs by level across a piece's samples (`ground`,
/// `water`, `gaps`), the row standing at the first: each sample's earth is
/// added for half the gap on each side of it (the trapezoids' rule), and
/// from sample to sample the level changes by no more than grade `g` allows
/// over their gap (`reach`), within the levels `range` (and, where `last` is
/// given, at the last sample within those levels, and before it within the
/// reach of them). Costs above `bound` are dropped. Leaves in `cr` the row
/// at the last sample and, for each of
/// its levels, the level at the first it came from; `trace`, where given,
/// gets for each sample after the first the level at the one before that
/// each of its levels came from.
#[allow(clippy::too_many_arguments)]
fn carry(cr: &mut Carried, row: &Row, ground: &[f32], water: &[bool], gaps: &[f32], sq: &[u32], deep: Option<&Deep>, bs: BuildStep, g: f32, range: (i32, i32), last: Option<(i32, i32)>, bound: f32, mut trace: Option<&mut Vec<Row>>) {
    let n = ground.len();
    let weight = |i: usize| 0.5 * (if i > 0 { gaps[i - 1] } else { 0.0 } + if i + 1 < n { gaps[i] } else { 0.0 });
    let add = |i: usize, w: f32, k: i32| if water[i] { 0.0 } else { priced_at(&bs, deep, sq.get(i).copied().unwrap_or(0), ground[i], k, w) };
    let p = bs.rise * RES;
    cr.row.k0 = row.k0;
    cr.row.c.clear();
    let w0 = weight(0);
    cr.row.c.extend(row.c.iter().enumerate().map(|(i, &c)| c + add(0, w0, row.k0 + i as i32)));
    cr.orig.clear();
    cr.orig.extend(row.k0..row.k0 + row.c.len() as i32);
    for s in 1..n {
        trim(&mut cr.row, &mut cr.orig, bound);
        if cr.row.c.is_empty() {
            return;
        }
        let r = reach(g, gaps[s - 1], water[s - 1] || water[s]);
        let (mut lo, mut hi) = match r {
            Some(r) => ((cr.row.k0 - r).max(range.0), (cr.row.k0 + cr.row.c.len() as i32 - 1 + r).min(range.1)),
            None => range,
        };
        if let Some(last) = last {
            let left: Option<i32> = (s..n - 1).map(|j| reach(g, gaps[j], water[j] || water[j + 1])).sum();
            if let Some(left) = left {
                (lo, hi) = (lo.max(last.0 - left), hi.min(last.1 + left));
            }
        }
        if lo > hi {
            cr.row.c.clear();
            cr.orig.clear();
            return;
        }
        slide_e(&cr.row.c, cr.row.k0, r, free_reach(&bs, gaps[s - 1]), p, lo, hi, &mut cr.out, &mut cr.arg, &mut cr.room, &bs, ground[s - 1], water[s - 1], ground[s], water[s]);
        cr.next.k0 = lo;
        cr.next.c.clear();
        cr.next_orig.clear();
        let ws = weight(s);
        for (j, (&c, &from)) in cr.out.iter().zip(&cr.arg).enumerate() {
            cr.next.c.push(c + add(s, ws, lo + j as i32));
            cr.next_orig.push(cr.orig[(from - cr.row.k0) as usize]);
        }
        if let Some(t) = trace.as_deref_mut() {
            t.push(Row { k0: lo, c: cr.arg.iter().map(|&k| k as f32).collect() });
        }
        std::mem::swap(&mut cr.row, &mut cr.next);
        std::mem::swap(&mut cr.orig, &mut cr.next_orig);
    }
    trim(&mut cr.row, &mut cr.orig, bound);
}

/// What the steps of one length from a square share in `carry_step`, the
/// square's levels the same: the row at the first sample (`c0`, its earth
/// added for the step's first half gap) and the least of it within the
/// grade's reach of each level at the middle (`least`, and the level each came
/// from). Each step reads these through its own bound, as though trimmed by it.
#[derive(Default)]
struct Shared {
    /// how many of `at` hold this square's
    used: usize,
    at: Vec<SharedRow>,
}

#[derive(Default)]
struct SharedRow {
    /// the first gap's bits, and the reach to the middle
    key: (u32, i32),
    c0: Vec<f32>,
    k0: i32,
    least: Vec<f32>,
    from: Vec<i32>,
}

/// `carry` over a step of the search (`Step`: three samples, two gaps), with
/// the last sample's levels within `last` and no trace: the same sums in the
/// same order, without the room a piece of any length takes. With `shared`,
/// the first sample's row and its least within reach of the middle are read
/// from what the steps of the same length from the same square share
/// (`Shared`): a level the bound would have trimmed reads as infinite, as it
/// does in `carry`, and one under it reads the same least from the same level.
#[allow(clippy::too_many_arguments)]
fn carry_step(cr: &mut Carried, row: &Row, st: &Step, deep: Option<&Deep>, bs: BuildStep, g: f32, range: (i32, i32), last: (i32, i32), bound: f32, shared: Option<&mut Shared>) {
    let (ground, water, gaps) = (&st.ground, &st.water, &st.gaps);
    let add = |i: usize, w: f32, k: i32| if water[i] { 0.0 } else { priced_at(&bs, deep, st.sq[i], ground[i], k, w) };
    let p = bs.rise * RES;
    let keep = |c: f32| c.is_finite() && c <= bound;
    let ws = [0.5 * (0.0 + gaps[0]), 0.5 * (gaps[0] + gaps[1]), 0.5 * (gaps[1] + 0.0)];
    let r = reach(g, gaps[0], water[0] || water[1]);
    // (the steps from a square share nothing where a tunnel's ends are priced: the charge reads each step's middle)
    if let (Some(sh), Some(r), true) = (shared, r, !(bs.end > 0.0)) {
        let key = (gaps[0].to_bits(), r);
        let i = match sh.at[..sh.used].iter().position(|x| x.key == key) {
            Some(i) => i,
            None => {
                if sh.used == sh.at.len() {
                    sh.at.push(SharedRow::default());
                }
                let x = &mut sh.at[sh.used];
                sh.used += 1;
                x.key = key;
                x.c0.clear();
                x.c0.extend(row.c.iter().enumerate().map(|(i, &c)| c + add(0, ws[0], row.k0 + i as i32)));
                let (lo, hi) = ((row.k0 - r).max(range.0), (row.k0 + row.c.len() as i32 - 1 + r).min(range.1));
                x.k0 = lo;
                slide_g(&x.c0, row.k0, Some(r), free_reach(&bs, gaps[0]), p, lo, hi, &mut x.least, &mut x.from, &mut cr.room);
                sh.used - 1
            }
        };
        let x = &sh.at[i];
        let (Some(f), Some(l)) = (x.c0.iter().position(|&c| keep(c)), x.c0.iter().rposition(|&c| keep(c))) else {
            cr.row.c.clear();
            cr.orig.clear();
            return;
        };
        let k0 = row.k0 + f as i32;
        let (mut lo, mut hi) = ((k0 - r).max(range.0), (k0 + (l - f) as i32 + r).min(range.1));
        if let Some(left) = reach(g, gaps[1], water[1] || water[2]) {
            (lo, hi) = (lo.max(last.0 - left), hi.min(last.1 + left));
        }
        if lo > hi {
            cr.row.c.clear();
            cr.orig.clear();
            return;
        }
        cr.out.clear();
        cr.arg.clear();
        for k in lo..=hi {
            let j = (k - x.k0) as usize;
            let c = x.least[j];
            cr.out.push(if c <= bound { c } else { f32::INFINITY });
            cr.arg.push(x.from[j]);
        }
        return carry_on(cr, st, deep, ws, bs, g, range, last, bound, lo);
    }
    // the first sample, trimmed: each level's own, so where it came from is itself
    let a = &mut cr.row.c;
    a.clear();
    a.extend(row.c.iter().enumerate().map(|(i, &c)| c + add(0, ws[0], row.k0 + i as i32)));
    let (Some(f), Some(l)) = (a.iter().position(|&c| keep(c)), a.iter().rposition(|&c| keep(c))) else {
        a.clear();
        cr.orig.clear();
        return;
    };
    for c in &mut a[f..=l] {
        if *c > bound {
            *c = f32::INFINITY;
        }
    }
    let k0 = row.k0 + f as i32;
    // to the middle
    let (mut lo, mut hi) = match r {
        Some(r) => ((k0 - r).max(range.0), (k0 + (l - f) as i32 + r).min(range.1)),
        None => range,
    };
    if let Some(left) = reach(g, gaps[1], water[1] || water[2]) {
        (lo, hi) = (lo.max(last.0 - left), hi.min(last.1 + left));
    }
    if lo > hi {
        cr.row.c.clear();
        cr.orig.clear();
        return;
    }
    slide_e(&cr.row.c[f..=l], k0, r, free_reach(&bs, gaps[0]), p, lo, hi, &mut cr.out, &mut cr.arg, &mut cr.room, &bs, ground[0], water[0], ground[1], water[1]);
    carry_on(cr, st, deep, ws, bs, g, range, last, bound, lo)
}

/// The rest of `carry_step`, from the middle's least (`cr.out` and
/// `cr.arg`, from level `lo` on) to the last sample.
#[allow(clippy::too_many_arguments)]
fn carry_on(cr: &mut Carried, st: &Step, deep: Option<&Deep>, ws: [f32; 3], bs: BuildStep, g: f32, range: (i32, i32), last: (i32, i32), bound: f32, lo: i32) {
    let (ground, water, gaps) = (&st.ground, &st.water, &st.gaps);
    let add = |i: usize, w: f32, k: i32| if water[i] { 0.0 } else { priced_at(&bs, deep, st.sq[i], ground[i], k, w) };
    let keep = |c: f32| c.is_finite() && c <= bound;
    let mid = &mut cr.next.c;
    mid.clear();
    mid.extend(cr.out.iter().enumerate().map(|(j, &c)| c + add(1, ws[1], lo + j as i32)));
    let (Some(f), Some(l)) = (mid.iter().position(|&c| keep(c)), mid.iter().rposition(|&c| keep(c))) else {
        cr.row.c.clear();
        cr.orig.clear();
        return;
    };
    for c in &mut mid[f..=l] {
        if *c > bound {
            *c = f32::INFINITY;
        }
    }
    // where each level of the middle came from, the trimmed run of `arg`
    cr.next_orig.clear();
    cr.next_orig.extend_from_slice(&cr.arg[f..=l]);
    let k0 = lo + f as i32;
    // to the last sample
    let r = reach(g, gaps[1], water[1] || water[2]);
    let (mut lo, mut hi) = match r {
        Some(r) => ((k0 - r).max(range.0), (k0 + (l - f) as i32 + r).min(range.1)),
        None => range,
    };
    (lo, hi) = (lo.max(last.0), hi.min(last.1));
    if lo > hi {
        cr.row.c.clear();
        cr.orig.clear();
        return;
    }
    slide_e(&cr.next.c[f..=l], k0, r, free_reach(&bs, gaps[1]), bs.rise * RES, lo, hi, &mut cr.out, &mut cr.arg, &mut cr.room, &bs, ground[1], water[1], ground[2], water[2]);
    cr.row.k0 = lo;
    cr.row.c.clear();
    cr.orig.clear();
    for (j, (&c, &from)) in cr.out.iter().zip(&cr.arg).enumerate() {
        cr.row.c.push(c + add(2, ws[2], lo + j as i32));
        cr.orig.push(cr.next_orig[(from - k0) as usize]);
    }
    trim(&mut cr.row, &mut cr.orig, bound);
}

impl Field {
    /// The straight piece from `p` to `q` as a built way prices it (`Piece`),
    /// the ground at each sample read by `ground` (its index and spot); None
    /// where it leaves the box.
    fn piece_by(&self, p: (f32, f32), q: (f32, f32), ground: impl Fn(usize, (f32, f32)) -> f32) -> Option<Piece> {
        let bs = self.card.build.as_ref()?;
        let cw = &self.carter;
        let f = FINE as f32;
        let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
        let n = ((dist * f / half_step() - 1e-3).ceil() as usize).max(2);
        let len = dist / n as f32;
        let mut pc = Piece { gaps: vec![len * CELL_M; n], ..Piece::default() };
        let mut prev = 0;
        for s in 0..=n {
            let t = s as f32 / n as f32;
            let at = if s == 0 { p } else if s == n { q } else { (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) };
            let v = self.square(at)?;
            if s > 0 {
                let r = 0.5 * (cw.open[prev] + cw.open[v]);
                pc.price += if r.is_finite() { len * self.per_length(r, 0.5 * (cw.town[prev] + cw.town[v])) } else { f32::INFINITY };
                if !self.water(r) {
                    pc.surface += len * bs.surface;
                }
            }
            pc.ground.push(ground(s, at));
            pc.water.push(self.water(cw.open[v]));
            pc.sq.push(v as u32);
            pc.at.push(at);
            prev = v;
        }
        Some(pc)
    }

    /// A step of the builder's search from `p` to `q` (square `to`), its ground
    /// `hs` at its two ends and its middle: the straight piece `piece_by`
    /// reads, in its two gaps, without the room a piece of any length takes.
    /// None where it leaves the box, is refused, or is read in more than two gaps.
    fn step(&self, p: (f32, f32), q: (f32, f32), to: u32, hs: [f32; 3]) -> Option<Step> {
        let cw = &self.carter;
        let f = FINE as f32;
        let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
        let n = ((dist * f / half_step() - 1e-3).ceil() as usize).max(2);
        if n != 2 {
            return None;
        }
        let len = dist / n as f32;
        let mut price = 0.0f32;
        let mut water = [false; 3];
        let mut sq = [0u32; 3];
        let mut prev = 0;
        for s in 0..=n {
            let t = s as f32 / n as f32;
            let at = if s == 0 { p } else if s == n { q } else { (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) };
            let v = self.square(at)?;
            if s > 0 {
                let r = 0.5 * (cw.open[prev] + cw.open[v]);
                price += if r.is_finite() { len * self.per_length(r, 0.5 * (cw.town[prev] + cw.town[v])) } else { f32::INFINITY };
            }
            water[s] = self.water(cw.open[v]);
            sq[s] = v as u32;
            prev = v;
        }
        price.is_finite().then_some(Step { to, price, ground: hs, water, gaps: [len * CELL_M; 2], sq })
    }

    /// The levels a built way's formation may take in the box: no further
    /// than its ground's least and most on the lattice of half squares, and
    /// none below the sea.
    pub(crate) fn levels(&self) -> (i32, i32) {
        let (lo, hi) = self.carter.h2.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &z| (lo.min(z), hi.max(z)));
        ((lo.max(0.0) / RES).floor() as i32, (hi / RES).ceil() as i32)
    }

    /// The squares of the box a built way's search reads: those within its
    /// card's corridor of the straight line from `a` to `b` (`Card::corridor`), or all,
    /// and beside the line within its flank (`Card::flank`).
    fn within(&self, a: (f32, f32), b: (f32, f32)) -> Vec<bool> {
        let f = FINE as f32;
        let seg = [a.0, a.1, b.0, b.1];
        let wide = self.card.corridor.unwrap_or(f32::INFINITY);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy;
        (0..self.nx * self.ny)
            .map(|i| {
                let (px, py) = (((self.x0 + (i % self.nx) as isize) as f32 + 0.5) / f, ((self.y0 + (i / self.nx) as isize) as f32 + 0.5) / f);
                let d = seg_dist(px, py, &seg);
                d <= wide / f
                    || self.card.flank.is_some_and(|fl| {
                        let t = if l2 > 0.0 { ((px - a.0) * dx + (py - a.1) * dy) / l2 } else { -1.0 };
                        (0.0..=1.0).contains(&t) && d <= fl / f
                    })
            })
            .collect()
    }

    /// Whether `b`'s square can be reached from `a`'s by the search's steps
    /// over the squares it reads that are not standing water: where not, no
    /// search over the squares finds a way (a step is refused where any of
    /// its three samples is over water), so a railway asks this first.
    pub(crate) fn reachable(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (Some(sa), Some(sb)) = (self.square(a), self.square(b)) else { return false };
        let on = self.within(a, b);
        let ok = |i: usize| i == sa || i == sb || (on[i] && !self.water(self.carter.open[i]));
        let mut seen = vec![false; self.nx * self.ny];
        let mut todo = vec![sa];
        seen[sa] = true;
        while let Some(u) = todo.pop() {
            if u == sb {
                return true;
            }
            let (ux, uy) = ((u % self.nx) as isize, (u / self.nx) as isize);
            for &(dx, dy) in &STEPS {
                let (vx, vy) = (ux + dx, uy + dy);
                if vx < 0 || vy < 0 || vx as usize >= self.nx || vy as usize >= self.ny {
                    continue;
                }
                let v = vy as usize * self.nx + vx as usize;
                if !seen[v] && ok(v) {
                    seen[v] = true;
                    todo.push(v);
                }
            }
        }
        false
    }

    /// What the length of the straight piece from `p` to `q` costs a built
    /// way, its earth aside (`Piece::price`); None where it leaves the box.
    pub(crate) fn length_price(&self, p: (f32, f32), q: (f32, f32)) -> Option<f32> {
        // (the ground is not read: the price of length does not need it)
        self.piece_by(p, q, |_, _| 0.0).map(|pc| pc.price)
    }

    /// The least grade, from `g` up by 5 per cent at a time, at which the
    /// straight piece from `a` at level `ka` to `b` at level `kb` climbs from
    /// one to the other, as the search reads it (`least_grade`): `g` itself
    /// where it does, or where the piece leaves the box or crosses standing
    /// water a ferry may cross (none, for a way that rounds it, `Card::round_water`).
    pub(crate) fn straight_grade<L: Fine + ?Sized>(&self, l: &L, a: (f32, f32), ka: i32, b: (f32, f32), kb: i32, g: f32) -> f32 {
        self.piece(l, a, b).map_or(g, |pc| least_grade(&pc, ka, kb, g, self.card.round_water))
    }

    /// The straight piece from `p` to `q`, the ground read on the line.
    fn piece<L: Fine + ?Sized>(&self, l: &L, p: (f32, f32), q: (f32, f32)) -> Option<Piece> {
        self.piece_by(p, q, |_, at| self.ground_at(l, at.0, at.1))
    }

    /// What the straight piece from `p` at level `kp` to `q` at level `kq`
    /// costs a built way at grade `g`, its levels within `range`: its length's
    /// price and the least earth of a formation between those two levels;
    /// infinite where refused or out of reach, or above `bound`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pinned<L: Fine + ?Sized>(&self, l: &L, p: (f32, f32), kp: i32, q: (f32, f32), kq: i32, g: f32, range: (i32, i32), bound: f32) -> f32 {
        let (Some(bs), Some(pc)) = (self.card.build, self.piece(l, p, q)) else { return f32::INFINITY };
        if !pc.price.is_finite() {
            return f32::INFINITY;
        }
        let range = (range.0.min(kp).min(kq), range.1.max(kp).max(kq));
        let mut cr = Carried::default();
        carry(&mut cr, &Row::pinned(kp), &pc.ground, &pc.water, &pc.gaps, &pc.sq, self.deep.as_ref(), bs, g, range, Some((kq, kq)), bound - pc.price, None);
        cr.row.at(kq) + pc.price
    }
}

/// A course's formation as the builder's way grades it (`grade`).
pub(crate) struct Graded {
    /// The bill, hand-months: its length's price (surface and haul, the
    /// town's and the ferry's multiples) and its earth; and what building it
    /// costs: its surface for its length over land, and its earth.
    pub(crate) bill: f32,
    pub(crate) build: f32,
    /// The earth it moves, m3.
    pub(crate) earth: f32,
    /// The formation's `[x, y, level]` at each of its samples, and its level at each point of the course.
    pub(crate) samples: Vec<[f32; 3]>,
    pub(crate) levels: Vec<f32>,
    /// The ground's metres at each sample as the way found it (as earth
    /// moved has left it), and whether the sample is over standing water.
    pub(crate) ground: Vec<f32>,
    pub(crate) water: Vec<bool>,
    /// Rise and fall (`BuildStep::rise`): the metres climbed and fallen
    /// beyond the free grade, gap by gap, and their price, hand-months (in
    /// the bill, not in what building costs). Nought where it has no price.
    pub(crate) beyond: f32,
    pub(crate) rise: f32,
    /// The interim cover term (`Deep`), hand-months (in the bill and in what
    /// building costs, not in the earth); the metres of tunnel beyond the
    /// year's deepest shaft, the longest drive to one of them in years, and
    /// how many of its samples no square of the corridor lay within D of.
    pub(crate) cover: f32,
    pub(crate) deep_m: f32,
    pub(crate) drive: f32,
    pub(crate) unreached: u32,
    /// A tunnel's ends (`BuildStep::end`): how many, and their price,
    /// hand-months (in the bill and in what building costs).
    pub(crate) portals: u32,
    pub(crate) ends: f32,
}

/// The grader (the builder's way): the formation of a course of points `pts`
/// (its two places first and last) that moves least earth while it climbs
/// no steeper than grade `g`, meeting the ground (as earth moved has left it)
/// at both places, each straight length read as `Piece` reads it, its levels
/// those the box allows (`Field::levels`) and those at its corners free, or
/// `pins` where given (one for each point); and its bill, read back from that
/// formation. It is the search's own sum (`carry`), so a course the search
/// found, read back at the levels it carried to its corners, bills the
/// search's sum along it. None where a piece is refused (standing water), the
/// ends are out of reach at `g`, or not a built way's box.
pub(crate) fn grade<L: Fine + ?Sized>(fd: &Field, l: &L, pts: &[(f32, f32)], g: f32, pins: Option<&[i32]>) -> Option<Graded> {
    let bs = fd.card.build?;
    // the whole course's samples, each corner shared by the pieces on either side of it
    let (mut at, mut ground, mut water, mut gaps, mut sq, mut corner) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), vec![0usize]);
    let (mut price, mut surface) = (0.0f32, 0.0f32);
    for pair in pts.windows(2) {
        let pc = fd.piece(l, pair[0], pair[1])?;
        if !pc.price.is_finite() {
            return None;
        }
        let skip = if at.is_empty() { 0 } else { 1 };
        at.extend_from_slice(&pc.at[skip..]);
        ground.extend_from_slice(&pc.ground[skip..]);
        water.extend_from_slice(&pc.water[skip..]);
        sq.extend_from_slice(&pc.sq[skip..]);
        gaps.extend_from_slice(&pc.gaps);
        price += pc.price;
        surface += pc.surface;
        corner.push(at.len() - 1);
    }
    let n = at.len();
    let kof = |z: f32| (z / RES).round() as i32;
    // the levels pinned: the two ends' the ground's, or every corner's as given
    let pins: Vec<i32> = match pins {
        Some(p) if p.len() == corner.len() => p.to_vec(),
        Some(_) => return None,
        None => vec![kof(ground[0]), kof(ground[n - 1])],
    };
    let ends: Vec<usize> = if pins.len() == 2 { vec![0, n - 1] } else { corner.clone() };
    let (lo, hi) = fd.levels();
    let (lo, hi) = (lo.min(*pins.iter().min()?), hi.max(*pins.iter().max()?));
    let (mut trace, mut cr) = (Vec::new(), Carried::default());
    let mut ks = vec![0; n];
    for (j, e) in ends.windows(2).enumerate() {
        let (first, last) = (pins[j], pins[j + 1]);
        trace.clear();
        carry(&mut cr, &Row::pinned(first), &ground[e[0]..=e[1]], &water[e[0]..=e[1]], &gaps[e[0]..e[1]], &sq[e[0]..=e[1]], fd.deep.as_ref(), bs, g, (lo, hi), Some((last, last)), f32::INFINITY, Some(&mut trace));
        if !cr.row.at(last).is_finite() {
            return None;
        }
        // the formation, read back from the piece's last sample to its first
        ks[e[1]] = last;
        for i in (e[0] + 1..=e[1]).rev() {
            let t = &trace[i - 1 - e[0]];
            ks[i - 1] = t.c[(ks[i] - t.k0) as usize] as i32;
        }
    }
    let z = |k: i32| k as f32 * RES;
    let mut moved = 0.0f32;
    let (mut cover, mut deep_m, mut drive, mut unreached) = (0.0f32, 0.0f32, 0.0f32, 0u32);
    for i in 0..n {
        if !water[i] {
            let w = 0.5 * (if i > 0 { gaps[i - 1] } else { 0.0 } + if i + 1 < n { gaps[i] } else { 0.0 });
            let e = bs.earth(ground[i] - z(ks[i]), w);
            moved += e;
            if let Some(dp) = fd.deep.as_ref().filter(|_| ground[i] - z(ks[i]) > bs.deep) {
                // (the cover term apart from the earth, and the tunnel beyond the year's deepest shaft)
                cover += priced_at(&bs, Some(dp), sq[i], ground[i], ks[i], w) - e;
                if bs.class(ground[i] - z(ks[i])) == Leave::Tunnel {
                    let top = z(ks[i]) + bs.deep;
                    deep_m += w;
                    drive = drive.max(dp.years(dp.share_at(sq[i], top)));
                    unreached += !dp.reached(sq[i], top) as u32;
                }
            }
        }
    }
    // rise and fall, gap by gap, and a tunnel's ends where one begins or ends
    let (mut beyond, mut rise, mut portals) = (0.0f32, 0.0f32, 0u32);
    for i in 0..n.saturating_sub(1) {
        if bs.rise > 0.0 && !(water[i] || water[i + 1]) {
            let dk = ks[i + 1] - ks[i];
            beyond += RES * (dk.abs() - free_reach(&bs, gaps[i])).max(0) as f32;
            rise += rise_cost(&bs, gaps[i], dk);
        }
        if bs.end > 0.0 && !(water[i] || water[i + 1]) {
            let tunnel = |j: usize| bs.class(ground[j] - z(ks[j])) == Leave::Tunnel;
            portals += (tunnel(i) != tunnel(i + 1)) as u32;
        }
    }
    let ends = bs.end * portals as f32;
    let samples = (0..n).map(|i| [at[i].0, at[i].1, z(ks[i])]).collect();
    let levels = corner.iter().map(|&i| z(ks[i])).collect();
    Some(Graded { bill: price + moved + cover + rise + ends, build: surface + moved + cover + ends, earth: moved / EARTH, samples, levels, ground, water, beyond, rise, cover, deep_m, drive, unreached, portals, ends })
}

/// The levels of a line's points `pts` graded by the builder's sum (a
/// railway's, where `ways.rail_bank_price` is on): the straight piece of each
/// link (`fds[i]` its box, from `pts[i]` to `pts[i + 1]`) carried in one pass
/// with its earth, tunnels and viaducts, rise and fall and the cover term in
/// the sum, at each grade of `ladder` (gentlest first, the bank last), the
/// link's ruling price at that grade (`ruling(i, g)`) added once, the least
/// taken level by level. A grade is not tried once its ruling price and the
/// piece carried at the bank reach the least found at every level (a steeper
/// grade never costs the piece more, and its ruling price only rises). The
/// points in `pins` are held at their levels; the others are free. Past the
/// bank only between two held points that the bank cannot join, at the least
/// grade their straight piece needs (`least_grade`). Where a piece leaves its
/// box, the step is free within the bank's climb. Returns a level for each point.
#[allow(clippy::too_many_arguments)]
pub(crate) fn level_line<L: Fine + ?Sized>(fds: &[Field], l: &L, pts: &[(f32, f32)], pins: &[Option<i32>], ladder: &[f32], ruling: &dyn Fn(usize, f32) -> f32) -> Vec<i32> {
    let n = pts.len();
    let bank = *ladder.last().expect("a ladder");
    // the levels any point or sample may take: every box's, and the held points'
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for fd in fds {
        let (a, b) = fd.levels();
        (lo, hi) = (lo.min(a), hi.max(b));
    }
    for p in pins.iter().flatten() {
        (lo, hi) = (lo.min(*p), hi.max(*p));
    }
    if lo > hi {
        return pins.iter().map(|p| p.unwrap_or(0)).collect();
    }
    let width = (hi - lo + 1) as usize;
    let full = |r: &Row, out: &mut Vec<f32>| {
        out.clear();
        out.resize(width, f32::INFINITY);
        for (j, &c) in r.c.iter().enumerate() {
            let k = r.k0 + j as i32;
            if k >= lo && k <= hi {
                out[(k - lo) as usize] = c;
            }
        }
    };
    let held = |i: usize, row: &mut Vec<f32>| {
        if let Some(p) = pins[i] {
            for (j, c) in row.iter_mut().enumerate() {
                if lo + j as i32 != p {
                    *c = f32::INFINITY;
                }
            }
        }
    };
    let mut row = vec![0.0f32; width];
    held(0, &mut row);
    // for each point after the first, the level at the one before each of its levels came from
    let mut from: Vec<Vec<i32>> = Vec::with_capacity(n);
    let mut cr = Carried::default();
    let (mut best, mut at_bank, mut got) = (Vec::new(), Vec::new(), Vec::new());
    // the row at each point so far, and the grade each link is held to where two held points
    // lie further apart than the bank climbs over the points between them (none: the ladder)
    let mut rows_at: Vec<Vec<f32>> = vec![row.clone()];
    let mut floor = vec![0.0f32; n - 1];
    let mut i = 0;
    while i < n - 1 {
        row.clone_from(&rows_at[i]);
        let start = Row { k0: lo, c: row.clone() };
        let pc = fds[i].piece(l, pts[i], pts[i + 1]).filter(|pc| pc.price.is_finite());
        let bs = fds[i].card.build.expect("a built way's box");
        let deep = fds[i].deep.as_ref();
        let mut arg = vec![0i32; width];
        // (a piece over standing water may change its level freely there, as the search's steps
        // do; the points themselves keep within the grade's climb of each other over the
        // straight line, as without the price)
        let dist = m::hypotf(pts[i + 1].0 - pts[i].0, pts[i + 1].1 - pts[i].1);
        best.clear();
        best.resize(width, f32::INFINITY);
        // carries the start row along the piece at grade g, and takes its levels where they better `best`
        let take = |g: f32, cr: &mut Carried, best: &mut Vec<f32>, arg: &mut Vec<i32>, got: &mut Vec<f32>| {
            let Some(pc) = pc.as_ref() else { return };
            carry(cr, &start, &pc.ground, &pc.water, &pc.gaps, &pc.sq, deep, bs, g, (lo, hi), None, f32::INFINITY, None);
            let price = ruling(i, g);
            let r = straight_reach(g, dist);
            full(&cr.row, got);
            for j in 0..width {
                let c = got[j] + price;
                if c < best[j] && c.is_finite() && (lo + j as i32 - cr.orig[(lo + j as i32 - cr.row.k0) as usize]).abs() <= r {
                    best[j] = c;
                    arg[j] = cr.orig[(lo + j as i32 - cr.row.k0) as usize];
                }
            }
        };
        if floor[i] > 0.0 {
            take(floor[i], &mut cr, &mut best, &mut arg, &mut got);
        } else if let Some(pc) = pc.as_ref() {
            carry(&mut cr, &start, &pc.ground, &pc.water, &pc.gaps, &pc.sq, deep, bs, bank, (lo, hi), None, f32::INFINITY, None);
            full(&cr.row, &mut at_bank);
            let (bank_k0, bank_orig, bank_r) = (cr.row.k0, cr.orig.clone(), straight_reach(bank, dist));
            for &g in ladder {
                let price = ruling(i, g);
                if (0..width).all(|j| !(at_bank[j] + price < best[j])) {
                    break;
                }
                if g < bank {
                    take(g, &mut cr, &mut best, &mut arg, &mut got);
                } else {
                    // the bank, carried already
                    for j in 0..width {
                        let c = at_bank[j] + price;
                        if c < best[j] && (lo + j as i32 - bank_orig[(lo + j as i32 - bank_k0) as usize]).abs() <= bank_r {
                            best[j] = c;
                            arg[j] = bank_orig[(lo + j as i32 - bank_k0) as usize];
                        }
                    }
                }
            }
        } else {
            // a piece that leaves its box: free within the bank's climb
            let mut out = Vec::new();
            slide(&row, lo, Some(straight_reach(bank, dist)), lo, hi, &mut best, &mut out, &mut cr.room);
            arg = out;
        }
        held(i + 1, &mut best);
        if !best.iter().any(|c| c.is_finite()) && floor[i] == 0.0 {
            // two held points the bank cannot join over the points between them: those links
            // held to the least grade at which the straight pieces between climb it, and levelled again
            if let (Some(b), Some(i0)) = (pins[i + 1], (0..=i).rev().find(|&j| pins[j].is_some())) {
                let need = (b - pins[i0].unwrap()).abs();
                let pcs: Vec<Option<Piece>> = (i0..=i).map(|j| fds[j].piece(l, pts[j], pts[j + 1])).collect();
                let climb = |g: f32| -> i64 {
                    pcs.iter()
                        .map(|pc| match pc {
                            Some(pc) if !(0..pc.gaps.len()).any(|k| pc.water[k] || pc.water[k + 1]) => pc.gaps.iter().map(|&gap| reach(g, gap, false).unwrap_or(0) as i64).sum(),
                            _ => i64::MAX / 4,
                        })
                        .sum()
                };
                let mut g = bank;
                while climb(g) < need as i64 && g < 1e6 {
                    g *= 1.05;
                }
                floor[i0..=i].iter_mut().for_each(|f| *f = g);
                rows_at.truncate(i0 + 1);
                from.truncate(i0);
                i = i0;
                continue;
            }
        }
        if !best.iter().any(|c| c.is_finite()) {
            // nothing joins them: free
            let m = (0..width).fold(0, |b, j| if row[j] < row[b] { j } else { b });
            best.iter_mut().for_each(|c| *c = row[m]);
            arg.iter_mut().for_each(|a| *a = lo + m as i32);
            held(i + 1, &mut best);
        }
        from.push(arg);
        rows_at.push(best.clone());
        i += 1;
    }
    let row = rows_at.pop().expect("a row at the last point");
    let mut j = (0..width).fold(0, |b, j| if row[j] < row[b] { j } else { b });
    let mut ks = vec![0i32; n];
    for i in (0..n).rev() {
        ks[i] = lo + j as i32;
        if i > 0 {
            j = (from[i - 1][j] - lo) as usize;
        }
    }
    ks
}

/// The least of the straight piece from `a` at level `ka` to `b` at level `kb`
/// over the grades of `ladder` (gentlest first; past its last only where that
/// cannot climb it), each with `ruling(g)` added, as the search's grade is
/// chosen (a railway's, where `ways.rail_bank_price` is on): the grade, and
/// the least sum. The walk stops once `ruling(g)` and the piece pinned at the
/// ladder's last grade reach the least so far, since a steeper grade never
/// costs the piece more. None where the piece is refused or out of reach at every grade.
pub(crate) fn ladder_grade<L: Fine + ?Sized>(fd: &Field, l: &L, a: (f32, f32), ka: i32, b: (f32, f32), kb: i32, ladder: &[f32], ruling: &dyn Fn(f32) -> f32) -> Option<(f32, f32)> {
    let range = fd.levels();
    let range = (range.0.min(ka).min(kb), range.1.max(ka).max(kb));
    let top = *ladder.last()?;
    let at_top = fd.pinned(l, a, ka, b, kb, top, range, f32::INFINITY);
    if !at_top.is_finite() {
        return None;
    }
    let mut best = (f32::INFINITY, top);
    for &g in ladder {
        if ruling(g) + at_top >= best.0 {
            break;
        }
        let c = if g == top { at_top } else { fd.pinned(l, a, ka, b, kb, g, range, f32::INFINITY) } + ruling(g);
        if c < best.0 {
            best = (c, g);
        }
    }
    Some((best.1, best.0))
}

/// The least grade, from `g` up by 5 per cent at a time, at which the
/// straight piece's two ends at levels `ka` and `kb` lie within reach of
/// each other: `g` itself where they do. Where the piece crosses standing
/// water a ferried way's level is free there, so `g` itself; a way never
/// ferried (`round`, `Card::round_water`) climbs over the water's gaps as
/// over the land's, as its search holds its levels to the grade's climb over
/// the straight distance left, so it reads the grade the land on either side needs.
fn least_grade(pc: &Piece, ka: i32, kb: i32, g: f32, round: bool) -> f32 {
    let water = !round && (0..pc.gaps.len()).any(|i| pc.water[i] || pc.water[i + 1]);
    let mut g = g;
    while !water && pc.gaps.iter().map(|&gap| reach(g, gap, false).unwrap_or(0)).sum::<i32>() < (ka - kb).abs() && g < 1e6 {
        g *= 1.05;
    }
    g
}

/// The spots a straight piece from `p` to `q` is read at, as `Piece` reads
/// it (its two ends and equal gaps between, none longer than `half_step`, never
/// fewer than two), and its gap in metres.
pub(crate) fn piece_spots(p: (f32, f32), q: (f32, f32)) -> (Vec<(f32, f32)>, f32) {
    let dist = m::hypotf(q.0 - p.0, q.1 - p.1);
    let n = ((dist * FINE as f32 / half_step() - 1e-3).ceil() as usize).max(2);
    let at = (0..=n)
        .map(|s| {
            let t = s as f32 / n as f32;
            if s == 0 { p } else if s == n { q } else { (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) }
        })
        .collect();
    (at, dist / n as f32 * CELL_M)
}

/// What a straight piece of built way costs to form, its ends free or held,
/// with no box (a railway's route, `rail_course::route_prices`): its samples'
/// ground `ground`, `gaps` metres apart, all over land, carried as the grader
/// carries a piece (`carry`, with rise and fall, a tunnel's ends and the cover
/// term `deep` where the card `bs` prices them). The levels run from the least
/// ground on the piece to the most, none below the sea (as `Field::levels`
/// bounds a box), and take in the held ends' levels. An end held (`ends`)
/// stands at its level; a free end stands at any, its earth charged for its
/// half gap as `carry` charges an end. Each grade of `ladder` (gentlest first,
/// the steepest last) is tried with `ruling(g)` added once, the least sum
/// taken, the walk stopped once `ruling(g)` and the piece at the steepest
/// reach the least so far (a steeper grade never costs the piece more), and
/// each grade's carry bounded by the least so far less its ruling price (its
/// costs only grow along the piece, so the bound drops no level that could
/// better it). Where both ends are held further apart than the steepest
/// grade climbs over the piece, the least grade that climbs it from there up
/// by 5 per cent at a time (`least_grade`), alone. Returns the least sum
/// (hand-months), the grade it was had at, and whether that was past the
/// ladder; None where no level joins the ends.
pub(crate) fn grade_ends(ground: &[f32], gaps: &[f32], deep: Option<&Deep>, bs: BuildStep, ends: [Option<i32>; 2], ladder: &[f32], ruling: &dyn Fn(f32) -> f32) -> Option<(f32, f32, bool)> {
    let n = ground.len();
    if n < 2 || gaps.len() + 1 != n {
        return None;
    }
    let top = *ladder.last()?;
    let water = vec![false; n];
    let sq: Vec<u32> = (0..n as u32).collect();
    let (lo, hi) = ground.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &z| (lo.min(z), hi.max(z)));
    let mut range = ((lo.max(0.0) / RES).floor() as i32, ((hi / RES).ceil() as i32).max((lo.max(0.0) / RES).floor() as i32));
    for &k in ends.iter().flatten() {
        range = (range.0.min(k), range.1.max(k));
    }
    let start = match ends[0] {
        Some(k) => Row::pinned(k),
        None => Row { k0: range.0, c: vec![0.0; (range.1 - range.0 + 1) as usize] },
    };
    let last = ends[1].map(|k| (k, k));
    let mut cr = Carried::default();
    let mut at = |g: f32, bound: f32| -> f32 {
        carry(&mut cr, &start, ground, &water, gaps, &sq, deep, bs, g, range, last, bound, None);
        match ends[1] {
            Some(k) => cr.row.at(k),
            None => cr.row.c.iter().fold(f32::INFINITY, |m, &c| m.min(c)),
        }
    };
    if let (Some(ka), Some(kb)) = (ends[0], ends[1]) {
        let climb = |g: f32| gaps.iter().map(|&gap| reach(g, gap, false).unwrap_or(0)).sum::<i32>();
        if climb(top) < (ka - kb).abs() {
            let mut g = top;
            while climb(g) < (ka - kb).abs() && g < 1e6 {
                g *= 1.05;
            }
            let c = at(g, f32::INFINITY) + ruling(g);
            return c.is_finite().then_some((c, g, true));
        }
    }
    // the steepest first, bounded by a formation that follows the ground as near as the grade
    // lets it (`follow`), a little raised; where the bound leaves no level, again without it
    let guess = follow(ground, gaps, deep, &bs, top, range, ends);
    let mut at_top = at(top, guess * (1.0 + 1e-3) + 1e-3);
    if !at_top.is_finite() && guess.is_finite() {
        at_top = at(top, f32::INFINITY);
    }
    if !at_top.is_finite() {
        return None;
    }
    let mut best = (at_top + ruling(top), top);
    // (where the grade has no price, the steepest: a steeper grade never costs the piece more)
    if ruling(top) > 0.0 {
        for &g in ladder {
            if g >= top {
                break;
            }
            let r = ruling(g);
            if r + at_top >= best.0 {
                break;
            }
            let c = at(g, best.0 - r) + r;
            if c < best.0 {
                best = (c, g);
            }
        }
    }
    Some((best.0, best.1, false))
}

/// What one formation of a straight piece costs as `carry` sums it: from
/// its first end (held, or the ground's level) each sample's level the
/// ground's, or as near it as grade `g` reaches from the one before while the
/// held last end stays in reach, within `range`. An upper bound on the least
/// that `carry` finds (`grade_ends`); infinite where it cannot reach the held end.
fn follow(ground: &[f32], gaps: &[f32], deep: Option<&Deep>, bs: &BuildStep, g: f32, range: (i32, i32), ends: [Option<i32>; 2]) -> f32 {
    let n = ground.len();
    let kof = |z: f32| ((z / RES).round() as i32).clamp(range.0, range.1);
    let reaches: Vec<i32> = gaps.iter().map(|&gap| reach(g, gap, false).unwrap_or(0)).collect();
    let mut left: i32 = reaches.iter().sum();
    let mut k = ends[0].unwrap_or_else(|| kof(ground[0]));
    let mut ks = Vec::with_capacity(n);
    for i in 0..n {
        if i > 0 {
            let r = reaches[i - 1];
            left -= r;
            let (mut lo, mut hi) = (k - r, k + r);
            if let Some(kb) = ends[1] {
                (lo, hi) = (lo.max(kb - left), hi.min(kb + left));
            }
            (lo, hi) = (lo.max(range.0), hi.min(range.1));
            if lo > hi {
                return f32::INFINITY;
            }
            k = if i + 1 == n && ends[1].is_some() { ends[1].unwrap() } else { kof(ground[i]).clamp(lo, hi) };
        }
        ks.push(k);
    }
    if ends[1].is_some_and(|kb| kb != k) {
        return f32::INFINITY;
    }
    let weight = |i: usize| 0.5 * (if i > 0 { gaps[i - 1] } else { 0.0 } + if i + 1 < n { gaps[i] } else { 0.0 });
    let tunnel = |i: usize| bs.class(ground[i] - ks[i] as f32 * RES) == Leave::Tunnel;
    let mut cost = 0.0f32;
    for i in 0..n {
        cost += priced_at(bs, deep, i as u32, ground[i], ks[i], weight(i));
        if i > 0 {
            cost += rise_cost(bs, gaps[i - 1], ks[i] - ks[i - 1]);
            if bs.end > 0.0 && tunnel(i) != tunnel(i - 1) {
                cost += bs.end;
            }
        }
    }
    cost
}

/// A step of the builder's search from a square to another (`Piece`, read
/// at its two ends and its middle).
#[derive(Clone, Copy, Debug)]
struct Step {
    to: u32,
    price: f32,
    ground: [f32; 3],
    water: [bool; 3],
    gaps: [f32; 2],
    /// the squares of the box its three samples lie in (the cover term reads them)
    sq: [u32; 3],
}

/// One square of the builder's search: its row of least costs by level, for
/// each level the square and level it was reached from, and whether it has
/// bettered since it was last carried on.
#[derive(Clone, Default)]
struct Held {
    row: Row,
    from: Vec<(u32, i32)>,
    open: Vec<bool>,
}

/// The builder's search and its taut pull, in a box laid (`Field::of`),
/// on the ground `land`. Over every square of the box it keeps a row of the
/// least cost to reach the square's middle by the formation's level there,
/// from `a` at the ground's level (its own square's middle and its sixteen
/// neighbours' reached by a straight piece). The levels are carried on in the
/// order of their cost and what no way on from them can undercut (the
/// length's price of the straight distance left to `b`, and the earth of
/// their own sample for the least half gap on the way on): the square of the
/// least is taken, and all its bettered levels are carried together to its
/// sixteen neighbours (`carry`); `b` is reached, at the
/// ground's level, by a straight piece from its own square's middle and its
/// neighbours'. No level is carried straight back over the step it came by
/// (a way that turned on itself would lose height for its length alone);
/// with a least radius (`Card::radius`, a railway's), the search's state is
/// a square and the step it was reached by, and no step turns from that
/// heading more sharply than the radius allows.
/// Bound by the straight line from `a` to `b`, or `known` (the bill of a
/// course known already) where less: a level whose cost and the price of
/// the distance left reach the bound is dropped, and so is one further from
/// `b`'s than the grade can climb over the distance left; where no way over
/// the squares comes under it, the straight line is handed back. Where neither the straight line nor any way over the squares climbs
/// from `a` to `b` at the ruling grade, the search runs again at the least
/// grade that lets the straight line climb it. Then pulled taut and its
/// corners dropped, each straight piece priced as the search priced its
/// steps (`Field::pinned`): its sum is the sum of the course's pieces at the
/// levels the search carried.
///
/// The search is the time of a run, and most of it goes on levels whose cost
/// stays under a loose bound (the straight line's) until the end is reached.
/// So a quick search runs first, each square's levels held within what the
/// ruling grade climbs over the shortest half step of its ground
/// (`Quick::Near`), and the cost of the way it finds is the full search's
/// bound, a little raised. A trunk road's link sought before is first sought
/// over the squares of the way found then alone (`Quick::Along`, all levels),
/// and the near search runs only where that finds none. The full search then takes only levels
/// that could undercut it. A bound that no way over the squares undercuts
/// would cut the way the full search finds, so where none comes under it the
/// full search runs again without it. Either way it finds the course it
/// would have found without the guess: the levels the bound drops are those
/// that cost more than the course it finds.
///
/// Three more things spare the search work that could not change the way it
/// finds. A step is not carried to the levels its square holds already for
/// no more than the least the step could bring there. Where the bound is
/// infinite (the straight line cannot climb), the search first asks whether
/// any way climbs at all (`climbs`), and goes straight to the steeper grade
/// where none does. And at the steeper grade the quick searches guess again.
///
/// A card with a corridor (a railway's, `Card::corridor`) is searched in full
/// over the corridor's squares alone, with no guess (`Quick::Within`); and a
/// way whose two ends are held (`Field::ends`, a railway's points) starts and
/// ends at those levels, not the ground's.
fn walk_built<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), known: f32) -> Sought {
    let bs = *fd.card.build.as_ref().expect("a built way's box");
    if fd.card.plain {
        return search_built(fd, land, a, b, known, f32::INFINITY, Quick::Full, bs.g);
    }
    if fd.card.corridor.is_some() {
        // a way kept to a corridor along the straight line (a railway's): searched in full
        // over its squares alone, with no guess
        let on = fd.within(a, b);
        return search_built(fd, land, a, b, known, f32::INFINITY, Quick::Within(&on), bs.g);
    }
    let (guess, states) = quick_guess(fd, land, a, b, known, bs.g, true);
    let mut got = search_built(fd, land, a, b, known, guess, Quick::Full, bs.g);
    got.states += states;
    got
}

/// The quick searches' guess at the bound of the full search at grade `g`
/// (`walk_built`), a little raised, and the levels they carried: a trunk
/// road's link sought before is first sought over the squares of the way
/// found then (`Quick::Along`), and where that finds none, each square's
/// levels near its ground (`Quick::Near`), and with `wider`, where that finds
/// none, within four and then sixteen times as near. Infinite where none finds
/// a way.
fn quick_guess<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), known: f32, g: f32, wider: bool) -> (f32, u64) {
    let mut quick = Sought::default();
    if !fd.along.is_empty() {
        // a trunk road's link sought before: first over the squares of the way found then
        let mut on = vec![false; fd.nx * fd.ny];
        for &(x, y) in &fd.along {
            let (i, j) = (x - fd.x0, y - fd.y0);
            if i >= 0 && j >= 0 && (i as usize) < fd.nx && (j as usize) < fd.ny {
                on[j as usize * fd.nx + i as usize] = true;
            }
        }
        quick = search_built(fd, land, a, b, known, f32::INFINITY, Quick::Along(&on), g);
    }
    if !quick.found {
        let near = reach(g, 0.5 * CELL_M / FINE as f32, false).unwrap_or(0);
        let states = quick.states;
        quick = search_built(fd, land, a, b, known, f32::INFINITY, Quick::Near(near), g);
        quick.states += states;
    }
    // where none is found that near, at the ruling grade (`wider`), each square's levels within
    // four times as many, and then sixteen times: a way across ground too steep for a formation
    // near it (a coast's cliff, a valley's side) is found there with some thousands of levels
    // carried, and bounds the full search, which with no bound read every level of the box (3.1
    // million levels, 1.6 s of one year's end on settled area 17 in 1848). Not at a steeper
    // grade: there the straight line bounds the search already, and the wider searches found
    // nothing under it on the runs measured (docs/rules/courses.md, "the year's end's spikes")
    for wide in [4, 16] {
        if quick.found || !wider {
            break;
        }
        let near = reach(g, 0.5 * CELL_M / FINE as f32, false).unwrap_or(0).max(1) * wide;
        let states = quick.states;
        quick = search_built(fd, land, a, b, known, f32::INFINITY, Quick::Near(near), g);
        quick.states += states;
    }
    let guess = if quick.found && quick.sum.is_finite() { quick.sum * (1.0 + 1e-4) + 1e-3 } else { f32::INFINITY };
    (guess, quick.states)
}

/// How much of the box the builder's search reads: all of it, or (a quick
/// search, for a guess) each square's levels within so many of its ground's,
/// or only the squares marked.
#[derive(Clone, Copy)]
enum Quick<'a> {
    Full,
    Near(i32),
    Along(&'a [bool]),
    /// The full search, over the squares marked alone (`Card::corridor`).
    Within(&'a [bool]),
}

/// The builder's search (`walk_built`), bound by `guess` where it is the
/// least of the bounds; a quick one (`Quick::Near`, `Quick::Along`) hands back
/// only the cost of the way over the squares it found (`sum`, not found where
/// it found none).
#[allow(clippy::too_many_arguments)]
fn search_built<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), known: f32, guess: f32, quick: Quick, g0: f32) -> Sought {
    let bs = *fd.card.build.as_ref().expect("a built way's box");
    let none = |found: bool| Sought { found, sum: f32::NAN, g: bs.g, ..Sought::default() };
    let (Some(sa), Some(sb)) = (fd.square(a), fd.square(b)) else { return none(true) };
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let n = nx * ny;
    let cw = &fd.carter;
    let hx = 2 * nx + 1;
    let kof = |p: (f32, f32)| (fd.ground_at(land, p.0, p.1) / RES).round() as i32;
    let (ka, kb) = fd.ends.map_or((kof(a), kof(b)), |e| (e[0], e[1]));
    let range = fd.levels();
    let range = (range.0.min(ka).min(kb), range.1.max(ka).max(kb));
    // (a way that is never ferried, `Card::round_water`, reads no water: not even its own two
    // squares', where a point stands in a lake only when no dry spot of its cell was fit)
    let water = !fd.card.round_water && cw.open.iter().any(|&r| fd.water(r));
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let to_b = |i: usize| {
        let p = mid(i);
        m::hypotf(b.0 - p.0, b.1 - p.1)
    };
    let near = |s: usize, i: usize| {
        let (dx, dy) = ((i % nx) as isize - (s % nx) as isize, (i / nx) as isize - (s / nx) as isize);
        (dx == 0 && dy == 0) || STEPS.contains(&(dx, dy))
    };
    let Some(straight) = fd.piece(land, a, b) else { return none(true) };
    // With a least radius, the search's state is a square and the step it was reached by (its
    // heading: one of the sixteen, or the piece from `a`), `nh` of them a square; with none,
    // the square alone. State s is square s / nh, reached by step s % nh (`nh - 1`: from `a`).
    let radius = fd.card.radius;
    let nh = if radius.is_some() { STEPS.len() + 1 } else { 1 };
    // the point state s's levels came from: the middle of the square its step left, or `a`
    let came_by = |s: usize| {
        let (u, d) = (s / nh, s % nh);
        let p = mid(u);
        if d == STEPS.len() { a } else { (p.0 - STEPS[d].0 as f32 / f, p.1 - STEPS[d].1 as f32 / f) }
    };
    // whether a level that reached square u's middle from `o` may go on from it to `to`: the
    // turn between the two no sharper than a curve of the card's least radius turns over the
    // distance between their middles (every turn, with no radius: the search then refuses the
    // step straight back apart); a piece shorter than a quarter square (`a` or `b` by its
    // square's middle) has no direction.
    let turns = |o: (f32, f32), u: usize, to: (f32, f32)| -> bool {
        let Some(r) = radius else { return true };
        let p = mid(u);
        let (ix, iy, ox, oy) = (p.0 - o.0, p.1 - o.1, to.0 - p.0, to.1 - p.1);
        let (li, lo) = (m::hypotf(ix, iy) * CELL_M, m::hypotf(ox, oy) * CELL_M);
        let short = 0.25 * CELL_M / f;
        if li < short || lo < short {
            return true;
        }
        let turn = m::atan2f(ix * oy - iy * ox, ix * ox + iy * oy).abs();
        turn <= 0.5 * (li + lo) / r
    };
    let mut refused = 0u64;
    let mut cr = Carried::default();
    let mut g = g0;
    let mut steep = false;
    let mut states = 0u64;
    // the way over the squares, (square, level), from the first after `a` to the last before `b`
    let path: Vec<(usize, i32)>;
    let mut guess = guess;
    // each square's sixteen steps as `Piece` reads them, the first time it is carried from
    let mut steps: Vec<Option<Box<[Option<Step>; 16]>>> = vec![None; n];
    loop {
        carry(&mut cr, &Row::pinned(ka), &straight.ground, &straight.water, &straight.gaps, &straight.sq, fd.deep.as_ref(), bs, g, range, Some((kb, kb)), f32::INFINITY, None);
        let open = (cr.row.at(kb) + straight.price).min(known);
        // the guess binds only where it is the least of the bounds
        let guessed = guess < open;
        let mut bound = open.min(guess);
        let ends: Vec<(usize, Piece)> = if sa == sb { Vec::new() } else { (0..n).filter(|&u| near(sb, u)).filter_map(|u| fd.piece(land, mid(u), b).filter(|pc| pc.price.is_finite()).map(|pc| (u, pc))).collect() };
        // what no way on from square i at level k can undercut: the length's price of the
        // straight distance left, and the earth of its own sample for the least of the
        // half gaps a way on from it pays there (a quarter of a step's length, or the
        // piece to `b`'s first half gap)
        let mut half = vec![0.25 * CELL_M / f; n];
        for (u, pc) in &ends {
            half[*u] = half[*u].min(0.5 * pc.gaps[0]);
        }
        // by square: the length's price of the straight distance to `b`, the ground at its
        // middle (none over standing water), and the levels it lies within climbing reach of `b`'s
        let floors: Vec<f32> = (0..n).map(|i| bs.lp * to_b(i)).collect();
        let zs: Vec<Option<f32>> = (0..n).map(|i| (!fd.water(cw.open[i])).then(|| cw.h2[(2 * (i / nx) + 1) * hx + 2 * (i % nx) + 1])).collect();
        let lefts: Vec<i32> = (0..n).map(|i| if water { i32::MAX / 4 } else { (g * to_b(i) * CELL_M / RES + 1e-3).floor() as i32 }).collect();
        // with nothing to bound it the search would read every level of the box: first
        // asked whether any way climbs from `a` to `b` at all
        let dead = !fd.card.plain && !bound.is_finite() && !climbs(fd, land, &mut steps, a, ka, sa, &ends, kb, range, g, &lefts);
        let floor = |i: usize| floors[i];
        let est = |i: usize, k: i32| match zs[i] {
            Some(z) => floors[i] + bs.earth(z - k as f32 * RES, half[i]),
            None => floors[i],
        };
        let within = |i: usize, k: i32| (k - kb).abs() <= lefts[i];
        // the levels square i may hold under `bound`, reached by a piece whose own cost and
        // the least of the row it was carried from come to `spent` and whose last half gap
        // is `w`: those whose own sample's earth, for that half gap and the least on the way
        // on, leaves the cost and the length's price of the straight distance to `b` under
        // it, and within the grade's climb of `b`'s; None where none may
        let band = |i: usize, bound: f32, spent: f32, w: f32| -> Option<(i32, i32)> {
            let room = bound - spent - floor(i);
            if !(room > 0.0) {
                return None;
            }
            let (mut lo, mut hi) = (range.0.max(kb - lefts[i]), range.1.min(kb + lefts[i]));
            if let Some(z) = zs[i] {
                // the depth d at which its earth takes up the room
                let x = room / (EARTH * (half[i] + w));
                let d = (-bs.b + (bs.b * bs.b + 4.0 * SIDE * x).sqrt()) / (2.0 * SIDE);
                // (or deeper in a tunnel, or higher on a viaduct, where those fit the room;
                // a road's is its earth's alone)
                let (deep, high) = bs.reach_in(room, half[i] + w, d);
                if deep.is_finite() {
                    lo = lo.max(((z - deep) / RES).floor() as i32);
                }
                if high.is_finite() {
                    hi = hi.min(((z + high) / RES).ceil() as i32);
                }
                if let Quick::Near(dz) = quick {
                    let k = (z / RES).round() as i32;
                    (lo, hi) = (lo.max(k - dz), hi.min(k + dz));
                }
            }
            (lo <= hi).then_some((lo, hi))
        };
        let mut held: Vec<Held> = vec![Held::default(); n * nh];
        let mut due = vec![f32::INFINITY; n * nh];
        let mut heap = std::collections::BinaryHeap::new();
        let mut goal: Option<(usize, i32)> = None;
        // betters state s's row (of square v) by the carried row `cr` (each level's cost before
        // the piece's length's price `price`), reached from state `u`
        #[allow(clippy::too_many_arguments)]
        let better = |v: usize, s: usize, cr: &Carried, price: f32, u: u32, bound: f32, held: &mut [Held], due: &mut [f32], heap: &mut std::collections::BinaryHeap<Reach>| {
            let got = &cr.row;
            if got.c.is_empty() {
                return;
            }
            let h = &mut held[s];
            let (glo, ghi) = (got.k0, got.k0 + got.c.len() as i32);
            if h.row.c.is_empty() {
                h.row.k0 = glo;
            }
            let (lo, hi) = (h.row.k0.min(glo), (h.row.k0 + h.row.c.len() as i32).max(ghi));
            if lo < h.row.k0 {
                let extra = (h.row.k0 - lo) as usize;
                h.row.c.splice(0..0, std::iter::repeat_n(f32::INFINITY, extra));
                h.from.splice(0..0, std::iter::repeat_n((u32::MAX, 0), extra));
                h.open.splice(0..0, std::iter::repeat_n(false, extra));
                h.row.k0 = lo;
            }
            let len = (hi - lo) as usize;
            h.row.c.resize(len, f32::INFINITY);
            h.from.resize(len, (u32::MAX, 0));
            h.open.resize(len, false);
            let mut least = f32::INFINITY;
            for (j, &c) in got.c.iter().enumerate() {
                let k = glo + j as i32;
                let c = c + price;
                let e = c + est(v, k);
                if !(e < bound) || !within(v, k) {
                    continue;
                }
                let i = (k - h.row.k0) as usize;
                if c < h.row.c[i] {
                    h.row.c[i] = c;
                    h.from[i] = (u, cr.orig[j]);
                    h.open[i] = true;
                    least = least.min(e);
                }
            }
            if least < due[s] {
                due[s] = least;
                heap.push(Reach(least, s as u32));
            }
        };
        if sa != sb && !dead {
            for v in 0..n {
                if !near(sa, v) || matches!(quick, Quick::Along(on) | Quick::Within(on) if !on[v]) {
                    continue;
                }
                if let Some(pc) = fd.piece(land, a, mid(v)).filter(|pc| pc.price.is_finite()) {
                    let Some(band) = band(v, bound, pc.price, 0.5 * pc.gaps[pc.gaps.len() - 1]) else { continue };
                    carry(&mut cr, &Row::pinned(ka), &pc.ground, &pc.water, &pc.gaps, &pc.sq, fd.deep.as_ref(), bs, g, range, Some(band), bound - floor(v) - pc.price, None);
                    better(v, v * nh + nh - 1, &cr, pc.price, u32::MAX, bound, &mut held, &mut due, &mut heap);
                }
            }
        }
        let (mut sub, mut back, mut came, mut take, mut turned) = (Row::default(), Row::default(), Vec::new(), Vec::new(), Vec::new());
        let mut shared = Shared::default();
        while let Some(Reach(least, s)) = heap.pop() {
            if least >= bound {
                break;
            }
            let s = s as usize;
            if least != due[s] {
                continue;
            }
            // its bettered levels are carried on together, but those the bound has passed
            due[s] = f32::INFINITY;
            let u = s / nh;
            let h = &mut held[s];
            take.clear();
            take.extend((0..h.row.c.len()).map(|i| h.open[i] && h.row.c[i] + est(u, h.row.k0 + i as i32) < bound));
            h.open.iter_mut().for_each(|o| *o = false);
            let (Some(lo), Some(hi)) = (take.iter().position(|&t| t), take.iter().rposition(|&t| t)) else { continue };
            sub.k0 = h.row.k0 + lo as i32;
            sub.c.clear();
            came.clear();
            // the squares the levels taken came from (a level not taken is infinite in `sub` already)
            turned.clear();
            let mut low = f32::INFINITY;
            for i in lo..=hi {
                sub.c.push(if take[i] { h.row.c[i] } else { f32::INFINITY });
                came.push(h.from[i].0);
                if take[i] {
                    low = low.min(h.row.c[i]);
                    states += 1;
                    if turned.last() != Some(&h.from[i].0) && !turned.contains(&h.from[i].0) {
                        turned.push(h.from[i].0);
                    }
                }
            }
            shared.used = 0;
            let mine = steps[u].get_or_insert_with(|| steps_from(fd, u));
            for (d, st) in mine.iter().enumerate().filter_map(|(d, st)| st.as_ref().map(|st| (d, st))) {
                let v = st.to as usize;
                if matches!(quick, Quick::Along(on) | Quick::Within(on) if !on[v]) {
                    continue;
                }
                // with a least radius, a step that turns from the state's heading more sharply
                // than it allows is not taken
                if radius.is_some() && !turns(came_by(s), u, mid(v)) {
                    refused += 1;
                    continue;
                }
                let sv = if radius.is_some() { v * nh + d } else { v };
                let Some(band) = band(v, bound, low + st.price, 0.5 * st.gaps[1]) else { continue };
                let band = if fd.card.plain {
                    band
                } else {
                    // the levels at either end of the band that square v holds already for no
                    // more than the least the step can bring there (the least of the row
                    // carried, the earth of v's own sample and the step's price, summed as the
                    // step sums them) are left out: the step cannot better them
                    let h = &held[sv].row;
                    let least = |k: i32| (low + if st.water[2] { 0.0 } else { bs.earth(st.ground[2] - k as f32 * RES, 0.5 * st.gaps[1]) }) + st.price;
                    let (mut lo, mut hi) = band;
                    while lo <= hi && h.at(lo) <= least(lo) {
                        lo += 1;
                    }
                    while lo <= hi && h.at(hi) <= least(hi) {
                        hi -= 1;
                    }
                    if lo > hi {
                        continue;
                    }
                    (lo, hi)
                };
                // with no radius, no level turns straight back over the step it came by
                let row = if radius.is_some() {
                    &sub
                } else if turned.contains(&st.to) {
                    back.k0 = sub.k0;
                    back.c.clear();
                    back.c.extend(sub.c.iter().zip(&came).map(|(&c, &from)| if from == st.to { f32::INFINITY } else { c }));
                    &back
                } else {
                    &sub
                };
                if fd.card.plain {
                    carry(&mut cr, row, &st.ground, &st.water, &st.gaps, &st.sq, fd.deep.as_ref(), bs, g, range, Some(band), bound - floor(v) - st.price, None);
                } else {
                    let sh = if std::ptr::eq(row, &sub) { Some(&mut shared) } else { None };
                    carry_step(&mut cr, row, st, fd.deep.as_ref(), bs, g, range, band, bound - floor(v) - st.price, sh);
                }
                better(v, sv, &cr, st.price, s as u32, bound, &mut held, &mut due, &mut heap);
            }
            if let Some((_, pc)) = ends.iter().find(|(e, _)| *e == u) {
                // the piece into `b` turns no more sharply than the least radius allows either
                if radius.is_some() && !turns(came_by(s), u, b) {
                    refused += 1;
                    continue;
                }
                carry(&mut cr, &sub, &pc.ground, &pc.water, &pc.gaps, &pc.sq, fd.deep.as_ref(), bs, g, range, Some((kb, kb)), bound - pc.price, None);
                let c = cr.row.at(kb) + pc.price;
                if c < bound {
                    bound = c;
                    goal = Some((s, cr.orig[(kb - cr.row.k0) as usize]));
                }
            }
        }
        if let Some((mut u, mut k)) = goal {
            let mut back = Vec::new();
            loop {
                back.push((u / nh, k));
                let (pu, pk) = held[u].from[(k - held[u].row.k0) as usize];
                if pu == u32::MAX {
                    break;
                }
                (u, k) = (pu as usize, pk);
            }
            back.reverse();
            if !matches!(quick, Quick::Full | Quick::Within(_)) {
                // a quick search: only the cost of the way it found
                return Sought { found: true, sum: bound, g, states, ..Sought::default() };
            }
            path = back;
            break;
        }
        if !matches!(quick, Quick::Full | Quick::Within(_)) {
            return Sought { states, refused, ..none(false) };
        }
        if guessed {
            // no way over the squares came under the guess: searched again as without it
            guess = f32::INFINITY;
            continue;
        }
        if bound.is_finite() {
            // no way over the squares costs less than the straight line
            path = Vec::new();
            break;
        }
        let steeper = least_grade(&straight, ka, kb, g, fd.card.round_water);
        if steeper <= g {
            return Sought { states, refused, ..none(false) };
        }
        g = steeper;
        steep = true;
        if !fd.card.plain && !matches!(quick, Quick::Within(_)) {
            // the quick searches' guess at the steeper grade
            let (gs, more) = quick_guess(fd, land, a, b, known, g, false);
            guess = gs;
            states += more;
        }
    }
    Sought { refused, ..pull(fd, land, a, b, &path, g, steep, states) }
}

/// The way over the squares the builder's search found (`search_built`), at
/// the levels it carried and the grade `g`, pulled taut and its corners
/// dropped: the course, its levels and its sum.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pull<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32), path: &[(usize, i32)], g: f32, steep: bool, states: u64) -> Sought {
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let kof = |p: (f32, f32)| (fd.ground_at(land, p.0, p.1) / RES).round() as i32;
    let (ka, kb) = fd.ends.map_or((kof(a), kof(b)), |e| (e[0], e[1]));
    let range = fd.levels();
    let range = (range.0.min(ka).min(kb), range.1.max(ka).max(kb));
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let edge = path.iter().any(|&(i, _)| i % nx == 0 || i % nx == nx - 1 || i / nx == 0 || i / nx == ny - 1);
    let squares = path.iter().map(|&(i, _)| (fd.x0 + (i % nx) as isize, fd.y0 + (i / nx) as isize)).collect();
    let mut pts: Vec<(f32, f32)> = vec![a];
    let mut ks = vec![ka];
    for &(i, k) in path {
        pts.push(mid(i));
        ks.push(k);
    }
    pts.push(b);
    ks.push(kb);
    let last = pts.len() - 1;
    let line = |i: usize, j: usize, bound: f32| fd.pinned(land, pts[i], ks[i], pts[j], ks[j], g, range, bound);
    // the sum along the way, piece by piece
    let mut cum = vec![0.0f32; pts.len()];
    for i in 1..=last {
        cum[i] = cum[i - 1] + line(i - 1, i, f32::INFINITY);
    }
    // pulled taut: from each point on, straight to the furthest point that the straight
    // piece reaches for no more than the way over the squares costs between them
    let mut taut = vec![0usize];
    let mut i = 0;
    while i < last {
        let mut j = last;
        while j > i + 1 {
            let allowed = cum[j] - cum[i] + 1e-4 + 1e-6 * cum[j];
            if line(i, j, allowed) <= allowed {
                break;
            }
            j -= 1;
        }
        taut.push(j);
        i = j;
    }
    // the true line: each corner dropped where the straight piece past it costs less than the two through it
    let pinned = |p: ((f32, f32), i32), q: ((f32, f32), i32)| {
        let c = fd.pinned(land, p.0, p.1, q.0, q.1, g, range, f32::INFINITY);
        c.is_finite().then_some(c)
    };
    let mut kept: Vec<((f32, f32), i32)> = taut.iter().map(|&i| (pts[i], ks[i])).collect();
    let dropped = drop_corners(&mut kept, pinned);
    let sum = kept.windows(2).map(|w| pinned(w[0], w[1]).unwrap_or(f32::INFINITY)).sum();
    let path = path.iter().map(|&(i, k)| (i as u32, k)).collect();
    Sought { mid: kept[1..kept.len() - 1].iter().map(|x| x.0).collect(), ks: kept.iter().map(|x| x.1).collect(), dropped, edge, found: true, sum, g, steep, states, squares, path, refused: 0 }
}

/// A square's sixteen steps of the builder's search, as `Field::step` reads
/// them on the lattice of half squares (None off the box or refused).
fn steps_from(fd: &Field, u: usize) -> Box<[Option<Step>; 16]> {
    let (nx, ny) = (fd.nx, fd.ny);
    let f = FINE as f32;
    let hx = 2 * nx + 1;
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let (ux, uy) = ((u % nx) as isize, (u / nx) as isize);
    let p = mid(u);
    Box::new(std::array::from_fn(|d| {
        let (sx, sy) = STEPS[d];
        let (vx, vy) = (ux + sx, uy + sy);
        if vx < 0 || vy < 0 || vx >= nx as isize || vy >= ny as isize {
            return None;
        }
        let v = vy as usize * nx + vx as usize;
        // a step is read at its two ends and its middle, on the lattice of half squares
        let at = |i: isize, j: isize| fd.carter.h2[j as usize * hx + i as usize];
        let hs = [at(2 * ux + 1, 2 * uy + 1), at(2 * ux + 1 + sx, 2 * uy + 1 + sy), at(2 * vx + 1, 2 * vy + 1)];
        fd.step(p, mid(v), v as u32, hs)
    }))
}

/// Ors into `dst` the bits of `src` moved `s` places up (towards higher
/// levels), or down where `up` is false; the two of one length.
fn shift_or(dst: &mut [u64], src: &[u64], s: usize, up: bool) {
    let (ws, bs) = (s / 64, s % 64);
    let w = src.len();
    for i in 0..w {
        let v = if up {
            let lo = if i >= ws { src[i - ws] << bs } else { 0 };
            let hi = if bs > 0 && i > ws { src[i - ws - 1] >> (64 - bs) } else { 0 };
            lo | hi
        } else {
            let lo = if i + ws < w { src[i + ws] >> bs } else { 0 };
            let hi = if bs > 0 && i + ws + 1 < w { src[i + ws + 1] << (64 - bs) } else { 0 };
            lo | hi
        };
        dst[i] |= v;
    }
}

/// The levels within `r` of any level set in `src`, into `out` (of the same
/// words), by doubling: up by 0 to r, then down by 0 to r.
fn widen(src: &[u64], r: usize, out: &mut Vec<u64>, tmp: &mut Vec<u64>) {
    out.clear();
    out.extend_from_slice(src);
    for up in [true, false] {
        let mut k = 1;
        while 2 * k <= r + 1 {
            tmp.clear();
            tmp.extend_from_slice(out);
            shift_or(out, tmp, k, up);
            k *= 2;
        }
        if r + 1 > k {
            tmp.clear();
            tmp.extend_from_slice(out);
            shift_or(out, tmp, r + 1 - k, up);
        }
    }
}

/// Whether any way over the squares could climb from `a` at level `ka` to
/// `b` at level `kb` at grade `g`, its levels within `range`: the levels
/// from which `b` can be reached are spread back from `b` over the steps, a
/// level reaching another over a step where they lie within the two gaps'
/// reach of each other (the middle's level free within `range`), each square
/// holding only the levels the search lets it hold (within `range` and the
/// grade's climb of `b`'s over the straight distance left, `lefts`), and the
/// pieces from `a` asked whether they reach any of them. It reads no cost and
/// lets more ways through than the search does, so where it says no, no way
/// the search can take climbs.
#[allow(clippy::too_many_arguments)]
fn climbs<L: Fine + ?Sized>(fd: &Field, land: &L, steps: &mut [Option<Box<[Option<Step>; 16]>>], a: (f32, f32), ka: i32, sa: usize, ends: &[(usize, Piece)], kb: i32, range: (i32, i32), g: f32, lefts: &[i32]) -> bool {
    let bs = *fd.card.build.as_ref().expect("a built way's box");
    let (nx, n) = (fd.nx, fd.nx * fd.ny);
    let f = FINE as f32;
    let mid = |i: usize| (((fd.x0 + (i % nx) as isize) as f32 + 0.5) / f, ((fd.y0 + (i / nx) as isize) as f32 + 0.5) / f);
    let nl = (range.1 - range.0 + 1).max(0) as usize;
    let words = nl.div_ceil(64);
    if words == 0 {
        return true;
    }
    // the levels square v may hold: within `range`, and within the grade's climb of `b`'s
    // over the straight distance left (`lefts`), as the search holds them
    let allowed = |v: usize, k: i32| k >= range.0.max(kb - lefts[v]) && k <= range.1.min(kb + lefts[v]);
    let mut cr = Carried::default();
    // the levels the pieces from `a` reach at its own square's middle and its sixteen
    // neighbours'; none, and no way climbs
    let (ax, ay) = ((sa % nx) as isize, (sa / nx) as isize);
    let mut start: Vec<(usize, usize)> = Vec::new();
    for v in 0..n {
        let (dx, dy) = ((v % nx) as isize - ax, (v / nx) as isize - ay);
        if !((dx == 0 && dy == 0) || STEPS.contains(&(dx, dy))) {
            continue;
        }
        let Some(pc) = fd.piece(land, a, mid(v)).filter(|pc| pc.price.is_finite()) else { continue };
        carry(&mut cr, &Row::pinned(ka), &pc.ground, &pc.water, &pc.gaps, &pc.sq, None, bs, g, range, None, f32::INFINITY, None);
        for (j, &c) in cr.row.c.iter().enumerate() {
            let k = cr.row.k0 + j as i32;
            if c.is_finite() && allowed(v, k) {
                start.push((v, (k - range.0) as usize));
            }
        }
    }
    if start.is_empty() || ends.is_empty() {
        return false;
    }
    let mut set = vec![0u64; n * words];
    let mut queued = vec![false; n];
    let mut queue = std::collections::VecDeque::new();
    let put = |set: &mut [u64], v: usize, k: i32| {
        let i = (k - range.0) as usize;
        set[v * words + i / 64] |= 1 << (i % 64);
    };
    for (u, pc) in ends {
        let (rg, rw, rgap): (Vec<f32>, Vec<bool>, Vec<f32>) = (pc.ground.iter().rev().copied().collect(), pc.water.iter().rev().copied().collect(), pc.gaps.iter().rev().copied().collect());
        carry(&mut cr, &Row::pinned(kb), &rg, &rw, &rgap, &[], None, bs, g, range, None, f32::INFINITY, None);
        for (j, &c) in cr.row.c.iter().enumerate() {
            let k = cr.row.k0 + j as i32;
            if c.is_finite() && allowed(*u, k) {
                put(&mut set, *u, k);
            }
        }
        if !queued[*u] {
            queued[*u] = true;
            queue.push_back(*u);
        }
    }
    let (mut out, mut tmp) = (Vec::new(), Vec::new());
    while let Some(w) = queue.pop_front() {
        queued[w] = false;
        let here: Vec<u64> = set[w * words..(w + 1) * words].to_vec();
        let mine = steps[w].get_or_insert_with(|| steps_from(fd, w));
        for st in mine.iter().flatten() {
            let v = st.to as usize;
            let r0 = reach(g, st.gaps[0], st.water[0] || st.water[1]);
            let r1 = reach(g, st.gaps[1], st.water[1] || st.water[2]);
            match (r0, r1) {
                (Some(r0), Some(r1)) => widen(&here, (r0 + r1).max(0) as usize, &mut out, &mut tmp),
                _ => {
                    out.clear();
                    out.resize(words, if here.iter().any(|&x| x != 0) { u64::MAX } else { 0 });
                }
            }
            // only the levels v may hold
            let (lo, hi) = (range.0.max(kb - lefts[v]) - range.0, range.1.min(kb + lefts[v]) - range.0);
            if lo > hi {
                continue;
            }
            for (wi, x) in out.iter_mut().enumerate() {
                let (b0, b1) = (64 * wi as i32, 64 * wi as i32 + 63);
                if b1 < lo || b0 > hi {
                    *x = 0;
                    continue;
                }
                if lo > b0 {
                    *x &= u64::MAX << (lo - b0);
                }
                if hi < b1 {
                    *x &= u64::MAX >> (b1 - hi);
                }
            }
            let dst = &mut set[v * words..(v + 1) * words];
            let mut grew = false;
            for (d, &o) in dst.iter_mut().zip(&out) {
                if o & !*d != 0 {
                    *d |= o;
                    grew = true;
                }
            }
            if grew && !queued[v] {
                queued[v] = true;
                queue.push_back(v);
            }
        }
    }
    start.iter().any(|&(v, i)| set[v * words + i / 64] & (1 << (i % 64)) != 0)
}

/// The search and the taut pull of `seek`, in a box laid (`Field::of`),
/// on the ground `land`.
fn walk<L: Fine + ?Sized>(fd: &Field, land: &L, a: (f32, f32), b: (f32, f32)) -> Sought {
    let none = |found: bool| Sought { found, sum: f32::NAN, ..Sought::default() };
    let (Some(start), Some(goal)) = (fd.square(a), fd.square(b)) else { return none(true) };
    if start == goal {
        return none(true);
    }
    let f = FINE as f32;
    let (nx, ny) = (fd.nx, fd.ny);
    let n = nx * ny;
    let cw = &fd.carter;
    let mut best = vec![f32::INFINITY; n];
    let mut came = vec![u32::MAX; n];
    let mut heap = std::collections::BinaryHeap::new();
    best[start] = 0.0;
    heap.push(Reach(0.0, start as u32));
    while let Some(Reach(cost, u)) = heap.pop() {
        let u = u as usize;
        if cost > best[u] {
            continue;
        }
        if u == goal {
            break;
        }
        let (ux, uy) = ((u % nx) as isize, (u / nx) as isize);
        for (sx, sy) in STEPS {
            let (vx, vy) = (ux + sx, uy + sy);
            if vx < 0 || vy < 0 || vx >= nx as isize || vy >= ny as isize {
                continue;
            }
            let v = vy as usize * nx + vx as usize;
            // a knight's move pays for the square between too
            let mid = (vy - sy / 2) as usize * nx + (vx - sx / 2) as usize;
            let len = ((sx * sx + sy * sy) as f32).sqrt() / f;
            let step = {
                // the carter's way: the resistance of the squares the step touches, and
                // its climb read at its two ends and its middle, on the lattice of half squares
                let r = if mid != u && mid != v { (cw.rr[u] + cw.rr[mid] + cw.rr[v]) / 3.0 } else { 0.5 * (cw.rr[u] + cw.rr[v]) };
                if !r.is_finite() {
                    continue;
                }
                let hx = 2 * nx + 1;
                let at = |i: isize, j: isize| cw.h2[j as usize * hx + i as usize];
                let (hu, hm, hv) = (at(2 * ux + 1, 2 * uy + 1), at(2 * ux + 1 + sx, 2 * uy + 1 + sy), at(2 * vx + 1, 2 * vy + 1));
                let (Some(c1), Some(c2)) = (fd.climb(hm - hu, 0.5 * len), fd.climb(hv - hm, 0.5 * len)) else { continue };
                len * fd.per_length(r, 0.5 * (cw.town[u] + cw.town[v])) + c1 + c2
            };
            if cost + step < best[v] {
                best[v] = cost + step;
                came[v] = u as u32;
                heap.push(Reach(cost + step, v as u32));
            }
        }
    }
    if !best[goal].is_finite() {
        return none(false);
    }
    let mut path = vec![goal];
    while *path.last().unwrap() != start {
        path.push(came[*path.last().unwrap()] as usize);
    }
    path.reverse();
    let edge = path.iter().any(|&i| i % nx == 0 || i % nx == nx - 1 || i / nx == 0 || i / nx == ny - 1);
    let (x0, y0) = (fd.x0, fd.y0);
    let spot = |i: usize| ((x0 + (i % nx) as isize) as f32 + 0.5, (y0 + (i / nx) as isize) as f32 + 0.5);
    let mut pts: Vec<(f32, f32)> = path.iter().map(|&i| (spot(i).0 / f, spot(i).1 / f)).collect();
    let last = pts.len() - 1;
    pts[0] = a;
    pts[last] = b;
    let line = |p: (f32, f32), q: (f32, f32)| fd.line(land, p, q);
    // pulled taut: from each point on, straight to the furthest point that the straight
    // line reaches for no more than the way over the squares costs between them
    let mut taut = Vec::new();
    let mut i = 0;
    while i < last {
        let mut j = last;
        while j > i + 1 && !line(pts[i], pts[j]).is_some_and(|c| c <= best[path[j]] - best[path[i]] + 1e-4) {
            j -= 1;
        }
        if j < last {
            taut.push(pts[j]);
        }
        i = j;
    }
    // the true line: the corners as they are kept (in `UNIT`s), and each corner
    // dropped where the straight line past it costs less than the two through it
    let mut kept = vec![a];
    kept.extend(taut.into_iter().map(|p| CourseBook::at(quant(p))));
    kept.push(b);
    let dropped = drop_corners(&mut kept, line);
    Sought { mid: kept[1..kept.len() - 1].to_vec(), dropped, edge, found: true, sum: f32::NAN, ..Sought::default() }
}

/// Drops each corner of `pts` (not the two ends) where the straight line from
/// the corner before it to the corner after costs less than the two lines
/// through it, as `line` prices them, until no corner can be dropped; how many
/// it dropped. A corner whose neighbour went is looked at again.
fn drop_corners<T: Copy>(pts: &mut Vec<T>, line: impl Fn(T, T) -> Option<f32>) -> usize {
    let mut dropped = 0;
    let mut m = 1;
    while m + 1 < pts.len() {
        let (p, c, q) = (pts[m - 1], pts[m], pts[m + 1]);
        let cheaper = match (line(p, q), line(p, c), line(c, q)) {
            (Some(past), Some(x), Some(y)) => past < x + y,
            _ => false,
        };
        if cheaper {
            pts.remove(m);
            dropped += 1;
            m = (m - 1).max(1);
        } else {
            m += 1;
        }
    }
    dropped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::courses::{road_numbers, ruling, CART_LIMIT, OPEN, R_OPEN, R_WAY, TURNPIKE, WIDTH};

    /// Half the longest step, taken as a root of whole numbers, is what
    /// `m::hypotf` of each step made it, to the bit.
    #[test]
    fn half_a_step_is_as_hypotf_had_it() {
        let by_hypot = STEPS.iter().map(|&(x, y)| m::hypotf(x as f32, y as f32)).fold(0.0, f32::max) / 2.0;
        assert_eq!(half_step().to_bits(), by_hypot.to_bits());
    }

    /// A land that is one tilted plane, `gx` and `gy` metres a metre east and
    /// south, 1,000 m high at the corner, nodes 500 m apart as the core's are,
    /// on a map of 12 by 12 cells, with no water.
    struct Plane {
        height: Vec<f32>,
    }

    const NODES: usize = 4;
    const SIDE: usize = 12;

    impl Plane {
        fn new(gx: f32, gy: f32) -> Plane {
            Plane::shaped(|x, y| 1000.0 + gx * x + gy * y)
        }

        /// A land whose height at each node is `h` of its place in metres from the corner.
        fn shaped(h: impl Fn(f32, f32) -> f32) -> Plane {
            let n = NODES * SIDE;
            let at = |i: usize| (i as f32 + 0.5) / NODES as f32 * CELL_M;
            Plane { height: (0..n * n).map(|k| h(at(k % n), at(k / n))).collect() }
        }
    }

    impl Fine for Plane {
        fn cells(&self) -> (usize, usize) {
            (SIDE, SIDE)
        }
        fn grid(&self) -> (usize, usize, usize) {
            (NODES, NODES * SIDE, NODES * SIDE)
        }
        fn height(&self) -> &[f32] {
            &self.height
        }
        fn lake(&self, _: usize) -> u8 {
            0
        }
        fn wet(&self, _: usize) -> u8 {
            0
        }
        fn lake_level(&self, _: u8) -> f32 {
            0.0
        }
        fn rivers(&self) -> usize {
            0
        }
        fn points(&self, _: usize) -> usize {
            0
        }
        fn point(&self, _: usize, _: usize) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn width(&self, _: usize) -> &[f32] {
            &[]
        }
        fn level(&self, _: usize) -> &[f32] {
            &[]
        }
        fn flow(&self, _: usize) -> &[f32] {
            &[]
        }
    }

    /// The box round `a` and `b` on the plane (as `LandBox::laid` lays one on
    /// the land), each square's ground given by `lie` from its place on the
    /// map (in squares), its heights read on the plane's surface, no town.
    fn plane_box(l: &Plane, a: (f32, f32), b: (f32, f32), lie: impl Fn(isize, isize) -> u8) -> LandBox {
        let f = FINE as f32;
        let fw = (SIDE * FINE) as isize;
        let (x0, y0) = ((((a.0.min(b.0) - PAD) * f).floor() as isize).max(0), (((a.1.min(b.1) - PAD) * f).floor() as isize).max(0));
        let (x1, y1) = ((((a.0.max(b.0) + PAD) * f).floor() as isize).min(fw - 1), (((a.1.max(b.1) + PAD) * f).floor() as isize).min(fw - 1));
        let (nx, ny) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        let lie = (0..nx * ny).map(|i| lie(x0 + (i % nx) as isize, y0 + (i / nx) as isize)).collect();
        let (hx, hy) = (2 * nx + 1, 2 * ny + 1);
        let h2 = (0..hx * hy).map(|k| crossings::metres_at(l, (x0 as f32 + 0.5 * (k % hx) as f32) / f, (y0 as f32 + 0.5 * (k / hx) as f32) / f)).collect();
        let at = |p: (f32, f32)| {
            let (sx, sy) = ((p.0 * f).floor() as isize, (p.1 * f).floor() as isize);
            (sx >= x0 && sx <= x1 && sy >= y0 && sy <= y1).then(|| (sy - y0) as usize * nx + (sx - x0) as usize)
        };
        LandBox { x0, y0, x1, y1, nx, ny, lie, town: vec![false; nx * ny], h2, ends: [at(a), at(b)] }
    }

    /// The box round `a` and `b` priced by the roads' card as a lane, each
    /// square's resistance against a worn way's given by `rr` from its place
    /// on the map (in squares): open ground's, a worn way's, or infinite for
    /// standing water.
    fn carter_field(l: &Plane, a: (f32, f32), b: (f32, f32), rr: impl Fn(isize, isize) -> f32) -> Field {
        let mut card = road_numbers(0);
        let (open, worn) = (card.open, card.worn);
        let lie = |x: isize, y: isize| {
            let r = rr(x, y);
            assert!(r.is_infinite() || r == open || r == worn, "a resistance of {r}");
            if r.is_infinite() { WATER_SQ } else { OPEN }
        };
        let bx = plane_box(l, a, b, lie);
        card.worn_sq = (0..bx.nx * bx.ny).map(|i| rr(bx.x0 + (i % bx.nx) as isize, bx.y0 + (i / bx.nx) as isize) == worn).collect();
        let mut fd = Field::of(bx, card);
        // a worn square is read as worn by the straight lines too, with no kept course's
        // lengths to say so (`Card::segs`)
        fd.carter.open = fd.carter.rr.clone();
        fd
    }

    /// The same box on open ground priced as a built way of `kind` (the
    /// builder's way), a cell of its length costing `lp` hand-months, riding
    /// the built formations `made` (pieces between samples, as
    /// `courses::road_card` hands them in).
    fn builder_field(l: &Plane, a: (f32, f32), b: (f32, f32), kind: u8, lp: f32, made: Vec<[f32; 6]>) -> Field {
        let mut card = road_numbers(0);
        card.build = Some(BuildStep { lp, surface: lp, b: WIDTH[kind as usize], g: 1.0 / ruling(kind), tunnel: f32::INFINITY, cover: 0.0, viaduct: f32::INFINITY, rise: 0.0, free: 0.0, deep: f32::INFINITY, end: 0.0 });
        card.made = made;
        Field::of(plane_box(l, a, b, |_, _| OPEN), card)
    }

    /// A hill 150 m high and about 700 m across, at (5.5, 6.0) cells, on level ground.
    fn hill() -> Plane {
        Plane::shaped(|x, y| 1000.0 + 150.0 * m::expf(-(m::powif(x - 5.5 * CELL_M, 2) + m::powif(y - 6.0 * CELL_M, 2)) / (700.0f32 * 700.0)))
    }

    fn length(pts: &[(f32, f32)]) -> f32 {
        pts.windows(2).map(|p| m::hypotf(p[1].0 - p[0].0, p[1].1 - p[0].1)).sum()
    }

    #[test]
    fn a_railway_sample_costs_the_least_of_earth_tunnel_and_viaduct() {
        // a road prices its earth alone, to the bit, however deep or high
        let road = BuildStep { lp: 1.0, surface: 1.0, b: 6.7, g: 0.05, tunnel: f32::INFINITY, cover: 0.0, viaduct: f32::INFINITY, rise: 0.0, free: 0.0, deep: f32::INFINITY, end: 0.0 };
        for d in [-900.0, -47.5, -3.0, 0.0, 3.0, 67.5, 4000.0] {
            assert_eq!(road.earth(d, 12.5).to_bits(), earth_at(6.7, d, 12.5).to_bits());
            assert_eq!(road.class(d), Leave::Earth);
        }
        // the railway's: a cutting becomes a tunnel from about 37 m and a bank a viaduct from
        // about 60 m (docs/rules/rail-course.md, "The price list"), and a deeper tunnel costs more
        let rail = crate::rail_course::build_step(1.0, 0.01);
        assert_eq!((rail.class(36.0), rail.class(37.5)), (Leave::Earth, Leave::Tunnel));
        assert_eq!((rail.class(-59.5), rail.class(-61.0)), (Leave::Earth, Leave::Viaduct));
        assert!(rail.earth(1000.0, 1.0) > rail.earth(100.0, 1.0) && rail.earth(100.0, 1.0) < earth_at(rail.b, 100.0, 1.0));
        assert!((rail.earth(-200.0, 2.0) - 2.0 * 0.90 * 200.0).abs() < 1e-3);
        // the search's band: the depth within a room is the deepest of the earth's and the tunnel's
        let room = 30.0;
        let x = room / EARTH;
        let s = crate::courses::SIDE;
        let d_earth = (-rail.b + (rail.b * rail.b + 4.0 * s * x).sqrt()) / (2.0 * s);
        let (deep, high) = rail.reach_in(room, 1.0, d_earth);
        assert!((rail.earth(deep, 1.0) - room).abs() < 1e-2 && (rail.earth(-high, 1.0) - room).abs() < 1e-2, "{deep} {high}");
    }

    #[test]
    fn the_builders_search_sums_what_its_course_bills_and_holds_its_grade() {
        // a sample 4 m deep in a cutting, for 100 m of turnpike: its width times its depth and the two side slopes
        assert!((earth_at(6.7, 4.0, 100.0) / EARTH - 100.0 * (6.7 * 4.0 + 1.5 * 16.0)).abs() < 1e-1);
        assert_eq!(earth_at(6.7, -4.0, 100.0), earth_at(6.7, 4.0, 100.0), "a bank as a cutting");
        // over a hill, for a quiet road and a busy one: the bill of the course found is the
        // search's sum along it, its formation never climbs steeper than 1 in 20, and no
        // course bills more than the straight line
        let l = hill();
        for (a, b) in [((4.6, 6.0), (6.4, 6.0)), ((4.5, 6.2), (6.5, 5.9))] {
            for lp in [2.0, 200.0, 20000.0] {
                let fd = builder_field(&l, a, b, TURNPIKE, lp, Vec::new());
                let got = walk_built(&fd, &l, a, b, f32::INFINITY);
                assert!(got.found && !got.steep);
                let pts = course(&fd, &l, a, b);
                let g = grade(&fd, &l, &pts, got.g, None).unwrap();
                assert!(g.bill <= got.sum * (1.0 + 1e-5) && g.bill >= got.sum * (1.0 - 1e-3), "from {a:?} at {lp}: bill {} against the search's sum {}", g.bill, got.sum);
                let straight = grade(&fd, &l, &[a, b], got.g, None).unwrap();
                assert!(g.bill <= straight.bill * (1.0 + 1e-5), "from {a:?} at {lp}: bill {} against the straight line's {}", g.bill, straight.bill);
                for p in g.samples.windows(2) {
                    let run = m::hypotf(p[1][0] - p[0][0], p[1][1] - p[0][1]) * CELL_M;
                    assert!((p[1][2] - p[0][2]).abs() <= run / 20.0 + 1e-3, "{p:?}");
                }
            }
        }
    }

    #[test]
    fn a_course_regraded_onto_its_own_levels_bills_no_earth() {
        let l = hill();
        let (a, b) = ((4.6, 6.1), (6.4, 5.8));
        let fd = builder_field(&l, a, b, TURNPIKE, 10.0, Vec::new());
        let pts = course(&fd, &l, a, b);
        let first = grade(&fd, &l, &pts, 1.0 / 20.0, None).unwrap();
        assert!(first.earth > 1000.0, "the hill takes earth: {}", first.earth);
        let made: Vec<[f32; 6]> = first.samples.windows(2).map(|p| [p[0][0], p[0][1], p[0][2], p[1][0], p[1][1], p[1][2]]).collect();
        let fd = builder_field(&l, a, b, TURNPIKE, 10.0, made);
        let again = grade(&fd, &l, &pts, 1.0 / 20.0, None).unwrap();
        assert_eq!(again.earth, 0.0, "regraded onto its own levels");
        assert_eq!(again.levels, first.levels);
        // the length is billed as before
        assert!((again.bill - (first.bill - EARTH * first.earth)).abs() < 1e-3 * again.bill);
    }

    #[test]
    fn of_two_links_alike_but_for_traffic_the_busier_is_never_the_longer() {
        let l = hill();
        let mut lengths = Vec::new();
        for (a, b) in [((4.6, 6.0), (6.4, 6.0)), ((4.5, 6.2), (6.5, 5.9)), ((5.5, 5.0), (5.4, 7.0))] {
            let mut prev = f32::INFINITY;
            for lp in [2.0, 20.0, 200.0, 2000.0, 20000.0] {
                let fd = builder_field(&l, a, b, TURNPIKE, lp, Vec::new());
                let len = length(&course(&fd, &l, a, b));
                assert!(len <= prev + 1e-4, "from {a:?} to {b:?}: {len} cells at {lp} a cell, {prev} at less");
                prev = len;
                lengths.push(len);
            }
        }
        // and the quiet ones go round the hill, the busy ones over it
        assert!(lengths[0] > lengths[4] + 0.01, "{lengths:?}");
    }

    /// A course's points, its two ends first and last.
    fn course(fd: &Field, l: &Plane, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
        let got = if fd.card.build.is_some() { walk_built(fd, l, a, b, f32::INFINITY) } else { walk(fd, l, a, b) };
        assert!(got.found, "a way is found");
        let mut pts = vec![a];
        pts.extend(got.mid);
        pts.push(b);
        pts
    }

    #[test]
    fn the_carters_way_runs_straight_over_a_slope_gentler_than_the_cart_takes() {
        // 1 in 8 falling to the south-east, and a link up and across it
        let l = Plane::new(0.6 / 8.0, 0.8 / 8.0);
        for (a, b) in [((4.3, 7.6), (5.4, 5.2)), ((4.1, 4.2), (6.0, 6.9)), ((7.7, 4.4), (4.6, 7.1))] {
            let fd = carter_field(&l, a, b, |_, _| R_OPEN / R_WAY);
            let pts = course(&fd, &l, a, b);
            assert_eq!(pts, vec![a, b], "the course from {a:?} to {b:?} is the straight line");
            // and it costs its length on open ground and half its rise and fall
            let (cost, dist) = (fd.line(&l, a, b).unwrap(), m::hypotf(b.0 - a.0, b.1 - a.1));
            let dh = (crossings::metres_at(&l, b.0, b.1) - crossings::metres_at(&l, a.0, a.1)).abs();
            let want = 2.0 * dist + 0.5 * dh / (R_WAY * CELL_M);
            assert!((cost - want).abs() < 1e-3 * want, "{cost} against {want}");
        }
    }

    #[test]
    fn on_a_slope_steeper_than_the_cart_takes_the_way_winds_within_the_limit() {
        // 1 in 4 rising to the south: straight up it is refused
        let l = Plane::new(0.0, 0.25);
        let (a, b) = ((5.5, 4.2), (5.6, 5.9));
        let fd = carter_field(&l, a, b, |_, _| R_OPEN / R_WAY);
        assert!(fd.line(&l, a, b).is_none(), "the straight line up the slope is refused");
        let pts = course(&fd, &l, a, b);
        assert!(pts.len() > 2, "the way winds");
        // (the first and last pieces join a place to the middle of a square beside its own,
        // as the way over the squares leaves it, and are not read against the limit)
        for p in pts[1..pts.len() - 1].windows(2) {
            let (dist, dh) = (m::hypotf(p[1].0 - p[0].0, p[1].1 - p[0].1), (crossings::metres_at(&l, p[1].0, p[1].1) - crossings::metres_at(&l, p[0].0, p[0].1)).abs());
            assert!(dh <= CART_LIMIT * dist * CELL_M * 1.001, "a piece of {dist} cells climbs {dh} m: {pts:?}");
        }
    }

    #[test]
    fn a_way_follows_a_worn_way_where_the_way_round_costs_less_than_the_open_ground_saved() {
        let l = Plane::new(0.0, 0.0);
        let f = FINE as f32;
        // a worn way along the squares of row 5 cells + 2 squares, from 3 cells to 9
        let row = (5.0 * f) as isize + 2;
        let worn = move |x: isize, y: isize| if y == row && x >= (3.0 * f) as isize && x < (9.0 * f) as isize { 1.0 } else { R_OPEN / R_WAY };
        let on_way = (row as f32 + 0.5) / f;
        // two squares off it (250 m), over 3.6 cells: the way round is two squares each way,
        // the open ground saved is most of 3.6 cells
        let (a, b) = ((4.2, on_way + 2.0 / f), (7.8, on_way + 2.0 / f));
        let fd = carter_field(&l, a, b, worn);
        let pts = course(&fd, &l, a, b);
        let along: f32 = pts.windows(2).filter(|p| (p[0].1 - on_way).abs() < 0.2 / f && (p[1].1 - on_way).abs() < 0.2 / f).map(|p| (p[1].0 - p[0].0).abs()).sum();
        assert!(along > 3.0, "the way runs {along} cells on the worn way: {pts:?}");
        // a link that runs across the worn way crosses it and does not follow it
        let (c, d) = ((5.0, on_way - 0.5), (5.3, on_way + 0.5));
        let fd = carter_field(&l, c, d, worn);
        assert_eq!(course(&fd, &l, c, d), vec![c, d]);
    }

    #[test]
    fn no_course_crosses_standing_water() {
        let l = Plane::new(0.01, 0.0);
        let f = FINE as f32;
        // a lake of squares across the straight line, with ground round its north end
        let lake = |x: isize, y: isize| x >= (5.5 * f) as isize && x < (6.0 * f) as isize && y >= (4.0 * f) as isize && y < (5.5 * f) as isize;
        let rr = move |x: isize, y: isize| if lake(x, y) { f32::INFINITY } else { R_OPEN / R_WAY };
        let (a, b) = ((4.5, 5.2), (7.0, 5.3));
        let fd = carter_field(&l, a, b, rr);
        assert!(fd.line(&l, a, b).is_none(), "the straight line over the water is refused");
        let pts = course(&fd, &l, a, b);
        for p in pts.windows(2) {
            for s in 0..=64 {
                let t = s as f32 / 64.0;
                let (x, y) = (p[0].0 + (p[1].0 - p[0].0) * t, p[0].1 + (p[1].1 - p[0].1) * t);
                assert!(!lake((x * f).floor() as isize, (y * f).floor() as isize), "the course {pts:?} crosses the water at ({x}, {y})");
            }
        }
    }

    /// Each corner of a course `pts` (`a` first, `b` last) whose two pieces are
    /// both a quarter square or longer: the radius it turns at, metres (half
    /// its two pieces over its turn).
    fn corner_radii(pts: &[(f32, f32)]) -> Vec<f32> {
        let short = 0.25 / FINE as f32;
        pts.windows(3)
            .filter_map(|w| {
                let (ix, iy, ox, oy) = (w[1].0 - w[0].0, w[1].1 - w[0].1, w[2].0 - w[1].0, w[2].1 - w[1].1);
                let (li, lo) = (m::hypotf(ix, iy), m::hypotf(ox, oy));
                let turn = m::atan2f(ix * oy - iy * ox, ix * ox + iy * oy).abs();
                (li >= short && lo >= short && turn > 1e-4).then(|| 0.5 * (li + lo) * CELL_M / turn)
            })
            .collect()
    }

    #[test]
    fn with_a_least_radius_the_railways_course_turns_no_tighter_and_never_comes_back_over_itself() {
        // a line 2 km down a plane twice as steep as its ruling grade, kept to its corridor:
        // without a radius the search loses the height by turning to and fro, at corners of 42 m
        let l = Plane::new(0.0, 0.02);
        let (a, b) = ((6.03, 3.52), (6.01, 4.52));
        let field = |radius: Option<f32>| {
            let mut card = road_numbers(1);
            card.build = Some(crate::rail_course::build_step(2.0, 0.01));
            card.corridor = Some(crate::rail_course::CORRIDOR);
            card.radius = radius;
            Field::of(plane_box(&l, a, b, |_, _| OPEN), card)
        };
        let fd = field(None);
        let got = walk_built(&fd, &l, a, b, f32::INFINITY);
        let old = [vec![a], got.mid.clone(), vec![b]].concat();
        let squares = |s: &[(isize, isize)]| s.iter().collect::<std::collections::BTreeSet<_>>().len() < s.len();
        assert!(got.found && (squares(&got.squares) || corner_radii(&old).iter().any(|&r| r < 100.0)), "the land folds the old search back: {old:?}");
        let r = crate::rail_course::RADIUS_M;
        let fd = field(Some(r));
        let got = walk_built(&fd, &l, a, b, f32::INFINITY);
        assert!(got.found);
        let pts = [vec![a], got.mid.clone(), vec![b]].concat();
        // no corner of the course (pulled taut, its corners dropped) turns tighter than the radius
        for rad in corner_radii(&pts) {
            assert!(rad >= r * (1.0 - 1e-4), "a corner of {rad} m in {pts:?}");
        }
        // and of the search's own way: no square is passed twice
        assert!(!squares(&got.squares), "{:?}", got.squares);
        // (with no radius the search is the old one, which the first assertion saw fold back;
        // that it gives every road's course to the bit as before, the game's golden test holds)
    }

    #[test]
    fn on_a_tilted_plane_a_line_along_the_contour_costs_its_length_and_nothing_more() {
        // 1 in 15 falling to the south-east: the contours run south-west to north-east
        let l = Plane::new(1.0 / 15.0 / 2f32.sqrt(), 1.0 / 15.0 / 2f32.sqrt());
        let (a, b): ((f32, f32), (f32, f32)) = ((4.13, 7.71), (7.38, 4.46));
        let dist = m::hypotf(b.0 - a.0, b.1 - a.1);
        // over worn ground a lane pays its length and nothing for climbing
        let fd = carter_field(&l, a, b, |_, _| 1.0);
        let on = fd.line(&l, a, b).unwrap();
        assert!((on - dist).abs() < 1e-4 * dist, "the line costs {on} for a length of {dist}");
        // and a built way along the contour moves no more earth than its levels' grid of `RES` leaves
        let fd = builder_field(&l, a, b, TURNPIKE, 1.0, Vec::new());
        let g = grade(&fd, &l, &[a, b], 1.0 / 20.0, None).unwrap();
        let half = 0.5 * RES;
        assert!(g.earth <= (WIDTH[TURNPIKE as usize] * half + super::SIDE * half * half) * dist * CELL_M, "a turnpike along the contour moves {} m3", g.earth);
    }

    #[test]
    fn a_corner_is_dropped_where_the_line_past_it_costs_less() {
        // priced by length alone, every corner of a zigzag goes
        let length = |p: (f32, f32), q: (f32, f32)| Some(m::hypotf(q.0 - p.0, q.1 - p.1));
        let mut zig = vec![(0.0, 0.0), (0.1, 0.05), (0.2, -0.04), (0.3, 0.06), (0.4, 0.0)];
        assert_eq!(drop_corners(&mut zig, length), 3);
        assert_eq!(zig, vec![(0.0, 0.0), (0.4, 0.0)]);
        // a lake on the straight line: the corner round it stays
        let wet = |p: (f32, f32), q: (f32, f32)| {
            let crosses = (p.1 < 0.01 && q.1 < 0.01) && p.0.min(q.0) < 0.2 && p.0.max(q.0) > 0.2;
            Some(m::hypotf(q.0 - p.0, q.1 - p.1) + if crosses { 40.0 } else { 0.0 })
        };
        let mut round = vec![(0.0, 0.0), (0.2, 0.3), (0.4, 0.0)];
        assert_eq!(drop_corners(&mut round, wet), 0);
        assert_eq!(round.len(), 3);
    }

    /// A small random number generator for the tests (a linear congruence).
    fn lcg(seed: &mut u64) -> f32 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*seed >> 40) as f32) / (1u64 << 24) as f32
    }

    #[test]
    fn the_priced_band_is_a_brute_force_over_its_window_to_the_bit() {
        // rise and fall priced (`slide_g`): for each level, the least over the window of a row's
        // cost and `p` for each level beyond the free reach, against a brute force over random
        // rows, some of their levels infinite
        let mut seed = 7u64;
        let mut room = Room::default();
        let (mut out, mut arg) = (Vec::new(), Vec::new());
        for case in 0..400 {
            let n = 1 + (lcg(&mut seed) * 40.0) as usize;
            let k0 = (lcg(&mut seed) * 20.0) as i32 - 10;
            let src: Vec<f32> = (0..n).map(|_| if lcg(&mut seed) < 0.15 { f32::INFINITY } else { lcg(&mut seed) * 100.0 }).collect();
            let r = (lcg(&mut seed) * 12.0) as i32;
            let free = (lcg(&mut seed) * (r + 1) as f32) as i32;
            let p = if case % 7 == 0 { 0.0 } else { lcg(&mut seed) * 5.0 };
            let (lo, hi) = (k0 - r, k0 + n as i32 - 1 + r);
            slide_g(&src, k0, Some(r), free, p, lo, hi, &mut out, &mut arg, &mut room);
            for k in lo..=hi {
                let mut best = f32::INFINITY;
                for (j, &c) in src.iter().enumerate() {
                    let d = (k0 + j as i32 - k).abs();
                    if d <= r {
                        let price = if p > 0.0 { p * (d - free).max(0) as f32 } else { 0.0 };
                        best = best.min(c + price);
                    }
                }
                let got = out[(k - lo) as usize];
                assert_eq!(got.to_bits(), best.to_bits(), "case {case}: level {k}: {got} against {best}");
                if got.is_finite() {
                    // and the level it came from gives it
                    let j = arg[(k - lo) as usize];
                    let d = (j - k).abs();
                    let price = if p > 0.0 { p * (d - free).max(0) as f32 } else { 0.0 };
                    assert!(d <= r && (src[(j - k0) as usize] + price).to_bits() == got.to_bits(), "case {case}: level {k} from {j}");
                }
            }
        }
    }

    #[test]
    fn a_tunnels_ends_priced_in_the_band_are_a_brute_force_to_the_bit() {
        // `slide_e`: a level that passes from a tunnel to no tunnel or back pays a tunnel's end
        // once, each sample's kind read at its own level; against a brute force over random rows
        let mut seed = 11u64;
        let mut room = Room::default();
        let (mut out, mut arg) = (Vec::new(), Vec::new());
        let mut bs = crate::rail_course::build_step(1.0, 0.01);
        bs.end = 228.0;
        for case in 0..300 {
            let n = 1 + (lcg(&mut seed) * 60.0) as usize;
            let k0 = 4000 + (lcg(&mut seed) * 40.0) as i32;
            let src: Vec<f32> = (0..n).map(|_| if lcg(&mut seed) < 0.1 { f32::INFINITY } else { lcg(&mut seed) * 600.0 }).collect();
            let r = (lcg(&mut seed) * 14.0) as i32;
            let free = (lcg(&mut seed) * (r + 1) as f32) as i32;
            let p = if case % 5 == 0 { 0.0 } else { lcg(&mut seed) * 30.0 };
            // grounds that put the tunnel's threshold (about 37 m) within the rows
            let (g0, g1) = (k0 as f32 * RES + 30.0 + lcg(&mut seed) * 15.0, k0 as f32 * RES + 30.0 + lcg(&mut seed) * 15.0);
            let (lo, hi) = (k0 - r, k0 + n as i32 - 1 + r);
            slide_e(&src, k0, Some(r), free, p, lo, hi, &mut out, &mut arg, &mut room, &bs, g0, false, g1, false);
            let tunnel = |g: f32, k: i32| bs.class(g - k as f32 * RES) == Leave::Tunnel;
            for k in lo..=hi {
                let mut best = f32::INFINITY;
                for (j, &c) in src.iter().enumerate() {
                    let kj = k0 + j as i32;
                    let d = (kj - k).abs();
                    if d <= r {
                        let price = if p > 0.0 { p * (d - free).max(0) as f32 } else { 0.0 };
                        let end = if tunnel(g0, kj) != tunnel(g1, k) { bs.end } else { 0.0 };
                        best = best.min((c + price) + end);
                    }
                }
                let got = out[(k - lo) as usize];
                assert_eq!(got.to_bits(), best.to_bits(), "case {case}: level {k}: {got} against {best}");
            }
        }
    }

    #[test]
    fn with_no_price_for_rise_and_fall_a_carry_is_what_it_was_to_the_bit() {
        // a road's card has `rise` 0: its carry is the plain window's, whatever its free grade;
        // and a sample under no more than the deepest shaft costs the price list's to the bit
        let l = hill();
        let (a, b) = ((4.6, 6.0), (6.4, 6.0));
        let fd = builder_field(&l, a, b, TURNPIKE, 20.0, Vec::new());
        let pc = fd.piece(&l, a, b).unwrap();
        let bs = fd.card.build.unwrap();
        let with_free = BuildStep { free: 0.003, ..bs };
        let range = fd.levels();
        let k = (pc.ground[0] / RES).round() as i32;
        let (mut x, mut y) = (Carried::default(), Carried::default());
        carry(&mut x, &Row::pinned(k), &pc.ground, &pc.water, &pc.gaps, &pc.sq, None, bs, bs.g, range, None, f32::INFINITY, None);
        carry(&mut y, &Row::pinned(k), &pc.ground, &pc.water, &pc.gaps, &pc.sq, None, with_free, bs.g, range, None, f32::INFINITY, None);
        assert_eq!(x.row.k0, y.row.k0);
        assert!(x.row.c.iter().zip(&y.row.c).all(|(p, q)| p.to_bits() == q.to_bits()) && x.orig == y.orig);
        let mut rail = crate::rail_course::build_step(1.0, 0.01);
        rail.deep = 150.0;
        let mut rf = builder_field(&l, a, b, TURNPIKE, 1.0, Vec::new());
        rf.card.build = Some(rail);
        rf.card.corridor = Some(2.0);
        let dp = Deep::of(&rf, a, b, 464.0, 0.06);
        for d in [-80.0, -3.0, 0.0, 12.5, 37.5, 100.0, 150.0] {
            let k = ((1000.0 - d) / RES).round() as i32;
            let ground = k as f32 * RES + d;
            assert_eq!(priced_at(&rail, Some(&dp), 0, ground, k, 12.5).to_bits(), rail.earth(ground - k as f32 * RES, 12.5).to_bits(), "{d}");
        }
    }

    #[test]
    fn a_straight_tunnel_beyond_the_deepest_shaft_pays_the_interest_of_its_years() {
        // a ridge 400 m high and 4 km wide across the line, its sides 500 m (a node) wide; a level
        // formation through it at 1,000 m, with the deepest shaft at 100 m: the metres under more
        // cover than that are driven from the two ends of the run beyond it, and the cover term
        // sums to the closed form over the run, each metre's price times (1 + h)^(x / v) - 1, x its
        // distance to the nearer end. The term reads x from the squares' middles (125 m apart),
        // so the two agree to a tenth.
        let l = Plane::shaped(|x, _| {
            let u = (x - 6.0 * CELL_M).abs();
            1000.0 + 400.0 * ((2500.0 - u) / 500.0).clamp(0.0, 1.0)
        });
        let (a, b) = ((3.6, 6.0), (8.4, 6.0));
        let (pace, h, deep) = (464.0, 0.06, 100.0);
        let mut rail = crate::rail_course::build_step(1.0, 0.0);
        rail.deep = deep;
        let mut fd = builder_field(&l, a, b, TURNPIKE, 1.0, Vec::new());
        fd.card.build = Some(rail);
        fd.card.corridor = Some(2.0);
        fd.deep = Some(Deep::of(&fd, a, b, pace, h));
        let k = (1000.0 / RES) as i32;
        let g = grade(&fd, &l, &[a, b], 0.0, Some(&[k, k])).unwrap();
        // the closed form along the graded samples
        let s = &g.samples;
        let n = s.len();
        let along: Vec<f32> = (0..n).scan(0.0f32, |acc, i| { if i > 0 { *acc += m::hypotf(s[i][0] - s[i - 1][0], s[i][1] - s[i - 1][1]) * CELL_M; } Some(*acc) }).collect();
        let beyond: Vec<usize> = (0..n).filter(|&i| g.ground[i] - s[i][2] > deep).collect();
        let (first, last) = (beyond[0], *beyond.last().unwrap());
        let (s0, s1) = (0.5 * (along[first - 1] + along[first]), 0.5 * (along[last] + along[last + 1]));
        let mut closed = 0.0f32;
        for &i in &beyond {
            let w = 0.5 * (along[(i + 1).min(n - 1)] - along[i.saturating_sub(1)]);
            let t = w * (rail.tunnel + rail.cover * (g.ground[i] - s[i][2]));
            let x = (along[i] - s0).min(s1 - along[i]);
            closed += t * (m::powff(1.0 + h, x / pace) - 1.0);
        }
        assert!(g.deep_m > 3000.0 && g.unreached == 0, "{} m beyond the shaft", g.deep_m);
        assert!((g.cover - closed).abs() <= 0.1 * closed, "the term {} against the closed form {closed}", g.cover);
        // its years: the longest drive is half the run at the pace
        assert!((g.drive - 0.5 * (s1 - s0) / pace).abs() <= 0.15 * g.drive, "{} years", g.drive);
        // and within the deepest shaft's reach there is none
        let mut shallow = rail;
        shallow.deep = 1000.0;
        fd.card.build = Some(shallow);
        assert_eq!(grade(&fd, &l, &[a, b], 0.0, Some(&[k, k])).unwrap().cover, 0.0);
    }

    /// The straight piece from `a` to `b` on the plane `l` as the railway's
    /// route reads it (`rail_course::route_prices`): its samples' ground on
    /// the line, and its gaps.
    fn route_line(l: &Plane, a: (f32, f32), b: (f32, f32)) -> (Vec<f32>, Vec<f32>) {
        let (spots, gap) = piece_spots(a, b);
        let ground: Vec<f32> = spots.iter().map(|p| crossings::metres_at(l, p.0, p.1)).collect();
        let gaps = vec![gap; ground.len() - 1];
        (ground, gaps)
    }

    /// The railway's route (`ways.rail_route`, `grade_ends`), on the planes,
    /// the card at the bank with no price for working a grade (as with
    /// `ways.rail_bank_price` off): on flat ground and on a plane tilted
    /// gentler than the bank the straight piece costs its length alone (no
    /// works beyond the rounding of its levels to `RES`); a ridge between its
    /// ends is cut or tunnelled through, at no more than a formation held
    /// level through it; an end held at its level stands there; and two held
    /// ends further apart than the bank climbs are priced at the least grade
    /// that climbs it.
    #[test]
    fn the_routes_straight_piece_costs_its_length_on_easy_ground_and_its_works_through_a_ridge() {
        let bs = crate::rail_course::build_step(1.0, crate::railways::BANK as f32);
        let bank = [crate::railways::BANK as f32];
        let none = |_: f32| 0.0;
        let (a, b) = ((3.5, 3.5), (5.5, 3.5));
        // flat: nothing but its length
        let flat = Plane::new(0.0, 0.0);
        let (ground, gaps) = route_line(&flat, a, b);
        // (the levels' rounding to `RES`: no sample more than half a level from its ground)
        let rounding = ground.len() as f32 * earth_at(bs.b, 0.5 * RES, gaps[0]);
        let (works, g, past) = grade_ends(&ground, &gaps, None, bs, [None, None], &bank, &none).unwrap();
        assert!(works <= rounding && g == bank[0] && !past, "flat: {works}");
        // tilted at 1 in 50 along it, gentler than the bank: its length, and the levels' rounding
        let tilt = Plane::new(0.02, 0.0);
        let (ground, gaps) = route_line(&tilt, a, b);
        let (works, _, _) = grade_ends(&ground, &gaps, None, bs, [None, None], &bank, &none).unwrap();
        assert!(works <= rounding, "1 in 50: {works} against {rounding}");
        // the same plane at 1 in 20, steeper than the bank, is not free
        let steep = Plane::new(0.05, 0.0);
        let (ground, gaps) = route_line(&steep, a, b);
        let (works_steep, _, _) = grade_ends(&ground, &gaps, None, bs, [None, None], &bank, &none).unwrap();
        assert!(works_steep > 10.0 * rounding.max(1.0), "1 in 20: {works_steep}");
        // a ridge 300 m high across the line's middle, its sides 1 in 5: through it, no dearer
        // than a formation held level at the ends' ground
        let ridge = Plane::shaped(|x, _| 1000.0 + (300.0 - 0.2 * (x - 9000.0).abs()).max(0.0));
        let (ground, gaps) = route_line(&ridge, a, b);
        assert!(ground[0] < 1000.5 && ground[ground.len() - 1] < 1000.5 && ground.iter().cloned().fold(0.0, f32::max) > 1200.0);
        let (works, _, _) = grade_ends(&ground, &gaps, None, bs, [None, None], &bank, &none).unwrap();
        let level = (1000.0 / RES).round() as i32;
        let n = ground.len();
        let held: f32 = (0..n).map(|i| priced_at(&bs, None, i as u32, ground[i], level, 0.5 * (if i > 0 { gaps[i - 1] } else { 0.0 } + if i + 1 < n { gaps[i] } else { 0.0 }))).sum();
        assert!(works > 100.0 && works <= held + 1e-2, "ridge: {works} against {held} held level");
        let deepest = ground.iter().map(|&z| z - 1000.0).fold(0.0, f32::max);
        assert!(bs.class(deepest - 0.5 * crate::railways::BANK as f32 * 2000.0) == Leave::Tunnel, "the ridge's heart is a tunnel's");
        // an end held at its ground's level costs what a free end costs on the flat; held 40 m
        // under it, more; held 40 m under at one end and 40 m over at the other, 80 m over 4 km
        // climbs within the bank
        let (ground, gaps) = route_line(&flat, a, b);
        let k = (1000.0 / RES).round() as i32;
        let at_ground = grade_ends(&ground, &gaps, None, bs, [Some(k), None], &bank, &none).unwrap();
        let under = grade_ends(&ground, &gaps, None, bs, [Some(k - 160), None], &bank, &none).unwrap();
        assert!(at_ground.0 <= rounding && under.0 > 10.0, "{at_ground:?} {under:?}");
        let both = grade_ends(&ground, &gaps, None, bs, [Some(k - 160), Some(k + 160)], &bank, &none).unwrap();
        assert!(!both.2 && both.0 > under.0, "{both:?}");
        // held 200 m apart over 4 km, steeper than the bank: at the least grade that climbs it
        let past = grade_ends(&ground, &gaps, None, bs, [Some(k), Some(k + 800)], &bank, &none).unwrap();
        let climbs = |g: f32| gaps.iter().map(|&gap| reach(g, gap, false).unwrap()).sum::<i32>();
        assert!(past.2 && past.1 > bank[0] && climbs(past.1) >= 800 && climbs(past.1 / 1.05) < 800, "{past:?}");
    }

    /// The route's ladder (`grade_ends` with a price for working a grade): its
    /// least is the least over the grades of the piece carried at each and its
    /// ruling price, as a walk over every grade with no prune finds it.
    #[test]
    fn the_routes_ladder_with_its_prune_finds_the_least_over_every_grade() {
        let ladder: Vec<f32> = {
            let (mut g, mut out) = (crate::railways::RULING as f32, Vec::new());
            while g < crate::railways::BANK as f32 {
                out.push(g);
                g *= 1.05;
            }
            out.push(crate::railways::BANK as f32);
            out
        };
        let mut bs = crate::rail_course::build_step(1.0, crate::railways::BANK as f32);
        (bs.rise, bs.free, bs.end) = (0.2, 0.003, 228.0);
        let (a, b) = ((3.5, 3.5), (5.6, 4.4));
        for (n, land) in [Plane::new(0.02, 0.01), Plane::new(0.04, -0.01), Plane::shaped(|x, y| 1000.0 + 80.0 * m::sinf(x / 700.0) + 0.01 * y)].iter().enumerate() {
            let (ground, gaps) = route_line(land, a, b);
            for working in [0.0f32, 0.5, 5.0, 50.0, 500.0] {
                let ruling = |g: f32| working * 0.0693 * (g - crate::railways::RULING as f32).max(0.0) * 4400.0;
                let (got, _, _) = grade_ends(&ground, &gaps, None, bs, [None, None], &ladder, &ruling).unwrap();
                let all = ladder.iter().map(|&g| grade_ends(&ground, &gaps, None, bs, [None, None], &[g], &|_| 0.0).unwrap().0 + ruling(g)).fold(f32::INFINITY, f32::min);
                assert!((got - all).abs() <= 1e-3 * all.max(1.0), "land {n}, working {working}: {got} against {all}");
            }
        }
    }
}
