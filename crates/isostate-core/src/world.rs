//! Procedural map: terrain, coast, rivers, resources and the first towns.
//!
//! All fields are row-major (H, W) grids flattened to length N = H * W; cell index
//! c = y * W + x.

use isostate_globe::m;
use crate::ndimage;
use crate::rng::{Rng, integers, random_n};

pub const NEIGH8: [(isize, isize); 8] = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];

pub const SEA: u8 = 0;
pub const LOWLAND: u8 = 1;
pub const HILLS: u8 = 2;
pub const MOUNTAINS: u8 = 3;

#[derive(Clone, Debug, Default)]
pub struct World {
    pub W: usize,
    pub H: usize,
    pub land: Vec<bool>,
    /// Height above sea level, 0..1.
    pub h: Vec<f64>,
    pub terrain: Vec<u8>,
    /// Downstream neighbour of each land cell (-1 for outlets and sea).
    pub down: Vec<i64>,
    /// Flow accumulation: number of cells draining through each cell.
    pub acc: Vec<f64>,
    pub river: Vec<bool>,
    pub navigable: Vec<bool>,
    pub coast: Vec<bool>,
    pub fertility: Vec<f64>,
    pub pasture: Vec<f64>,
    pub forest_pot: Vec<f64>,
    pub rock: Vec<f64>,
    pub clay: Vec<f64>,
    pub ore: Vec<f64>,
    pub coal: Vec<f64>,
    pub jitter: Vec<f64>,
    pub town_sites: Vec<usize>,
    pub forest0: Vec<f64>,
    /// Land (see docs/rules/land.md): the fine grid and the
    /// water of an island made by `landcells::generate_land`. None on the port's island.
    pub landform: Option<Box<crate::landcells::Landform>>,
}

/// The fields of riches the world makes, by the names a sector's card gives
/// its `field`. They are the world's words, not the content's: making more is
/// the globe's work. A sector may also work "forest", the tree cover, which the
/// state keeps and the world does not (`FOREST`).
pub const FIELDS: [&str; 7] = ["fertility", "pasture", "forest_pot", "rock", "clay", "ore", "coal"];

/// The field a sector of the woods works: the state's tree cover.
pub const FOREST: &str = "forest";

impl World {
    /// A resource field by its content name (`sector.field`), or None for a
    /// name the world does not make (one of `FIELDS`); "forest" is not a world
    /// field, the caller uses the state's tree cover for it.
    pub fn field(&self, name: &str) -> Option<&[f64]> {
        Some(match name {
            "fertility" => &self.fertility,
            "pasture" => &self.pasture,
            "forest_pot" => &self.forest_pot,
            "rock" => &self.rock,
            "clay" => &self.clay,
            "ore" => &self.ore,
            "coal" => &self.coal,
            _ => return None,
        })
    }
}

/// Refused when a game is made: a content whose sector works a field the world
/// does not make (`tree::files`).
pub fn fields_made(C: &crate::content::Content) -> Result<(), String> {
    match (0..C.NS).find(|&s| C.sector_field[s] != FOREST && !FIELDS.contains(&C.sector_field[s].as_str())) {
        Some(s) => Err(format!(
            "content: the sector {:?} works the field {:?}, which the world does not make: the world makes {} and the woods' \"{FOREST}\", the tree cover",
            C.sector_name[s],
            C.sector_field[s],
            FIELDS.join(", ")
        )),
        None => Ok(()),
    }
}

/// A total order on f64 as u64 keys, for heaps (negative values sort below positive).
pub fn ord_key(v: f64) -> u64 {
    let b = v.to_bits();
    if b >> 63 == 1 { !b } else { b | (1 << 63) }
}

/// Python's `max(H) - min(H)`-normalised fractal value noise in [0, 1]: random
/// grids upsampled with cubic splines.
pub fn smooth_noise(rng: &mut Rng, H: usize, W: usize, scale: f64, octaves: usize, persistence: f64) -> Vec<f64> {
    let mut out = vec![0.0; H * W];
    let (mut amp, mut total) = (1.0, 0.0);
    for o in 0..octaves {
        // Python's round() rounds half to even
        let step = 2usize.max((scale / m::powi(2f64, o as i32)).round_ties_even() as usize);
        let (gh, gw) = (H / step + 4, W / step + 4);
        let grid = random_n(rng, gh * gw);
        let (z, _, zw) = ndimage::zoom_cubic(&grid, gh, gw, step);
        let oy = integers(rng, step);
        let ox = integers(rng, step);
        for y in 0..H {
            for x in 0..W {
                out[y * W + x] += amp * z[(oy + y) * zw + ox + x];
            }
        }
        total += amp;
        amp *= persistence;
    }
    for v in out.iter_mut() {
        *v /= total;
    }
    let lo = out.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = out.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    out.iter().map(|v| (v - lo) / (hi - lo + 1e-12)).collect()
}

pub fn site_context(world: &World, c: usize) -> &'static str {
    let W = world.W;
    let (y, x) = (c / W, c % W);
    if world.coast[c] {
        return "coast";
    }
    if world.coal[c] > 0.2 || world.ore[c] > 0.2 {
        return "mine";
    }
    for yy in y.saturating_sub(1)..(y + 2).min(world.H) {
        for xx in x.saturating_sub(1)..(x + 2).min(W) {
            if world.river[yy * W + xx] {
                return "river";
            }
        }
    }
    if world.terrain[c] >= HILLS {
        return "hills";
    }
    "plain"
}
