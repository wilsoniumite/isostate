//! Sums on outlines that several parts of the land need. Which side a corner lies on is
//! always settled in whole numbers; only areas shared between outlines are fractions.

use base::geo::Bounds;
use base::*;

/// Twice the area of a-b-c in square centimetres, above nought when it turns left. Exact
/// for anything on one region's sheet, and quicker than [`Spot::side`].
#[inline]
pub(crate) fn turn(a: Spot, b: Spot, c: Spot) -> i64 {
    (b.x as i64 - a.x as i64) * (c.y as i64 - a.y as i64) - (b.y as i64 - a.y as i64) * (c.x as i64 - a.x as i64)
}

/// The spot halfway, the same from either end.
pub(crate) fn halfway(a: Spot, b: Spot) -> Spot {
    Spot::new(
        ((a.x as i64 + b.x as i64).div_euclid(2)) as i32,
        ((a.y as i64 + b.y as i64).div_euclid(2)) as i32,
    )
}

pub(crate) fn sides(ring: &Ring) -> impl Iterator<Item = (Spot, Spot)> + '_ {
    let p = &ring.0;
    (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()]))
}

/// The outline turning left, no corner twice running. None when it holds no ground.
pub(crate) fn tidy(edge: &Ring) -> Option<Ring> {
    let mut p: Vec<Spot> = Vec::with_capacity(edge.0.len());
    for s in &edge.0 {
        if p.last() != Some(s) { p.push(*s); }
    }
    while p.len() > 1 && p.first() == p.last() { p.pop(); }
    if p.len() < 3 { return None; }
    let ring = Ring(p);
    let twice = ring.twice_area();
    if twice == 0 { return None; }
    if twice > 0 { return Some(ring); }
    let mut p = ring.0;
    p.reverse();
    Some(Ring(p))
}

/// The area in whole square metres, rounded to the nearest.
pub(crate) fn whole_m2(ring: &Ring) -> i64 {
    // Twice the area in cm2; a square metre is 10,000 of them, so 20,000 of these.
    ((ring.twice_area().unsigned_abs() + 10_000) / 20_000) as i64
}

fn crosses(p: Spot, q: Spot, r: Spot, s: Spot) -> bool {
    // Boxes are known to meet, so stretches on one line touch as well.
    turn(p, q, r).signum() * turn(p, q, s).signum() <= 0 && turn(r, s, p).signum() * turn(r, s, q).signum() <= 0
}

/// Do two outlines touch or overlap?
pub(crate) fn meet(a: &Ring, b: &Ring) -> bool {
    if a.0.is_empty() || b.0.is_empty() { return false; }
    let (ba, bb) = (a.bounds(), b.bounds());
    if !ba.meets(&bb) { return false; }
    // Most that meet at all lie with a corner in one another, and that is soon seen.
    if a.holds(b.0[0]) || b.holds(a.0[0]) { return true; }
    for (p, q) in sides(a) {
        let e = Bounds::of(&[p, q]);
        if !e.meets(&bb) { continue; }
        for (r, s) in sides(b) {
            if e.meets(&between(r, s)) && crosses(p, q, r, s) { return true; }
        }
    }
    false
}

/// The box round two spots.
#[inline]
fn between(r: Spot, s: Spot) -> Bounds { Bounds { lo: Spot::new(r.x.min(s.x), r.y.min(s.y)), hi: Spot::new(r.x.max(s.x), r.y.max(s.y)) } }

/// Does a line touch or cross an outline, or run inside it?
pub(crate) fn line_meets(line: &Line, ring: &Ring) -> bool {
    let Some(first) = line.0.first() else { return false };
    let around = ring.bounds();
    if !line.bounds().meets(&around) { return false; }
    for w in line.0.windows(2) {
        let e = Bounds::of(w);
        if !e.meets(&around) { continue; }
        for (r, s) in sides(ring) {
            if e.meets(&between(r, s)) && crosses(w[0], w[1], r, s) { return true; }
        }
    }
    ring.holds(*first)
}

/// Does an outline cross itself anywhere?
pub(crate) fn tangled(ring: &Ring) -> bool {
    let p = &ring.0;
    let n = p.len();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let e = Bounds::of(&[a, b]);
        for j in i + 2..n {
            // The last side is next to the first.
            if i == 0 && j == n - 1 { continue; }
            let (c, d) = (p[j], p[(j + 1) % n]);
            if e.meets(&Bounds::of(&[c, d])) && crosses(a, b, c, d) { return true; }
        }
    }
    false
}

pub(crate) fn box_ring(b: &Bounds) -> Ring {
    Ring(vec![b.lo, Spot::new(b.hi.x, b.lo.y), b.hi, Spot::new(b.lo.x, b.hi.y)])
}

/// Metres from a spot to a stretch.
pub(crate) fn off_stretch_m(a: Spot, b: Spot, s: Spot) -> f64 { maths::sqrt(off_stretch_cm2(a, b, s)) / geo::CM_IN_M }

/// The square of it, in centimetres. Enough to tell which of many is the nearest.
#[inline]
fn off_stretch_cm2(a: Spot, b: Spot, s: Spot) -> f64 {
    let (dx, dy) = (b.x as f64 - a.x as f64, b.y as f64 - a.y as f64);
    let (px, py) = (s.x as f64 - a.x as f64, s.y as f64 - a.y as f64);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { ((px * dx + py * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (px - dx * t, py - dy * t);
    x * x + y * y
}

/// The nearest of some stretches. A root keeps the order of what it is taken of, so it is
/// taken once and not of each.
fn off_all_m(stretches: impl Iterator<Item = (Spot, Spot)>, s: Spot) -> f64 {
    let nearest = stretches.map(|(a, b)| off_stretch_cm2(a, b, s)).fold(f64::MAX, f64::min);
    if nearest == f64::MAX { f64::MAX } else { maths::sqrt(nearest) / geo::CM_IN_M }
}

/// Metres from a spot to the nearest place on an outline, from inside or outside.
pub(crate) fn off_edge_m(ring: &Ring, s: Spot) -> f64 {
    off_all_m(sides(ring), s)
}

/// Metres from a spot to a line.
pub(crate) fn off_line_m(line: &Line, s: Spot) -> f64 {
    match line.0.len() {
        0 => f64::MAX,
        1 => line.0[0].far(s),
        _ => off_all_m(line.0.windows(2).map(|w| (w[0], w[1])), s),
    }
}

/// Is a spot no further from a line than so many metres? The same as asking how far it is ([`off_line_m`]), but of a river that comes from beyond the hills only those stretches
/// are measured that pass near by.
pub(crate) fn is_within_m(line: &Line, s: Spot, metres: f64) -> bool {
    if line.0.len() < 2 { return off_line_m(line, s) <= metres; }
    let near = Bounds::of(&[s]).grown(metres + 1.0);
    line.0.windows(2).any(|w| Bounds::of(w).meets(&near) && off_stretch_m(w[0], w[1], s) <= metres)
}

/// How many metres of a line run inside an outline. Looked at every few metres.
pub(crate) fn line_inside_m(line: &Line, ring: &Ring) -> f64 {
    const LOOK_M: f64 = 10.0;
    let around = ring.bounds();
    let mut sum = 0.0;
    for w in line.0.windows(2) {
        if !Bounds::of(w).meets(&around) { continue; }
        let long = w[0].far(w[1]);
        let looks = (long / LOOK_M).ceil().max(1.0) as i32;
        let inside = (0..looks).filter(|i| ring.holds(w[0].toward(w[1], (*i as f64 + 0.5) / looks as f64))).count();
        sum += long * inside as f64 / looks as f64;
    }
    sum
}

// ---------------------------------------------------------------- shared borders

/// The stretches two outlines have in common, corner for corner, in the order of the
/// first. Neighbours are made with the same corners along their border, so what is not
/// found here is not shared.
pub(crate) fn shared(a: &Ring, b: &Ring) -> Vec<(Spot, Spot)> {
    if !a.bounds().meets(&b.bounds()) { return Vec::new(); }
    let mut other: Vec<(Spot, Spot)> = sides(b).map(|(p, q)| (q, p)).collect();
    other.sort_unstable();
    sides(a).filter(|e| other.binary_search(e).is_ok()).collect()
}

pub(crate) fn length_m(stretches: &[(Spot, Spot)]) -> f64 {
    stretches.iter().map(|(p, q)| p.far(*q)).sum()
}

// ---------------------------------------------------------------- common ground

/// One triangle of an outline taken apart from its first corner. Some lie outside the
/// outline and count as less than nothing, and the sum is right for any simple outline.
struct Slice { p: [[f64; 2]; 3], sign: f64, lo: [f64; 2], hi: [f64; 2] }

fn slices(ring: &Ring, from: Spot, within: &Bounds) -> Vec<Slice> {
    let m = |s: Spot| [(s.x as f64 - from.x as f64) / geo::CM_IN_M, (s.y as f64 - from.y as f64) / geo::CM_IN_M];
    let p = &ring.0;
    let mut out = Vec::with_capacity(p.len());
    for i in 1..p.len().saturating_sub(1) {
        let twice = turn(p[0], p[i], p[i + 1]);
        if twice == 0 || !Bounds::of(&[p[0], p[i], p[i + 1]]).meets(within) { continue; }
        let (a, b, c) = (m(p[0]), m(p[i]), m(p[i + 1]));
        let t = if twice > 0 { [a, b, c] } else { [a, c, b] };
        out.push(Slice {
            p: t,
            sign: twice.signum() as f64,
            lo: [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1])],
            hi: [a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1])],
        });
    }
    out
}

/// The area two triangles share, both turning left.
fn shared_by(a: &[[f64; 2]; 3], b: &[[f64; 2]; 3]) -> f64 {
    let mut poly = [[0.0f64; 2]; 9];
    poly[..3].copy_from_slice(a);
    let mut n = 3;
    for i in 0..3 {
        let (p, q) = (b[i], b[(i + 1) % 3]);
        let side = |s: [f64; 2]| (q[0] - p[0]) * (s[1] - p[1]) - (q[1] - p[1]) * (s[0] - p[0]);
        let mut out = [[0.0f64; 2]; 9];
        let mut m = 0;
        for j in 0..n {
            let (s, t) = (poly[j], poly[(j + 1) % n]);
            let (ds, dt) = (side(s), side(t));
            if ds >= 0.0 && m < 9 {
                out[m] = s;
                m += 1;
            }
            if ((ds > 0.0 && dt < 0.0) || (ds < 0.0 && dt > 0.0)) && m < 9 {
                let k = ds / (ds - dt);
                out[m] = [s[0] + (t[0] - s[0]) * k, s[1] + (t[1] - s[1]) * k];
                m += 1;
            }
        }
        if m < 3 { return 0.0; }
        poly = out;
        n = m;
    }
    let mut twice = 0.0;
    for j in 0..n {
        let (s, t) = (poly[j], poly[(j + 1) % n]);
        twice += s[0] * t[1] - t[0] * s[1];
    }
    twice.abs() / 2.0
}

/// How many square metres two outlines have in common. For any two that do not cross
/// themselves, with bays or without.
pub(crate) fn common_m2(a: &Ring, b: &Ring) -> f64 {
    if a.0.len() < 3 || b.0.len() < 3 { return 0.0; }
    let (ba, bb) = (a.bounds(), b.bounds());
    if !ba.meets(&bb) { return 0.0; }
    // Reckoned from a corner near by, so that no small difference of large numbers is lost.
    let from = bb.lo;
    let one = slices(a, from, &bb);
    let two = slices(b, from, &ba);
    let mut sum = 0.0;
    for x in &one {
        for y in &two {
            if x.lo[0] < y.hi[0] && y.lo[0] < x.hi[0] && x.lo[1] < y.hi[1] && y.lo[1] < x.hi[1] {
                sum += x.sign * y.sign * shared_by(&x.p, &y.p);
            }
        }
    }
    let turned = (a.twice_area().signum() * b.twice_area().signum()) as f64;
    (sum * turned).max(0.0)
}

// ---------------------------------------------------------------- looking about in an outline

/// Spots spread evenly inside an outline, about so many, and the square metres each
/// stands for.
pub(crate) fn strew(ring: &Ring, about: usize) -> (Vec<Spot>, f64) {
    let m2 = ring.area_m2();
    if ring.0.is_empty() || m2 <= 0.0 { return (Vec::new(), 0.0); }
    let b = ring.bounds();
    let (wide, tall) = (b.hi.x as f64 - b.lo.x as f64, b.hi.y as f64 - b.lo.y as f64);
    let mut out = Vec::with_capacity(about * 2);
    // A strip of road fills little of its box. There one walks along its sides instead.
    let thin = wide * tall / 10_000.0 > 25.0 * m2;
    if !thin {
        let step = ((maths::sqrt(m2 / about.max(1) as f64) * geo::CM_IN_M) as i32).max(20);
        let mut y = b.lo.y + step / 2;
        while y < b.hi.y {
            let mut x = b.lo.x + step / 2;
            while x < b.hi.x {
                let s = Spot::new(x, y);
                if ring.holds(s) { out.push(s); }
                // An outline as wide as the numbers reach has an end too.
                x = x.saturating_add(step);
            }
            y = y.saturating_add(step);
        }
    }
    if out.is_empty() {
        let step = (ring.round_m() / about.max(1) as f64).max(1.0);
        for (p, q) in sides(ring) {
            let n = (p.far(q) / step).ceil().max(1.0) as i32;
            out.extend((0..n).map(|i| p.toward(q, i as f64 / n as f64)));
        }
    }
    let each = m2 / out.len() as f64;
    (out, each)
}

/// A spot that is really inside, as near to the middle as is easily found.
pub(crate) fn inner_spot(ring: &Ring) -> Spot {
    // Middle of the area and not of the corners, which crowd where a border winds.
    let from = ring.0.first().copied().unwrap_or_default();
    let (mut sx, mut sy, mut sum) = (0.0f64, 0.0f64, 0.0f64);
    for (a, b) in sides(ring) {
        let t = turn(from, a, b) as f64;
        sx += t * ((a.x as f64 - from.x as f64) + (b.x as f64 - from.x as f64)) / 3.0;
        sy += t * ((a.y as f64 - from.y as f64) + (b.y as f64 - from.y as f64)) / 3.0;
        sum += t;
    }
    if sum == 0.0 { return from; }
    let middle = Spot::new((from.x as f64 + sx / sum).round() as i32, (from.y as f64 + sy / sum).round() as i32);
    if ring.holds(middle) { return middle; }
    // Bent like a horn: of the spots inside, the one with most room round it.
    let (spots, _) = strew(ring, 40);
    let mut best = (from, -1.0);
    for s in spots {
        let room = off_edge_m(ring, s);
        if room > best.1 && ring.holds(s) { best = (s, room); }
    }
    best.0
}
