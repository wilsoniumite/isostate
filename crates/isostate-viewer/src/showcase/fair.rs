//! The fair: everything the game can draw, set out on the showcase island's
//! `D` ground.
//!
//! Along its top a row of swatches, a cell of each kind of ground (`SWATCHES`),
//! and the depot, where the carts, the boats and the trains stand still. Below,
//! every contact sheet of the lab (`isostate_gen::sheets::SHEETS`) laid out as
//! a block of its cells, rows and columns as the sheet has them, each cell as
//! wide as what it holds or as its label at the closest the camera comes, and
//! the blocks gathered into districts (`DISTRICTS`) by what they show. A sheet
//! added to the generators, as city parks would be, comes to the fair by
//! itself, in the district its name puts it in (or in "Other things").
//!
//! Each block stands on a plinth of the ground its sheet asks for, as in the
//! lab's pictures, and nothing the island would scatter (trees, hedges,
//! farms) grows on it (`clear`). The layout is worked out from the cells as
//! drawn far off, which are the quickest to make; nearer, the same cells take
//! the same room.

use bevy::math::Vec2;
use isostate_gen::houses::Detail;
use isostate_gen::sheets::{Land, SHEETS};
use isostate_gen::Palette;

use super::Map;
use crate::scatter::Slots;
use crate::world::{CLAYPIT, COALMINE, DERELICT, FARM, HEATH, IRONMINE, PASTURE, QUARRY, URBAN, WOOD, WORKS};

/// The districts, by the sheets' names: a name, or the start of names where it ends in "-".
pub const DISTRICTS: &[(&str, &[&str])] = &[
    ("Houses", &["cottages", "cottages-eras", "townhouses", "townhouses-eras", "terraces", "terraces-slope", "villas", "house-backs", "house-levels", "roofs"]),
    ("Streets and market places", &["street", "street-play", "street-far", "streets-", "market", "market-play"]),
    ("Landmarks, railway, bridges and fences", &["landmarks", "railway", "bridges", "fences"]),
    ("Farms, pits, trees and heath", &["farmsteads", "pits", "trees", "woods", "heath"]),
    ("What a seed changes", &["seeds-"]),
    ("The new forms after 1900", &["forms", "forms-"]),
    ("Works", &["works-"]),
    ("Works on their plots", &["sites-", "site-"]),
];
/// Where a sheet no district names goes.
pub const OTHER: &str = "Other things";
/// Sheets left out: the lab's comparison of every generator at each level, which the fair shows
/// by itself as the camera comes near and goes away.
pub const LEFT_OUT: &[&str] = &["scale"];

/// The swatches of ground: a cell of each kind, and what it is called.
pub const SWATCHES: &[(u8, bool, &str)] = &[
    (FARM, false, "Arable fields"),
    (PASTURE, false, "Pasture"),
    (WOOD, false, "Woods"),
    (HEATH, false, "Heath and moor"),
    (PASTURE, true, "Marsh"),
    (QUARRY, false, "A quarry"),
    (CLAYPIT, false, "A clay pit"),
    (IRONMINE, false, "An iron mine"),
    (COALMINE, false, "A colliery"),
    (WORKS, false, "A works' yard"),
    (URBAN, false, "Town ground"),
    (DERELICT, false, "Derelict ground"),
];

/// Room between the cells of a row, between rows, under a block's title, between blocks and
/// between districts, in cells (a cell is 2 km).
const GAP: f32 = 0.025;
const ROW_GAP: f32 = 0.03;
const TITLE: f32 = 0.07;
const BLOCK_GAP: f32 = 0.18;
const DISTRICT_GAP: f32 = 0.5;
/// The depot's size, in cells.
pub const DEPOT: Vec2 = Vec2::new(0.62, 0.22);

/// One cell of a sheet where it stands at the fair.
#[derive(Clone, Debug)]
pub struct Slot {
    pub row: usize,
    pub col: usize,
    /// where the cell's own origin stands, in cells
    pub origin: Vec2,
    /// the room it is given
    pub lo: Vec2,
    pub hi: Vec2,
    /// where its label hangs: under the middle of its front
    pub label_at: Vec2,
    pub label: String,
}

/// A sheet set out.
#[derive(Clone, Debug)]
pub struct Block {
    /// the sheet, by its place in `SHEETS`
    pub sheet: usize,
    /// the district it is in, by its place in `Fair::districts`
    #[allow(dead_code)]
    pub district: usize,
    pub lo: Vec2,
    pub hi: Vec2,
    pub slots: Vec<Slot>,
}

impl Block {
    pub fn middle(&self) -> Vec2 {
        (self.lo + self.hi) * 0.5
    }

    pub fn land(&self) -> Land {
        SHEETS[self.sheet].land
    }
}

#[derive(Clone, Debug)]
pub struct District {
    pub name: String,
    pub lo: Vec2,
    pub hi: Vec2,
}

/// A swatch: the cell, its ground, whether it is marsh, and its name.
#[derive(Clone, Debug)]
pub struct Swatch {
    pub cell: usize,
    pub class: u8,
    pub marsh: bool,
    pub name: &'static str,
}

/// The fair, laid out.
#[derive(Clone, Debug, Default)]
pub struct Fair {
    pub districts: Vec<District>,
    pub blocks: Vec<Block>,
    pub swatches: Vec<Swatch>,
    /// the depot's ground, in cells
    pub depot: (Vec2, Vec2),
    /// the `D` ground's box, in cells
    pub ground: (Vec2, Vec2),
}

/// The sheets shown, by their places in `SHEETS`.
pub fn sheets() -> Vec<usize> {
    (0..SHEETS.len()).filter(|&i| !LEFT_OUT.contains(&SHEETS[i].name)).collect()
}

/// The district a sheet goes in, by its place in `DISTRICTS` (`DISTRICTS.len()` for `OTHER`).
pub fn district_of(name: &str) -> usize {
    DISTRICTS.iter().position(|(_, names)| names.iter().any(|n| if n.ends_with('-') { name.starts_with(n) } else { *n == name })).unwrap_or(DISTRICTS.len())
}

/// Pixels to a cell of the map at the closest the camera comes, on a window 1000 high.
fn px_per_cell_close() -> f32 {
    1000.0 / (2.0 * crate::shots::CLOSE_DIST * (crate::FOV_DEG.to_radians() * 0.5).tan())
}

/// A sheet's cells laid out as a block with its top left at the origin: its slots and its size.
pub fn lay_block(cells: &[Vec<isostate_gen::sheets::Cell>]) -> (Vec<Slot>, Vec2) {
    let ppu = px_per_cell_close();
    let mut slots = Vec::new();
    let mut z = TITLE;
    let mut wide = 0.0f32;
    for (row, cells) in cells.iter().enumerate() {
        let boxes: Vec<_> = cells.iter().map(|c| c.model.bounds().unwrap_or_default()).collect();
        let deep = boxes.iter().map(|(lo, hi)| hi.z - lo.z).fold(0.0f32, f32::max);
        let label_deep = cells.iter().map(|c| crate::lab::layout_label_size(&c.label).1 / ppu).fold(0.0f32, f32::max);
        let row_deep = deep + 0.01 + label_deep + ROW_GAP;
        let mut x = 0.0;
        for (col, (c, (lo, hi))) in cells.iter().zip(&boxes).enumerate() {
            let w = (hi.x - lo.x).max(0.01).max(crate::lab::layout_label_size(&c.label).0 / ppu) + GAP;
            let origin = Vec2::new(x + w * 0.5 - (lo.x + hi.x) * 0.5, z - lo.z);
            slots.push(Slot { row, col, origin, lo: Vec2::new(x, z), hi: Vec2::new(x + w, z + row_deep), label_at: Vec2::new(x + w * 0.5, z + deep + 0.01), label: c.label.clone() });
            x += w;
        }
        wide = wide.max(x);
        z += row_deep;
    }
    (slots, Vec2::new(wide, z))
}

/// Lay the fair out on the map's `D` ground.
pub fn plan(m: &Map, palette: &Palette) -> Fair {
    // the D ground's box, in cells
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for (k, &c) in m.at.iter().enumerate() {
        if c == 'D' {
            let p = Vec2::new((k % m.fw) as f32, (k / m.fw) as f32) / 4.0;
            lo = lo.min(p);
            hi = hi.max(p + 0.25);
        }
    }
    if lo.x > hi.x {
        return Fair::default();
    }
    // the swatches along the top, a whole cell each, and the depot beside them
    let (cx0, cy0) = (lo.x.ceil() as usize, lo.y.ceil() as usize);
    let swatches = SWATCHES.iter().enumerate().filter(|(i, _)| (cx0 + i + 1) as f32 <= hi.x).map(|(i, &(class, marsh, name))| Swatch { cell: cy0 * m.w() + cx0 + i, class, marsh, name }).collect::<Vec<_>>();
    let depot_lo = Vec2::new((cx0 + SWATCHES.len()) as f32 + 0.3, cy0 as f32 + 0.1);
    let depot = (depot_lo, depot_lo + DEPOT);
    // the sheets' blocks, each district's in rows as wide as suits it, the districts in rows
    let top = cy0 as f32 + 1.0 + DISTRICT_GAP;
    let fair_w = hi.x - lo.x - 0.4;
    let mut by_district: Vec<Vec<(usize, Vec<Slot>, Vec2)>> = vec![Vec::new(); DISTRICTS.len() + 1];
    for i in sheets() {
        let cells = crate::lab::cells_of(&SHEETS[i], palette, crate::lab::TURN, Detail::Far);
        let (slots, size) = lay_block(&cells);
        by_district[district_of(SHEETS[i].name)].push((i, slots, size));
    }
    let mut blocks = Vec::new();
    let mut districts = Vec::new();
    let (mut dx, mut dy, mut shelf) = (lo.x + 0.2, top, 0.0f32);
    for (d, members) in by_district.into_iter().enumerate() {
        if members.is_empty() {
            continue;
        }
        let area: f32 = members.iter().map(|(_, _, s)| (s.x + BLOCK_GAP) * (s.y + BLOCK_GAP)).sum();
        let widest = members.iter().map(|(_, _, s)| s.x).fold(0.0f32, f32::max);
        let width = (area.sqrt() * 1.25).max(widest).min(fair_w.max(widest));
        // the district's blocks in rows of its width
        let mut placed: Vec<(usize, Vec<Slot>, Vec2)> = Vec::new();
        let (mut x, mut y, mut row_deep, mut used_w) = (0.0f32, TITLE * 2.5, 0.0f32, 0.0f32);
        for (sheet, slots, size) in members {
            if x > 0.0 && x + size.x > width {
                x = 0.0;
                y += row_deep + BLOCK_GAP;
                row_deep = 0.0;
            }
            placed.push((sheet, slots, Vec2::new(x, y)));
            x += size.x + BLOCK_GAP;
            used_w = used_w.max(x - BLOCK_GAP);
            row_deep = row_deep.max(size.y);
        }
        let size = Vec2::new(used_w, y + row_deep);
        // the district in the fair's rows
        if dx > lo.x + 0.2 && dx + size.x > hi.x - 0.2 {
            dx = lo.x + 0.2;
            dy += shelf + DISTRICT_GAP;
            shelf = 0.0;
        }
        let at = Vec2::new(dx, dy);
        let name = DISTRICTS.get(d).map_or(OTHER, |(n, _)| n).to_string();
        districts.push(District { name, lo: at, hi: at + size });
        for (sheet, slots, offset) in placed {
            let o = at + offset;
            let slots: Vec<Slot> = slots.into_iter().map(|s| Slot { origin: s.origin + o, lo: s.lo + o, hi: s.hi + o, label_at: s.label_at + o, ..s }).collect();
            let (blo, bhi) = slots.iter().fold((o, o), |(a, b), s| (a.min(s.lo), b.max(s.hi)));
            blocks.push(Block { sheet, district: districts.len() - 1, lo: blo, hi: bhi, slots });
        }
        dx += size.x + DISTRICT_GAP;
        shelf = shelf.max(size.y);
    }
    Fair { districts, blocks, swatches, depot, ground: (lo, hi) }
}

/// How far round a block, and the depot, the island's own scenery is kept off, in cells.
pub const KEEP_OFF: f32 = 0.06;

impl Fair {
    /// Whether a spot of the map is on the ground of a block or the depot (with `KEEP_OFF` round).
    pub fn covers(&self, x: f32, z: f32) -> bool {
        let inside = |lo: Vec2, hi: Vec2| x >= lo.x - KEEP_OFF && x <= hi.x + KEEP_OFF && z >= lo.y - KEEP_OFF && z <= hi.y + KEEP_OFF;
        self.blocks.iter().any(|b| inside(b.lo, b.hi)) || inside(self.depot.0, self.depot.1)
    }

    /// The block and slot a spot of the map falls in, if any.
    pub fn slot_at(&self, x: f32, z: f32) -> Option<(usize, usize)> {
        let p = Vec2::new(x, z);
        self.blocks.iter().enumerate().find_map(|(b, block)| {
            if p.cmplt(block.lo).any() || p.cmpgt(block.hi).any() {
                return None;
            }
            block.slots.iter().position(|s| p.cmpge(s.lo).all() && p.cmple(s.hi).all()).map(|s| (b, s))
        })
    }

    /// How far the fair reaches past the `D` ground, in cells (nought when it all fits).
    pub fn overflow(&self) -> f32 {
        let (_, hi) = self.ground;
        self.blocks.iter().map(|b| (b.hi.x - hi.x).max(b.hi.y - hi.y)).fold(0.0f32, f32::max).max(0.0)
    }
}

impl Fair {
    /// Whether the island's own scenery is kept off a spot: anywhere on the fair's ground but the
    /// swatches, and round any block or the depot.
    pub fn keeps_off(&self, x: f32, z: f32, w: usize) -> bool {
        let (lo, hi) = self.ground;
        let on_ground = x >= lo.x && x <= hi.x && z >= lo.y && z <= hi.y;
        let swatch = self.swatches.iter().any(|s| (x as usize, z as usize) == (s.cell % w, s.cell / w) && x >= 0.0 && z >= 0.0);
        (on_ground && !swatch) || self.covers(x, z)
    }
}

/// Keep the island's own scenery off the fair: what it would scatter there (trees, hedges,
/// farms, houses, pits) goes, but on the swatches, which show what grows on each kind of ground.
pub fn clear(fair: &Fair, slots: &mut Slots, w: usize) {
    let off = |s: &crate::scatter::Slot| !fair.keeps_off(s.x, s.z, w);
    slots.trees.retain(off);
    slots.houses.retain(off);
    slots.mines.retain(off);
    slots.pit_ground.retain(off);
    let keep: Vec<bool> = slots.farms.iter().map(off).collect();
    let mut i = 0;
    slots.farms.retain(|_| {
        i += 1;
        keep[i - 1]
    });
    let mut i = 0;
    slots.farm_open.retain(|_| {
        i += 1;
        keep[i - 1]
    });
    let keep: Vec<bool> = slots.hedge.iter().map(off).collect();
    let mut i = 0;
    slots.hedge.retain(|_| {
        i += 1;
        keep[i - 1]
    });
    let mut i = 0;
    slots.hedge_open.retain(|_| {
        i += 1;
        keep[i - 1]
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sheet_has_a_district_and_the_fair_fits_its_ground() {
        let look = crate::look::Look::standard();
        let (m, _) = (super::super::parse(super::super::STANDARD_MAP).unwrap(), ());
        let fair = plan(&m, &look.palette);
        assert_eq!(fair.blocks.len(), sheets().len());
        assert_eq!(fair.swatches.len(), SWATCHES.len());
        // every sheet the lab has, but the one left out, is at the fair
        for i in sheets() {
            assert!(fair.blocks.iter().any(|b| b.sheet == i), "{} is not at the fair", SHEETS[i].name);
        }
        // nothing overlaps
        for (i, a) in fair.blocks.iter().enumerate() {
            for b in &fair.blocks[i + 1..] {
                assert!(a.hi.x <= b.lo.x || b.hi.x <= a.lo.x || a.hi.y <= b.lo.y || b.hi.y <= a.lo.y, "{} and {} overlap", SHEETS[a.sheet].name, SHEETS[b.sheet].name);
            }
        }
        eprintln!("the fair: {} districts, {} blocks; it reaches {:.2} cells past its ground", fair.districts.len(), fair.blocks.len(), fair.overflow());
        for d in &fair.districts {
            eprintln!("  {}: {:.1} by {:.1} at {:.1},{:.1}", d.name, d.hi.x - d.lo.x, d.hi.y - d.lo.y, d.lo.x, d.lo.y);
        }
        assert!(fair.overflow() < 0.01, "the fair reaches {:.2} cells past its ground", fair.overflow());
    }
}
