//! The kind of ground at a spot of the land (`living::Site`), read from the land's shape: what a
//! plant of the catalogue asks of the ground besides the climate (Lexi, 4 December 2026: the
//! flora of Örnsköldsvik, where the Scots pine holds the dry rock and the spruce the fresh slopes
//! below it, the grey alder the shores and the dwarf shrubs the mires).
//!
//! It reads only what the new land keeps of every spot (`newland::Laid`): its metres above the
//! sea, its marsh and its shores. So it will read the globe's land as it reads the showcase's,
//! once the globe is laid as land. In turn:
//!
//! - under water, or in a river: no ground;
//! - marsh: wet;
//! - within `SHORE` of the sea, a lake or a river: the shore;
//! - steeper than `ROCK_GRADE`, or standing `ROCK_RISE` over the land round it (a summit or a
//!   crest, whose soil the weather has taken): rock;
//! - steeper than `DRY_GRADE`, or standing `DRY_RISE` over the land round it: dry;
//! - lying `MOIST_FALL` under the land round it, or near the water, or on a river's valley
//!   floor, or near the sea and low enough that the highest tides reach it (`TIDE_REACH`): moist;
//! - else fresh, the ordinary ground of a slope.
//!
//! "The land round it" is the mean of the ground `AROUND` off, eight ways: what a hollow lies
//! under and a crest stands over. Where one of the eight falls on the sea it is the water's face
//! that counts, not the sea's floor: a bank stands over the water beside it, and a delta's land,
//! a few metres up between channels ten metres deep, is no crest (the Sundarbans, Lexi, 7
//! December 2026). The measures are set for the showcase's Örnsköldsvik, whose
//! hills stand some 50 to 450 m (wilds.rs's test says what share of its land each kind of ground
//! comes to); land of a steeper or a gentler lie, as the globe's will be, may want them set again.
//!
//! Where a river waters its floodplain the year round in a dry land (`living::Place::floods`:
//! Cairo's Nile; Lexi, 7 December 2026), the floodplain and the land off it are told apart first,
//! for that is what the ground is there: on the floodplain (`FLOODED`), the marsh wet, the shores,
//! and else moist ground but for its rock, watered all of it (`living::watered`); off it the
//! desert, rock, dry or fresh by its lie, its hollows and its banks no moister for the water
//! below them, which never reaches them.
//!
//! Where a place's waters rise over its land in a season (`living::Place::rises`: the Rio Negro's
//! and the Solimões' at Manaus, some ten metres from November to June; Lexi, 8 December 2026),
//! the land lower than they stand at their highest is under them for weeks or months of the year:
//! wet ground, the flooded forest's, but for its shores, the banks along the low water.

use crate::living::{Site, Waters};
use crate::world::{self, grid_at, Ground};

/// How near the water a spot is the shore, in cells (100 m).
pub const SHORE: f32 = 0.05;
/// How far off the land round a spot is read, in cells (800 m).
pub const AROUND: f32 = 0.4;
/// Rock: steeper than this (a rise of one in five), or standing this many metres over the land
/// round it.
pub const ROCK_GRADE: f32 = 0.22;
pub const ROCK_RISE: f32 = 18.0;
/// Dry ground: steeper than this (one in twelve), or standing this many metres over the land
/// round it.
pub const DRY_GRADE: f32 = 0.08;
pub const DRY_RISE: f32 = 3.0;
/// Moist ground: lying this many metres under the land round it, or this near the water (in
/// cells: 300 m).
pub const MOIST_FALL: f32 = 6.0;
pub const MOIST_WATER: f32 = 0.15;
/// Moist ground too: as near the sea as `MOIST_WATER` and lying less than this many metres over
/// it, the land the spring tides and the storms' flood (a delta's: the Sundarbans' floor, one to
/// two metres up, goes under them for a few hundred metres back from its channels; Lexi, 7
/// December 2026). A rocky coast's land, standing higher, is no moister for the sea beside it.
pub const TIDE_REACH: f32 = 3.0;
/// Of a river's floodplain, where the river waters it (`living::Place::floods`): as much of the
/// land about the spot as this is the floodplain's (`world::flood_at`, read between its nodes), so
/// that its shores, out to where the water's edge is drawn between a node of it and the river's,
/// are of it.
pub const FLOODED: f32 = 0.2;

/// The metres of a cell's side.
const CELL_M: f32 = 2000.0;

/// The kind of ground at a spot of the map (in cells), or none where there is no ground (under
/// the sea or a lake, in a river) or the land keeps no metres (the old island's); `waters`, what
/// the waters of the place the spot is of do to its land (`living::Place::waters`): where its
/// river waters its floodplain (`living::Place::floods`) the spot is the floodplain's or the
/// desert's, and where they rise over it in a season (`living::Place::rises`) it is wet under them
/// (the module's note).
pub fn site_at(g: &Ground, x: f32, z: f32, waters: Waters) -> Option<Site> {
    let laid = g.laid.as_ref()?;
    if laid.metres.len() != g.gw * g.gh || world::height_at(g, x, z) <= 0.0 {
        return None;
    }
    let sea = laid.sea_shore.at(x, z);
    let water = world::water_dist(g, x, z);
    if sea <= 0.0 || water <= 0.01 {
        return None;
    }
    if grid_at(&laid.marsh, g.gw, g.gh, x, z) > 0.5 {
        return Some(Site::Wet);
    }
    if waters.rises > 0.0 && grid_at(&laid.metres, g.gw, g.gh, x, z) < waters.rises {
        return Some(if sea < SHORE || water < SHORE { Site::Shore } else { Site::Wet });
    }
    if waters.floods {
        let (grade, rise) = shape(g, x, z);
        let flooded = world::flood_at(g, x, z) > FLOODED;
        return Some(if flooded && (sea < SHORE || water < SHORE) {
            Site::Shore
        } else if grade > ROCK_GRADE || rise > ROCK_RISE {
            Site::Rock
        } else if flooded {
            Site::Moist
        } else if grade > DRY_GRADE || rise > DRY_RISE {
            Site::Dry
        } else {
            Site::Fresh
        });
    }
    if sea < SHORE || water < SHORE {
        return Some(Site::Shore);
    }
    let (grade, rise) = shape(g, x, z);
    let tidal = sea < MOIST_WATER && grid_at(&laid.metres, g.gw, g.gh, x, z) < TIDE_REACH;
    Some(if grade > ROCK_GRADE || rise > ROCK_RISE {
        Site::Rock
    } else if grade > DRY_GRADE || rise > DRY_RISE {
        Site::Dry
    } else if rise < -MOIST_FALL || water < MOIST_WATER || world::flood_at(g, x, z) > 0.4 || tidal {
        Site::Moist
    } else {
        Site::Fresh
    })
}

/// How many metres a spot of the map (in cells) stands over the sea, as the land keeps them
/// between its nodes; nought where it keeps none (the old island's).
pub fn metres_at(g: &Ground, x: f32, z: f32) -> f32 {
    match g.laid.as_ref() {
        Some(laid) if laid.metres.len() == g.gw * g.gh => grid_at(&laid.metres, g.gw, g.gh, x, z),
        _ => 0.0,
    }
}

/// The lie of the land at a spot: how steep it is (metres up for each metre along, over 100 m
/// either side) and how many metres it stands over the land round it (under nought: lies under),
/// the sea round it counted at its face.
pub fn shape(g: &Ground, x: f32, z: f32) -> (f32, f32) {
    let Some(laid) = g.laid.as_ref() else { return (0.0, 0.0) };
    let m = |x: f32, z: f32| grid_at(&laid.metres, g.gw, g.gh, x, z);
    let d = 0.05;
    let (dx, dz) = (m(x + d, z) - m(x - d, z), m(x, z + d) - m(x, z - d));
    let grade = dx.hypot(dz) / (2.0 * d * CELL_M);
    let round: f32 = (0..8)
        .map(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            m(x + AROUND * a.cos(), z + AROUND * a.sin()).max(0.0)
        })
        .sum::<f32>()
        / 8.0;
    (grade, m(x, z) - round)
}

/// The air's lapse rate: degrees colder for each metre up (6.5 °C a kilometre, the standard
/// atmosphere's).
pub const LAPSE: f32 = 0.0065;
/// How much colder than the slopes round them the hollows keep, and the mires more (the cold air
/// drains down into them on a still night, and a mire's snow and ice lie late), in degrees.
pub const HOLLOW_COLD: f32 = 1.0;
pub const MIRE_COLD: f32 = 1.5;

/// How many degrees colder than the place's own months a spot of its land is: its height over
/// where the months were kept (`station`, metres), at the lapse rate, and more in the hollows and
/// mires. Under nought where it is warmer (lower).
pub fn cold_at(g: &Ground, x: f32, z: f32, site: Option<Site>, station: f32) -> f32 {
    let Some(laid) = g.laid.as_ref() else { return 0.0 };
    let m = grid_at(&laid.metres, g.gw, g.gh, x, z).max(0.0);
    LAPSE * (m - station)
        + match site {
            Some(Site::Moist) => HOLLOW_COLD,
            Some(Site::Wet) => MIRE_COLD,
            _ => 0.0,
        }
}

/// Texels of a `SiteGrid` to a cell's side (250 m each).
pub const PER_CELL: usize = 8;
/// The kinds of ground over the map, as the ground's shader reads them (terrain.wesl
/// `conditions_ground`, conditions.rs): a texel to every eighth of a cell, each of four numbers: how
/// dry the ground is (fresh 0, dry a half, rock 1), how much of it is moist, how much is the
/// shore, and how many degrees colder than its place's months it is (`cold_at`). Each is the mean
/// of four spots inside the texel, softened over its neighbours, and the shader reads between
/// texels, so one kind goes into the next over a texel or two. They are kept as half floats and
/// not bytes: read between texels, a byte's steps of a sixteenth of a degree drew the snow's edge
/// in the texels' squares. The wet ground is the marsh's, which the ground's mesh carries itself.
/// Worked out only over the land that asks (the showcase's real places'); fresh, and as cold as
/// the months, elsewhere. Empty where there is no such land.
#[derive(Clone, Debug, Default)]
pub struct SiteGrid {
    pub w: usize,
    pub h: usize,
    pub texels: Vec<[f32; 4]>,
}

impl SiteGrid {
    /// The kinds of ground over a map of `w` by `h` cells, worked out over each box of it (in
    /// cells, from the first corner to the far one) as the land of a place whose months were kept
    /// so many metres up and whose waters do what they do to its land (`site_at`; the first box a
    /// texel is in), and fresh where no box is. The wet ground under the waters that rise over the
    /// land in a season (`living::Place::rises`), which is no marsh's, is counted moist: the
    /// ground they leave, damp and dark with their silt.
    pub fn over_map(g: &Ground, w: usize, h: usize, boxes: &[([f32; 2], [f32; 2], f32, Waters)]) -> SiteGrid {
        use rayon::prelude::*;
        if boxes.is_empty() {
            return SiteGrid::default();
        }
        let (w, h) = (w * PER_CELL, h * PER_CELL);
        let step = 1.0 / PER_CELL as f32;
        let raw: Vec<[f32; 4]> = (0..w * h)
            .into_par_iter()
            .map(|k| {
                let (i, j) = (k % w, k / w);
                let (x0, z0) = (i as f32 * step, j as f32 * step);
                let Some(&(_, _, station, waters)) = boxes.iter().find(|(lo, hi, _, _)| x0 + step > lo[0] && z0 + step > lo[1] && x0 < hi[0] && z0 < hi[1]) else {
                    return [0.0; 4];
                };
                let (mut dry, mut moist, mut shore, mut cold, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
                for (a, b) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (x, z) = (x0 + a * step, z0 + b * step);
                    let site = site_at(g, x, z, waters);
                    cold += cold_at(g, x, z, site, station);
                    n += 1.0;
                    match site {
                        Some(Site::Rock) => dry += 1.0,
                        Some(Site::Dry) => dry += 0.5,
                        Some(Site::Moist) => moist += 1.0,
                        Some(Site::Wet) if !g.laid.as_ref().is_some_and(|l| grid_at(&l.marsh, g.gw, g.gh, x, z) > 0.5) => moist += 1.0,
                        Some(Site::Shore) | None => shore += 1.0,
                        _ => {}
                    }
                }
                [dry / n, moist / n, shore / n, cold / n]
            })
            .collect();
        // each kind softened over its neighbours, and the cold over more of them, so that where
        // the snow ends follows the land and not the texels' squares
        let texels = blur(&blur(&raw, w, h, [1, 1, 1, 2]), w, h, [0, 0, 0, 2]);
        SiteGrid { w, h, texels }
    }

    /// The four numbers at a spot of the map (in cells), read between texels as the shader reads
    /// them; nought where there are none.
    #[allow(dead_code)]
    pub fn at(&self, x: f32, z: f32) -> [f32; 4] {
        if self.texels.is_empty() {
            return [0.0; 4];
        }
        let (u, v) = (x * PER_CELL as f32 - 0.5, z * PER_CELL as f32 - 0.5);
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let t = |a: f32, b: f32| self.texels[(b.clamp(0.0, self.h as f32 - 1.0) as usize) * self.w + a.clamp(0.0, self.w as f32 - 1.0) as usize];
        let (p, q, r, s) = (t(i, j), t(i + 1.0, j), t(i, j + 1.0), t(i + 1.0, j + 1.0));
        std::array::from_fn(|c| (p[c] * (1.0 - fu) + q[c] * fu) * (1.0 - fv) + (r[c] * (1.0 - fu) + s[c] * fu) * fv)
    }
}

/// A number as a half float's bits (IEEE 754 binary16), for a texture: rounded toward nought,
/// the smallest flushed to nought and the largest to infinity.
pub fn half_bits(v: f32) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xff) as i32 - 127 + 15;
    if v.is_nan() {
        return 0x7e00;
    }
    if exp <= 0 {
        return sign;
    }
    if exp >= 31 {
        return sign | 0x7c00;
    }
    sign | ((exp as u16) << 10) | ((b & 0x7f_ffff) >> 13) as u16
}

/// Each of a grid's four numbers the mean of those within its reach of it (a square of texels
/// `reach` either way, cut at the edges), a reach for each.
fn blur(v: &[[f32; 4]], w: usize, h: usize, reach: [usize; 4]) -> Vec<[f32; 4]> {
    (0..w * h)
        .map(|k| {
            let (i, j) = (k % w, k / w);
            std::array::from_fn(|c| {
                let r = reach[c];
                let (mut sum, mut n) = (0.0, 0.0);
                for b in j.saturating_sub(r)..(j + r + 1).min(h) {
                    for a in i.saturating_sub(r)..(i + r + 1).min(w) {
                        sum += v[b * w + a][c];
                        n += 1.0;
                    }
                }
                sum / n
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_float_is_what_it_should_be() {
        assert_eq!(half_bits(0.0), 0);
        assert_eq!(half_bits(1.0), 0x3c00);
        assert_eq!(half_bits(-2.0), 0xc000);
        assert_eq!(half_bits(0.5), 0x3800);
        assert_eq!(half_bits(65504.0), 0x7bff);
        assert_eq!(half_bits(1e6), 0x7c00);
        // a tenth of a degree is kept to a thousandth or so
        let back = |h: u16| {
            let e = ((h >> 10) & 0x1f) as i32 - 15;
            let m = 1.0 + (h & 0x3ff) as f32 / 1024.0;
            m * 2f32.powi(e)
        };
        for v in [0.1, 2.3, 7.77, 11.9] {
            assert!((back(half_bits(v)) - v).abs() < v * 1e-3, "{v}");
        }
    }
}
