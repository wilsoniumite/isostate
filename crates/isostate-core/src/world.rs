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
    /// The grounds the mines dig (goods.md, piece 4): for each ground the
    /// region holds, its field, 0 to 1 a square (`globeland::build`). A ground
    /// the region holds none of has no field here, and its mines dig nothing.
    pub ores: Vec<OreField>,
    /// The crops (goods.md, piece 5): for each crop of the table
    /// (`isostate_matter::crop_climate`), in its order, its field, 0 to 1 a
    /// square: how well the square's year fits it, times its soil, its slope
    /// and its silt (`landcells`). The farm's grain reads `fertility`, the
    /// best of the cereals; a crop of its own (cotton, flax, hemp) is worked
    /// by a sector whose card names the crop as its field.
    pub crops: Vec<CropField>,
    /// The fish the water by each land square holds unfished, against
    /// `fish::FULL_T`, a straight shore's (`fish::field`): the field the boats
    /// work (`FISH`).
    pub fish: Vec<f64>,
    pub jitter: Vec<f64>,
    pub town_sites: Vec<usize>,
    pub forest0: Vec<f64>,
    /// Land (see docs/rules/land.md): the fine grid and the
    /// water of an island made by `landcells::generate_land`. None on the port's island.
    pub landform: Option<Box<crate::landcells::Landform>>,
}

/// One ground's field (`World::ores`): its deposits within a working's reach,
/// square by square, 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OreField {
    pub ground: String,
    pub field: Vec<f64>,
}

/// One crop's field (`World::crops`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CropField {
    pub crop: String,
    pub field: Vec<f64>,
}

/// Whether a field's name is a crop of the table (`isostate_matter::crop_climate`).
pub fn is_crop(name: &str) -> bool {
    isostate_matter::crop_climate::crop(name).is_some()
}

/// The fields of the land the world makes, by the names a sector's card gives
/// its `field`. They are the world's words, not the content's: making more is
/// the globe's work. A sector may also work "forest", the tree cover, which the
/// state keeps and the world does not (`FOREST`), or a ground of matter's crust
/// (`isostate_matter::crust::grounds`: "coal", "iron", "copper" and the rest),
/// whose deposits the region's planet lays (`World::ores`).
pub const FIELDS: [&str; 5] = ["fertility", "pasture", "forest_pot", "rock", "clay"];

/// The iron ore's field was called "ore" before the grounds came (goods.md,
/// piece 4); a card or a record that says "ore" means the ground "iron".
pub const IRON: &str = "iron";

/// The ground a field's name means: "ore" is iron's old name.
pub fn ground_of(name: &str) -> &str {
    if name == "ore" { IRON } else { name }
}

/// The grounds a record keeps beside its static fields (`record::field_names`):
/// every ground but coal and iron, which it keeps as "coal" and "ore".
pub fn grounds_kept() -> Vec<String> {
    isostate_matter::crust::grounds().into_iter().filter(|g| g != "coal" && g != IRON).collect()
}

/// The fields of the land beside its grounds that a record keeps by name
/// (`record::field_names`): every crop of the table, and the fish.
pub fn land_fields_kept() -> Vec<String> {
    isostate_matter::crop_climate::crops().iter().map(|c| c.key.clone()).chain([FISH.to_string()]).collect()
}

/// Whether a field's name is a ground the mines dig.
pub fn is_ground(name: &str) -> bool {
    let g = ground_of(name);
    isostate_matter::crust::deposit_types().iter().any(|t| t.ground == g)
}

/// The field a sector of the woods works: the state's tree cover.
pub const FOREST: &str = "forest";

/// The field the boats work: the fish the water holds, which the state keeps
/// and the catch draws down (`fish.rs`).
pub const FISH: &str = "fish";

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
            FISH => &self.fish,
            _ if is_crop(name) => return self.crop_field(name),
            _ => return self.ore_field(name),
        })
    }

    /// A crop's field, if the land has one (every land the globe lays does).
    pub fn crop_field(&self, crop: &str) -> Option<&[f64]> {
        self.crops.iter().find(|o| o.crop == crop).map(|o| o.field.as_slice())
    }

    /// A ground's field, if the region holds any of it ("ore" is iron).
    pub fn ore_field(&self, ground: &str) -> Option<&[f64]> {
        let g = ground_of(ground);
        self.ores.iter().find(|o| o.ground == g).map(|o| o.field.as_slice())
    }

    /// A ground's field on square c, 0 where the region holds none.
    pub fn ore_at(&self, ground: &str, c: usize) -> f64 {
        self.ore_field(ground).map_or(0.0, |f| f[c])
    }

    /// A ground's field, every square 0 where the region holds none.
    pub fn ore_or_zero(&self, ground: &str) -> Vec<f64> {
        self.ore_field(ground).map_or_else(|| vec![0.0; self.W * self.H], <[f64]>::to_vec)
    }

    /// A ground's field to change, made empty (every square 0) if the region held none.
    pub fn ore_field_mut(&mut self, ground: &str) -> &mut Vec<f64> {
        let g = ground_of(ground);
        let n = self.W * self.H;
        match self.ores.iter().position(|o| o.ground == g) {
            Some(i) => &mut self.ores[i].field,
            None => {
                self.ores.push(OreField { ground: g.to_string(), field: vec![0.0; n] });
                &mut self.ores.last_mut().unwrap().field
            }
        }
    }
}

/// Refused when a game is made: a content whose sector works a field the world
/// does not make (`tree::files`).
pub fn fields_made(C: &crate::content::Content) -> Result<(), String> {
    match (0..C.NS).find(|&s| C.sector_field[s] != FOREST && !FIELDS.contains(&C.sector_field[s].as_str()) && !is_ground(&C.sector_field[s]) && !is_crop(&C.sector_field[s]) && C.sector_field[s] != FISH) {
        Some(s) => Err(format!(
            "content: the sector {:?} works the field {:?}, which the world does not make: the world makes {}, the woods' \"{FOREST}\", the tree cover, the crops of data/crop_climate.toml, the water's \"{FISH}\", and the grounds of data/deposits.toml",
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
    if world.ore_at("coal", c) > 0.2 || world.ore_at(IRON, c) > 0.2 {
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
