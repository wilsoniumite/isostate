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
//!   floor: moist;
//! - else fresh, the ordinary ground of a slope.
//!
//! "The land round it" is the mean of the ground `AROUND` off, eight ways: what a hollow lies
//! under and a crest stands over. The measures are set for the showcase's Örnsköldsvik, whose
//! hills stand some 50 to 450 m (wilds.rs's test says what share of its land each kind of ground
//! comes to); land of a steeper or a gentler lie, as the globe's will be, may want them set again.

use crate::living::Site;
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

/// The metres of a cell's side.
const CELL_M: f32 = 2000.0;

/// The kind of ground at a spot of the map (in cells), or none where there is no ground (under
/// the sea or a lake, in a river) or the land keeps no metres (the old island's).
pub fn site_at(g: &Ground, x: f32, z: f32) -> Option<Site> {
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
    if sea < SHORE || water < SHORE {
        return Some(Site::Shore);
    }
    let (grade, rise) = shape(g, x, z);
    Some(if grade > ROCK_GRADE || rise > ROCK_RISE {
        Site::Rock
    } else if grade > DRY_GRADE || rise > DRY_RISE {
        Site::Dry
    } else if rise < -MOIST_FALL || water < MOIST_WATER || world::flood_at(g, x, z) > 0.4 {
        Site::Moist
    } else {
        Site::Fresh
    })
}

/// The lie of the land at a spot: how steep it is (metres up for each metre along, over 100 m
/// either side) and how many metres it stands over the land round it (under nought: lies under).
pub fn shape(g: &Ground, x: f32, z: f32) -> (f32, f32) {
    let Some(laid) = g.laid.as_ref() else { return (0.0, 0.0) };
    let m = |x: f32, z: f32| grid_at(&laid.metres, g.gw, g.gh, x, z);
    let d = 0.05;
    let (dx, dz) = (m(x + d, z) - m(x - d, z), m(x, z + d) - m(x, z - d));
    let grade = dx.hypot(dz) / (2.0 * d * CELL_M);
    let round: f32 = (0..8)
        .map(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            m(x + AROUND * a.cos(), z + AROUND * a.sin())
        })
        .sum::<f32>()
        / 8.0;
    (grade, m(x, z) - round)
}
