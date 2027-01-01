//! What is worked out once for a region and never changes: which triangles of the land lie
//! where, how the land leans at each of its points, where its rivers run, and how deep the sea is where
//! the land was cut off.

use super::near::off_stretch;
use crate::water::Run;
use base::geo::Bounds;
use base::*;
use land::{Land, Terrain, Wet};

const BOX_CM: i64 = 100_000;

pub(crate) struct Relief {
    lo: Spot,
    wide: i64,
    tall: i64,
    starts: Vec<u32>,
    list: Vec<u32>,
    /// How far a triangle can reach from its middle, in centimetres.
    reach: i32,
    /// Metres up for each metre east and north at every point, evened out over the
    /// triangles round it. Light falls by this, so the net of the land is not seen.
    pub lean: Vec<[f32; 2]>,
    /// The box round every river, in the order of their ids.
    pub rivers: Vec<Bounds>,
    /// How each of them is drawn, in the same order.
    pub runs: Vec<Run>,
    pub rim: Rim,
}

/// The sea along the line where the land was cut out of its planet.
pub(crate) struct Rim {
    /// Each side: where it begins, and how far round the ring that is. The last is the first again.
    sides: Vec<([f64; 2], f64)>,
    /// The depth of the sea from the beginning of the ring on, summed up over each [`Rim::EACH_M`].
    sums: Vec<f64>,
}

impl Rim {
    const EACH_M: f64 = 100.0;
    /// From so deep on the sea looks the same (`watered` in `ground.wgsl`).
    const DARK_M: f64 = 15.0;
    /// Beyond the cut it goes down by a metre in so many.
    const FALLS: f64 = 130.0;

    fn of(land: &Land) -> Rim {
        let ring = &land.region.outline.0;
        let mut sides = Vec::with_capacity(ring.len() + 1);
        let mut round = 0.0;
        for (i, s) in ring.iter().enumerate() {
            let (x, y) = s.m();
            sides.push(([x, y], round));
            round += s.far(ring[(i + 1) % ring.len()]);
        }
        if let Some(first) = sides.first().copied() { sides.push((first.0, round)); }
        let mut rim = Rim { sides, sums: vec![0.0] };
        let (mut side, mut sum) = (0, 0.0);
        for k in 0..(round / Rim::EACH_M) as usize {
            let on = (k as f64 + 0.5) * Rim::EACH_M;
            while side + 2 < rim.sides.len() && rim.sides[side + 1].1 <= on { side += 1; }
            let ((a, from), (b, to)) = (rim.sides[side], rim.sides[side + 1]);
            let t = (on - from) / (to - from).max(1.0);
            let bed = land.terrain.height_at(Spot::from_m(maths::lerp(a[0], b[0], t), maths::lerp(a[1], b[1], t))).unwrap_or(0.0);
            sum += (-bed).clamp(0.0, Rim::DARK_M);
            rim.sums.push(sum);
        }
        rim
    }

    /// How deep the sea is at a spot beyond it: as deep as it is on the mean along as much of the cut as the spot is far
    /// off, and deeper further out. So it goes over evenly into the sea at the cut, and before a bay or beside a coast
    /// that runs out to it there is no ray and no ruled edge, as there would be if only the nearest spot of it counted.
    pub fn deep(&self, p: [f64; 2]) -> f64 {
        let (mut far, mut on) = (f64::MAX, 0.0);
        for w in self.sides.windows(2) {
            let (off, t) = off_stretch(w[0].0, w[1].0, p);
            if off < far { (far, on) = (off, maths::lerp(w[0].1, w[1].1, t)); }
        }
        let all = self.sums.len() - 1;
        if all == 0 || far / Rim::FALLS > Rim::DARK_M { return Rim::DARK_M + far.min(1.0e6) / Rim::FALLS; }
        // Summed up as far as a spot of the ring, which goes round and round.
        let up_to = |m: f64| {
            let k = m / Rim::EACH_M;
            let (rounds, k) = ((k / all as f64).floor(), k.rem_euclid(all as f64));
            let i = (k as usize).min(all - 1);
            rounds * self.sums[all] + maths::lerp(self.sums[i], self.sums[i + 1], k - i as f64)
        };
        let half = far.max(Rim::EACH_M / 2.0);
        (up_to(on + half) - up_to(on - half)) * Rim::EACH_M / (2.0 * half) + far / Rim::FALLS
    }
}

impl Relief {
    /// Takes a moment, and is asked for by several patches at once. It may not share its work
    /// among threads: the others wait for it on the very threads it would want.
    pub fn of(land: &Land) -> Relief {
        let t: &Terrain = &land.terrain;
        let all = t.outer.unwrap_or_else(|| Bounds::of(&t.points));
        let rim = Rim::of(land);
        let runs = crate::water::runs(land);
        let rivers = land.reaches.iter().map(|(_, r)| r.line.bounds().grown(r.wide_m as f64)).collect();
        if t.triangles.is_empty() || all.lo.x > all.hi.x {
            return Relief { lo: Spot::default(), wide: 0, tall: 0, starts: vec![0], list: Vec::new(), reach: 0, lean: vec![[0.0; 2]; t.points.len()], rivers, runs, rim };
        }
        let wide = (all.hi.x as i64 - all.lo.x as i64) / BOX_CM + 1;
        let tall = (all.hi.y as i64 - all.lo.y as i64) / BOX_CM + 1;
        let found: Vec<(u32, i32)> = t
            .triangles
            .iter()
            .map(|c| {
                let p = c.map(|c| t.points[c as usize]);
                let m = middle(p);
                let far = p.iter().map(|s| (s.x - m.x).abs().max((s.y - m.y).abs())).max().unwrap_or(0);
                let x = ((m.x as i64 - all.lo.x as i64) / BOX_CM).clamp(0, wide - 1);
                let y = ((m.y as i64 - all.lo.y as i64) / BOX_CM).clamp(0, tall - 1);
                ((y * wide + x) as u32, far)
            })
            .collect();
        let mut starts = vec![0u32; (wide * tall) as usize + 1];
        for (b, _) in &found { starts[*b as usize + 1] += 1; }
        for i in 1..starts.len() { starts[i] += starts[i - 1]; }
        let mut next = starts.clone();
        let mut list = vec![0u32; found.len()];
        for (i, (b, _)) in found.iter().enumerate() {
            let at = &mut next[*b as usize];
            list[*at as usize] = i as u32;
            *at += 1;
        }
        let reach = found.iter().map(|f| f.1).max().unwrap_or(0);

        let mut sum = vec![[0.0f32; 3]; t.points.len()];
        for (i, c) in t.triangles.iter().enumerate() {
            let [a, b, d] = c.map(|c| t.points[c as usize].m());
            let m2 = (((b.0 - a.0) * (d.1 - a.1) - (d.0 - a.0) * (b.1 - a.1)) / 2.0) as f32;
            let [x, y] = t.leans(i);
            for c in c {
                let s = &mut sum[*c as usize];
                s[0] += x as f32 * m2;
                s[1] += y as f32 * m2;
                s[2] += m2;
            }
        }
        let lean = sum.into_iter().map(|s| if s[2] > 0.0 { [s[0] / s[2], s[1] / s[2]] } else { [0.0; 2] }).collect();
        Relief { lo: all.lo, wide, tall, starts, list, reach, lean, rivers, runs, rim }
    }

    /// The triangles of the land that touch a box, in the order the land has them.
    pub fn triangles_in(&self, t: &Terrain, around: &Bounds) -> Vec<u32> {
        if self.wide == 0 { return Vec::new(); }
        let cell = |v: i64, lo: i32, most: i64| ((v - lo as i64).div_euclid(BOX_CM)).clamp(0, most - 1);
        let r = self.reach as i64;
        let (x0, x1) = (cell(around.lo.x as i64 - r, self.lo.x, self.wide), cell(around.hi.x as i64 + r, self.lo.x, self.wide));
        let (y0, y1) = (cell(around.lo.y as i64 - r, self.lo.y, self.tall), cell(around.hi.y as i64 + r, self.lo.y, self.tall));
        let mut out = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let b = (y * self.wide + x) as usize;
                let these = &self.list[self.starts[b] as usize..self.starts[b + 1] as usize];
                out.extend(these.iter().filter(|i| Bounds::of(&t.triangles[**i as usize].map(|c| t.points[c as usize])).meets(around)));
            }
        }
        out.sort_unstable();
        out
    }
}

pub(crate) fn middle(p: [Spot; 3]) -> Spot {
    Spot::new(
        (p.iter().map(|s| s.x as i64).sum::<i64>().div_euclid(3)) as i32,
        (p.iter().map(|s| s.y as i64).sum::<i64>().div_euclid(3)) as i32,
    )
}

/// How much each corner of a triangle of the land counts at a spot. They add up to 1.
pub(crate) fn weights(t: &Terrain, triangle: u32, at: Spot) -> [f64; 3] {
    let [a, b, c] = t.triangles[triangle as usize].map(|c| t.points[c as usize]);
    let all = c.side(a, b) as f64;
    if all == 0.0 { return [1.0, 0.0, 0.0]; }
    let wa = at.side(b, c) as f64 / all;
    let wb = at.side(c, a) as f64 / all;
    [wa, wb, 1.0 - wa - wb]
}

/// Open water whose bed a triangle of the land touches: how high it stands, and which lake
/// it is unless it is the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Basin { pub level: f64, pub lake: Option<LakeId> }

pub(crate) fn basin(land: &Land, triangle: u32) -> Option<Basin> {
    let t = &land.terrain;
    t.triangles[triangle as usize].iter().find_map(|c| match t.water[*c as usize] {
        Wet::Sea => Some(Basin { level: 0.0, lake: None }),
        Wet::Lake(l) => land.lakes.get(l).map(|p| Basin { level: p.level_m as f64, lake: Some(l) }),
        _ => None,
    })
}
