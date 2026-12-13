//! The fair: everything the game can draw, set out on the showcase island's
//! `D` ground.
//!
//! Along its top a row of swatches, two cells a side of each kind of ground
//! (`SWATCHES`), each square and of its kind to its straight edges, which the
//! game's ground is nowhere else (`squares`; Lexi, 3 December 2026: "make the
//! test island ground types twice as large", and of the twisting that keeps the
//! game's ground from a grid, "the biome *didn't* look like a grid when it would
//! be better that it did (in this one case)"), and the depot, where the carts,
//! the boats and the trains stand still. Below,
//! every contact sheet of the lab (`isostate_gen::sheets::SHEETS`) laid out as
//! a block of its cells, rows and columns as the sheet has them, each cell as
//! wide as what it holds or as its label from the close view, and
//! the blocks gathered into districts (`DISTRICTS`) by what they show. A sheet
//! added to the generators, as city parks would be, comes to the fair by
//! itself, in the district its name puts it in (or in "Other things").
//!
//! The works are not shown as the lab has them: a sheet of each kind at six
//! sizes and two foundings, another of it on its plot, and sheets of every kind
//! at one size (forty-four sheets in all). A works grows by adding parts at
//! nearly every step of its size, mostly one more of what it has; the fair shows
//! each kind at each size where it takes a new look, built of at least twice as
//! much as at the last (`looks`), founded early and founded late; and keeps the
//! sheets that show every kind side by side, its states, its history and plots.
//!
//! Each block stands on a plinth of the ground its sheet asks for, as in the
//! lab's pictures, and nothing the island would scatter (trees, hedges,
//! farms) grows on it (`clear`). The layout is worked out from the cells as
//! drawn far off, which are the quickest to make; nearer, the same cells take
//! the same room.

use bevy::math::Vec2;
use isostate_gen::houses::Detail;
use isostate_gen::sheets::{Cell, Land, SHEETS};
use isostate_gen::works::{rung, rung_size, works, Kind as WorksKind, Works};
use isostate_gen::{Palette, Seed, Site};

use super::Map;
use crate::scatter::Slots;
use crate::world::{CLAYPIT, COALMINE, DERELICT, FARM, HEATH, IRONMINE, PASTURE, QUARRY, URBAN, WOOD, WORKS};

/// The districts, by the sheets' names: a name, or the start of names where it ends in "-".
pub const DISTRICTS: &[(&str, &[&str])] = &[
    ("Houses", &["cottages", "cottages-eras", "townhouses", "townhouses-eras", "terraces", "terraces-slope", "villas", "house-backs", "house-levels", "roofs"]),
    ("Streets and market places", &["street", "street-play", "street-far", "streets-", "market", "market-play"]),
    ("Landmarks, railway, bridges and fences", &["landmarks", "railway", "bridges", "fences"]),
    ("Farms, pits, trees and heath", &["farmsteads", "pits", "trees", "woods", "heath", "flora", "fauna"]),
    ("What a seed changes", &["seeds-"]),
    ("The new forms after 1900", &["forms", "forms-"]),
    // drawn by the works generator, which a game no longer draws with: its things' bubbles are
    // grey (Lexi, 5 December 2026, note 121, of this district when it was called "Works")
    ("Works as first drawn", &["works-"]),
    ("Works on their plots", &["sites-", "site-"]),
];
/// Where a sheet no district names goes.
pub const OTHER: &str = "Other things";
/// Sheets left out: the lab's comparison of every generator at each level, which the fair shows
/// by itself as the camera comes near and goes away; and the works at sizes and on plots kind by
/// kind, and every kind at one size more, which the fair's own blocks of the works' looks
/// (`Source::Works`) and the sheets of every kind side by side show in fewer.
pub const LEFT_OUT: &[&str] = &["scale", "works-small", "works-standard", "works-great", "sites-small"];
/// The starts of sheets' names left out, one sheet to each kind of works.
pub const LEFT_OUT_KINDS: &[&str] = &["works-", "site-"];
/// The sheets of those names kept all the same: every kind side by side, its states, its history
/// and its ways, and the district of works.
pub const KEPT: &[&str] = &["works-kinds", "works-states", "works-states-great", "works-district", "site-history", "site-history-iron", "site-ways", "site-unknown", "site-slope", "site-plots"];

/// How many cells a side each swatch of ground is.
pub const SWATCH: usize = 2;

/// The swatches of ground: a square of each kind, and what it is called.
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
pub const DEPOT: Vec2 = Vec2::new(0.74, 0.22);
/// The vehicles at rest on the depot's ground: each one's name, and how far along the depot it
/// stands, in cells (stage.rs builds each, in this order: the cart, the boat, and the railway's
/// rolling stock as `STOCK_AT_REST` lists it).
pub const VEHICLES: &[(&str, f32)] = &[("A covered cart", 0.07), ("A sailing boat", 0.2), ("An American-type engine (a 4-4-0)", 0.34), ("Its tender", 0.43), ("A coal wagon", 0.49), ("A goods van", 0.55), ("A passenger carriage", 0.635)];
/// The rolling stock among the vehicles at rest, after the cart and the boat (stock.rs).
pub const STOCK_AT_REST: [crate::stock::Kind; 5] = [crate::stock::Kind::Engine, crate::stock::Kind::Tender, crate::stock::Kind::Coal, crate::stock::Kind::Van(0), crate::stock::Kind::Carriage];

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
    /// the kinds of building its generators noted as they built it (`isostate_gen::tally`), which
    /// the census looks for in games (`crate::census`)
    pub kinds: Vec<String>,
}

/// What a thing's bubble says of what games build (`crate::census`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// built in a game of the census, or nothing a generator notes
    Built,
    /// a kind of building no game of the census built: red
    Never,
    /// drawn by a generator the game no longer draws with (the works generator, before the
    /// works were laid out on their plots): grey (Lexi, 5 December 2026, note 121)
    Retired,
}

impl Slot {
    /// Of its kinds, those no game of the census built: its bubble is red if there are any.
    pub fn never(&self) -> Vec<&str> {
        crate::census::standard().never(&self.kinds)
    }

    /// Of its kinds, those of a generator the game no longer draws with.
    pub fn retired(&self) -> Vec<&str> {
        self.kinds.iter().map(String::as_str).filter(|k| crate::census::retired(k)).collect()
    }

    /// Its bubble: red for a kind no game built, else grey where it is drawn the way the game no
    /// longer draws.
    pub fn mark(&self) -> Mark {
        if !self.never().is_empty() {
            Mark::Never
        } else if !self.retired().is_empty() {
            Mark::Retired
        } else {
            Mark::Built
        }
    }
}

impl Block {
    /// Every thing of the block that shows a kind of building shows one no game of the census
    /// built (and there is at least one): its title is red too.
    pub fn never(&self) -> bool {
        let built: Vec<_> = self.slots.iter().filter(|s| !s.kinds.is_empty()).collect();
        !built.is_empty() && built.iter().all(|s| !s.never().is_empty())
    }

    /// Its title's bubble: red as `never` says, else grey where every thing of it that shows a
    /// building is drawn the way the game no longer draws.
    pub fn mark(&self) -> Mark {
        let built: Vec<_> = self.slots.iter().filter(|s| !s.kinds.is_empty()).collect();
        if self.never() {
            Mark::Never
        } else if !built.is_empty() && built.iter().all(|s| !s.retired().is_empty()) {
            Mark::Retired
        } else {
            Mark::Built
        }
    }
}

/// What a block shows: a sheet of the lab's, or a kind of works at each of its looks.
#[derive(Clone, Debug)]
pub enum Source {
    /// by its place in `SHEETS`
    Sheet(usize),
    Works { kind: WorksKind, looks: Vec<Look> },
}

/// One look of a kind of works: built in `founded`, by water or not, drawn at `size`, which it
/// keeps until `until` (none at the largest).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub founded: i32,
    pub water: bool,
    pub size: f32,
    pub until: Option<f32>,
}

impl Source {
    pub fn name(&self) -> String {
        match self {
            Source::Sheet(i) => SHEETS[*i].name.to_string(),
            Source::Works { kind, .. } => format!("{}, at each new look", kind.label()),
        }
    }

    pub fn about(&self) -> String {
        match self {
            Source::Sheet(i) => SHEETS[*i].about.to_string(),
            Source::Works { kind, .. } => {
                let label = kind.label();
                let mut first = label.chars();
                let named = first.next().map_or(String::new(), |c| c.to_uppercase().chain(first).collect());
                format!(
                    "{named} at each size where it takes a new look, built of at least twice as much as at the last; between those sizes it mostly adds one more of what it has. The top row is founded in 1760, by water; the bottom in 1870, by rail."
                )
            }
        }
    }

    pub fn land(&self) -> Land {
        match self {
            Source::Sheet(i) => SHEETS[*i].land,
            Source::Works { .. } => Land::Pasture,
        }
    }

    /// The things shown, in rows, at a level of detail, each turned as the lab turns it.
    pub fn cells(&self, palette: &Palette, detail: Detail) -> Vec<Vec<Cell>> {
        match self {
            Source::Sheet(i) => crate::lab::cells_of(&SHEETS[*i], palette, crate::lab::TURN, detail),
            Source::Works { kind, looks } => {
                let mut rows: Vec<Vec<Cell>> = Vec::new();
                for founded in [1760, 1870] {
                    let row: Vec<Cell> = looks
                        .iter()
                        .filter(|l| l.founded == founded)
                        .map(|l| {
                            let words = match l.until {
                                Some(u) => format!("founded {founded}\nsize {} to {}", sized(l.size), sized(u)),
                                None => format!("founded {founded}\nsize {} and up", sized(l.size)),
                            };
                            let w = Works { founded, water: l.water, rail: !l.water, detail, seed: Seed::of(*kind as u32 * 16), ..Works::new(*kind, l.size) };
                            let mut c = Cell::new(words, |m, site| works(&mut m.solid, &mut m.smoke, &mut m.flat, site, &w, palette));
                            c.model.turn(crate::lab::TURN.to_radians());
                            c
                        })
                        .collect();
                    rows.push(row);
                }
                rows
            }
        }
    }
}

/// A size as a label has it: a tenth below ten, whole above.
fn sized(s: f32) -> String {
    if s < 10.0 { format!("{s:.1}") } else { format!("{s:.0}") }
}

/// The looks of a kind of works: each size of the works' ladder (`works::rung_size`) at which it
/// has at least twice the triangles it had at the last look, built early (by water) and late.
pub fn looks(kind: WorksKind, palette: &Palette) -> Vec<Look> {
    let mut out = Vec::new();
    for (founded, water) in [(1760, true), (1870, false)] {
        let rungs: Vec<(f32, usize)> = (rung(0.4, 0.0)..=rung(120.0, 0.0))
            .map(|r| {
                let size = rung_size(r, 0.0);
                let w = Works { founded, water, rail: !water, seed: Seed::of(kind as u32 * 16), ..Works::new(kind, size) };
                let (mut a, mut b, mut c) = (isostate_gen::MeshBuf::default(), isostate_gen::MeshBuf::default(), isostate_gen::MeshBuf::default());
                works(&mut a, &mut b, &mut c, &Site::level(bevy::math::Vec3::ZERO, 0.0), &w, palette);
                (size, a.triangles())
            })
            .collect();
        let mut kept: Vec<(f32, usize)> = Vec::new();
        for &(size, t) in &rungs {
            if kept.last().is_none_or(|&(_, last)| t >= last * 2) {
                kept.push((size, t));
            }
        }
        for (i, &(size, _)) in kept.iter().enumerate() {
            // (it keeps its look up to the rung before the next)
            let until = kept.get(i + 1).and_then(|next| rungs.iter().take_while(|r| r.0 < next.0).last().map(|r| r.0));
            out.push(Look { founded, water, size, until });
        }
    }
    out
}

/// A block of the fair.
#[derive(Clone, Debug)]
pub struct Block {
    pub source: Source,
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
        self.source.land()
    }
}

#[derive(Clone, Debug)]
pub struct District {
    pub name: String,
    pub lo: Vec2,
    pub hi: Vec2,
}

/// A swatch: its first cell (the top left of its square of `SWATCH` cells a side) and where that
/// is, in cells; its ground, whether it is marsh, and its name.
#[derive(Clone, Debug)]
pub struct Swatch {
    pub cell: usize,
    pub lo: Vec2,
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
    /// the land of biomes, on the map's `g` ground (biomes.rs)
    pub biomes: super::biomes::Biomes,
    /// the real places' lands: each island the map names after a place of the catalogue (wilds.rs)
    pub wilds: Vec<super::wilds::Wild>,
}

/// The sheets shown, by their places in `SHEETS`.
pub fn sheets() -> Vec<usize> {
    (0..SHEETS.len())
        .filter(|&i| {
            let name = SHEETS[i].name;
            !LEFT_OUT.contains(&name) && (KEPT.contains(&name) || !LEFT_OUT_KINDS.iter().any(|p| name.starts_with(p)))
        })
        .collect()
}

/// What the fair shows: the sheets, and after them each kind of works at its looks.
pub fn sources(palette: &Palette) -> Vec<(Source, usize)> {
    let mut out: Vec<(Source, usize)> = sheets().into_iter().map(|i| (Source::Sheet(i), district_of(SHEETS[i].name))).collect();
    let works = district_of("works-");
    for kind in WorksKind::ALL {
        out.push((Source::Works { kind, looks: looks(kind, palette) }, works));
    }
    out
}

/// The district a sheet goes in, by its place in `DISTRICTS` (`DISTRICTS.len()` for `OTHER`).
pub fn district_of(name: &str) -> usize {
    DISTRICTS.iter().position(|(_, names)| names.iter().any(|n| if n.ends_with('-') { name.starts_with(n) } else { *n == name })).unwrap_or(DISTRICTS.len())
}

/// Pixels to a cell of the map from the close view (`shots::CLOSE_DIST`; the camera comes nearer
/// still, and the labels are larger there), on a window 1000 high.
fn px_per_cell_close() -> f32 {
    1000.0 / (2.0 * crate::shots::CLOSE_DIST * (crate::FOV_DEG.to_radians() * 0.5).tan())
}

/// A sheet's cells laid out as a block with its top left at the origin: its slots and its size.
pub fn lay_block(cells: &[Vec<Cell>]) -> (Vec<Slot>, Vec2) {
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
            slots.push(Slot { row, col, origin, lo: Vec2::new(x, z), hi: Vec2::new(x + w, z + row_deep), label_at: Vec2::new(x + w * 0.5, z + deep + 0.01), label: c.label.clone(), kinds: c.kinds.clone() });
            x += w;
        }
        wide = wide.max(x);
        z += row_deep;
    }
    (slots, Vec2::new(wide, z))
}

/// Lay the fair out on the map's `D` ground.
pub fn plan(m: &Map, palette: &Palette) -> Fair {
    let biomes = super::biomes::plan(m, crate::living::Catalogue::standard());
    let wilds = super::wilds::plan(m, crate::living::Catalogue::standard());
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
        return Fair { biomes, wilds, ..Fair::default() };
    }
    // the swatches along the top, a cell in from the ground's west edge so that the fair's own
    // ground is round them, and the depot beside them
    let (cx0, cy0) = (lo.x.ceil() as usize + 1, lo.y.ceil() as usize);
    let swatches = SWATCHES
        .iter()
        .enumerate()
        .filter(|(i, _)| (cx0 + (i + 1) * SWATCH) as f32 <= hi.x)
        .map(|(i, &(class, marsh, name))| Swatch { cell: cy0 * m.w() + cx0 + i * SWATCH, lo: Vec2::new((cx0 + i * SWATCH) as f32, cy0 as f32), class, marsh, name })
        .collect::<Vec<_>>();
    let depot_lo = Vec2::new((cx0 + SWATCHES.len() * SWATCH) as f32 + 0.3, cy0 as f32 + 0.1);
    let depot = (depot_lo, depot_lo + DEPOT);
    // the sheets' blocks, each district's in rows as wide as suits it, the districts in rows
    let top = cy0 as f32 + SWATCH as f32 + DISTRICT_GAP;
    let fair_w = hi.x - lo.x - 0.4;
    let mut by_district: Vec<Vec<(Source, Vec<Slot>, Vec2)>> = vec![Vec::new(); DISTRICTS.len() + 1];
    for (source, district) in sources(palette) {
        let cells = source.cells(palette, Detail::Far);
        let (slots, size) = lay_block(&cells);
        by_district[district].push((source, slots, size));
    }
    let mut blocks = Vec::new();
    let mut districts = Vec::new();
    // the line the districts set out so far reach down to, in spans across the fair
    let (left, right) = (lo.x + 0.2, hi.x - 0.2);
    let room = hi.y - 0.2 - top;
    let mut reach: Vec<(f32, f32, f32)> = vec![(left, right, top)];
    for (d, members) in by_district.into_iter().enumerate() {
        if members.is_empty() {
            continue;
        }
        let area: f32 = members.iter().map(|(_, _, s)| (s.x + BLOCK_GAP) * (s.y + BLOCK_GAP)).sum();
        let widest = members.iter().map(|(_, _, s)| s.x).fold(0.0f32, f32::max);
        // the district's blocks in rows of a width: where each goes in it, and its size
        let lay = |width: f32| {
            let mut offsets = Vec::with_capacity(members.len());
            let (mut x, mut y, mut row_deep, mut used_w) = (0.0f32, TITLE * 2.5, 0.0f32, 0.0f32);
            for (_, _, size) in &members {
                if x > 0.0 && x + size.x > width {
                    x = 0.0;
                    y += row_deep + BLOCK_GAP;
                    row_deep = 0.0;
                }
                offsets.push(Vec2::new(x, y));
                x += size.x + BLOCK_GAP;
                used_w = used_w.max(x - BLOCK_GAP);
                row_deep = row_deep.max(size.y);
            }
            (offsets, Vec2::new(used_w, y + row_deep))
        };
        let mut width = (area.sqrt() * 1.25).max(widest).min(fair_w.max(widest));
        let (mut offsets, mut size) = lay(width);
        // a district deeper than the fair has room for under its top is laid wider, a tenth at a
        // time, until it fits or is as wide as the fair (the farms' and the trees', whose long
        // sheets of the wild plants and animals grow with each kind drawn)
        while size.y > room && width < fair_w {
            width = (width * 1.1).min(fair_w);
            (offsets, size) = lay(width);
        }
        // the district as near the top as it goes, at the start of a span, the leftmost of the nearest
        let at = place(&mut reach, size, right);
        let name = DISTRICTS.get(d).map_or(OTHER, |(n, _)| n).to_string();
        districts.push(District { name, lo: at, hi: at + size });
        for ((sheet, slots, _), offset) in members.into_iter().zip(offsets) {
            let o = at + offset;
            let slots: Vec<Slot> = slots.into_iter().map(|s| Slot { origin: s.origin + o, lo: s.lo + o, hi: s.hi + o, label_at: s.label_at + o, ..s }).collect();
            let (blo, bhi) = slots.iter().fold((o, o), |(a, b), s| (a.min(s.lo), b.max(s.hi)));
            blocks.push(Block { source: sheet, district: districts.len() - 1, lo: blo, hi: bhi, slots });
        }
    }
    Fair { districts, blocks, swatches, depot, ground: (lo, hi), biomes, wilds }
}

/// Set a thing of `size` where it comes nearest the top under the line `reach` (spans across, each
/// with how far down it is taken), at the start of a span and not past `right` unless it is wider
/// than everything; and take the line down below it, with `DISTRICT_GAP` round it.
fn place(reach: &mut Vec<(f32, f32, f32)>, size: Vec2, right: f32) -> Vec2 {
    let down_at = |x: f32| reach.iter().filter(|s| s.1 > x + 1e-4 && s.0 < x + size.x - 1e-4).map(|s| s.2).fold(f32::MIN, f32::max);
    let first = reach[0].0;
    let at = reach
        .iter()
        .map(|s| s.0)
        .filter(|&x| x == first || x + size.x <= right + 1e-4)
        .map(|x| Vec2::new(x, down_at(x)))
        .fold(None::<Vec2>, |best, p| match best {
            Some(b) if b.y <= p.y + 1e-4 => Some(b),
            _ => Some(p),
        })
        .expect("the line has a span");
    let (x0, x1, y) = (at.x, at.x + size.x + DISTRICT_GAP, at.y + size.y + DISTRICT_GAP);
    let mut next = vec![(x0, x1, y)];
    for &(a, b, d) in reach.iter() {
        if a < x0 {
            next.push((a, b.min(x0), d));
        }
        if b > x1 {
            next.push((a.max(x1), b, d));
        }
    }
    next.retain(|s| s.1 > s.0 + 1e-4);
    next.sort_by(|p, q| p.0.total_cmp(&q.0));
    *reach = next;
    at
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
    /// The swatch a spot of the map is on, by its place in `swatches`: the one whose square holds it.
    pub fn swatch_at(&self, x: f32, z: f32) -> Option<usize> {
        let side = SWATCH as f32;
        self.swatches.iter().position(|s| x >= s.lo.x && x < s.lo.x + side && z >= s.lo.y && z < s.lo.y + side)
    }

    /// The swatches as the ground draws them: a row of squares, each read at its middle.
    pub fn squares(&self) -> crate::world::Squares {
        match (self.swatches.first(), self.swatches.last()) {
            (Some(a), Some(b)) => crate::world::Squares { lo: a.lo, hi: b.lo + Vec2::splat(SWATCH as f32), side: SWATCH as f32 },
            _ => crate::world::Squares::default(),
        }
    }

    /// The box round the swatches whose parcels are given their ground, in cells.
    fn swatches_box(&self) -> Option<(Vec2, Vec2)> {
        let (a, b) = (self.swatches.first()?, self.swatches.last()?);
        Some((a.lo - Vec2::splat(0.6), b.lo + Vec2::splat(SWATCH as f32 + 0.6)))
    }

    /// Whether the island's own scenery is kept off a spot: anywhere on the fair's ground but the
    /// swatches, round any block or the depot, and on the land of biomes and a real place's land,
    /// which grow their own.
    pub fn keeps_off(&self, x: f32, z: f32, _w: usize) -> bool {
        let (lo, hi) = self.ground;
        let on_ground = x >= lo.x && x <= hi.x && z >= lo.y && z <= hi.y;
        (on_ground && self.swatch_at(x, z).is_none()) || self.covers(x, z) || self.biomes.covers(x, z) || self.wilds.iter().any(|w| w.covers(x, z))
    }
}

/// Give each parcel of the field system near the swatches the ground of the cell its own point lies
/// in, or of the fair's ground round them, and that alone: a parcel takes its open land from the
/// four cells round it, blended (`world::Land::blend`), which would smear each swatch into its
/// neighbours over a cell. The ground then reads each swatch at its middle (`Fair::squares`), so
/// it is its ground to its straight edges; a parcel that lies across the row's edge is the
/// ground's outside it.
pub fn shape_swatches(fair: &Fair, land: &mut crate::world::Land, r: &crate::replay::Replay) {
    let Some((lo, hi)) = fair.swatches_box() else { return };
    let (w, h) = (r.w, r.h);
    let sq = fair.squares();
    // how near the row's edge a parcel's point must lie to reach out of it, in cells
    const EDGE: f32 = 0.6;
    for i in 0..land.at.len() {
        let at = land.at[i];
        if at.x < lo.x || at.y < lo.y || at.x > hi.x || at.y > hi.y || land.area[i] <= 0.0 {
            continue;
        }
        // a parcel whose point lies in a swatch near the row's edge reaches out of it: it is the
        // ground's round the row, so that the row's edge is the squares' own straight one (inside
        // the row the ground is read at each square's middle, which only parcels well in decide)
        let mut b = at;
        if sq.middle(at.x, at.y).is_some() {
            if at.y - sq.lo.y < EDGE {
                b.y = sq.lo.y - 0.5;
            } else if sq.hi.y - at.y < EDGE {
                b.y = sq.hi.y + 0.5;
            }
            if at.x - sq.lo.x < EDGE {
                b.x = sq.lo.x - 0.5;
            } else if sq.hi.x - at.x < EDGE {
                b.x = sq.hi.x + 0.5;
            }
        }
        let cell = (b.y.floor().clamp(0.0, h as f32 - 1.0) as usize) * w + b.x.floor().clamp(0.0, w as f32 - 1.0) as usize;
        if r.terrain[cell] == 0 {
            continue;
        }
        land.wcell[i] = cell as u32;
        land.blend[i] = [(cell as u32, 1.0), (cell as u32, 0.0), (cell as u32, 0.0), (cell as u32, 0.0)];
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

    /// Lexi, 4 December 2026: "mark the buildings (on the test island) that never show up once,
    /// maybe by making their bubble red?" By the census built into the game (`crate::census`).
    #[test]
    fn what_no_game_of_the_census_built_is_marked_and_what_they_built_is_not() {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = plan(&m, &look.palette);
        let block = |name: &str| fair.blocks.iter().find(|b| b.source.name() == name).unwrap_or_else(|| panic!("no block {name}"));
        // the works generator the game no longer draws with: every thing of it, and its title,
        // grey and not red (Lexi, 5 December 2026, note 121), and the fair's own blocks of each
        // kind's looks with them
        for name in ["works-kinds", "works-states", "rolling mill, at each new look"] {
            let old = block(name);
            assert!(!old.never() && old.mark() == Mark::Retired, "{name}");
            assert!(old.slots.iter().filter(|s| !s.kinds.is_empty()).all(|s| s.never().is_empty() && s.mark() == Mark::Retired), "{name}");
        }
        assert!(crate::census::retired_said(&block("works-kinds").slots[0].retired()).contains("lays each works out on its plot"));
        // the game's own works on their plots, every kind of which the games built, though not
        // each at ten times the standard size, as this block draws them (a great handloom weaver)
        let plots = block("sites-kinds");
        assert!(!plots.never() && plots.mark() == Mark::Built);
        let never: Vec<&str> = plots.slots.iter().flat_map(|s| s.never()).collect();
        assert!(never.iter().all(|k| k.ends_with(", great")), "{never:?}");
        assert!(never.contains(&"works on its plot: handloom weaver, great") && never.len() < plots.slots.len() / 2, "{never:?}");
        // a block of cottages: the three-storey one alone is red
        let cottages = block("cottages");
        assert!(!cottages.never());
        for s in &cottages.slots {
            assert_eq!(s.never(), if s.kinds.iter().any(|k| k == "cottage, three storeys") { vec!["cottage, three storeys"] } else { vec![] }, "{}", s.label);
        }
        // a block of trees notes nothing, so nothing in it is marked
        assert!(block("trees").slots.iter().all(|s| s.kinds.is_empty() && s.never().is_empty()) && !block("trees").never());
    }

    #[test]
    fn every_sheet_has_a_district_and_the_fair_fits_its_ground() {
        let look = crate::look::Look::standard();
        let (m, _) = (super::super::parse(super::super::STANDARD_MAP).unwrap(), ());
        let fair = plan(&m, &look.palette);
        assert_eq!(fair.blocks.len(), sheets().len() + WorksKind::ALL.len());
        assert_eq!(fair.swatches.len(), SWATCHES.len());
        // each swatch is found by a spot in its middle; the ground reads every spot of a swatch at
        // its middle, and the swatches meet along straight lines
        let squares = fair.squares();
        for (k, s) in fair.swatches.iter().enumerate() {
            let mid = s.lo + Vec2::splat(SWATCH as f32 * 0.5);
            assert_eq!(fair.swatch_at(mid.x, mid.y), Some(k), "{}", s.name);
            for (a, b) in [(0.01, 0.01), (1.99, 0.5), (0.3, 1.99)] {
                assert_eq!(squares.middle(s.lo.x + a, s.lo.y + b), Some((mid.x, mid.y)), "{}", s.name);
            }
        }
        let x = fair.swatches[1].lo.x;
        assert!((0..40).all(|j| fair.swatch_at(x - 0.001, fair.swatches[1].lo.y + 0.05 * j as f32) == Some(0)));
        assert!((0..40).all(|j| fair.swatch_at(x, fair.swatches[1].lo.y + 0.05 * j as f32) == Some(1)));
        assert_eq!(squares.middle(x, fair.swatches[1].lo.y - 0.01), None);
        // every sheet the lab has, but the one left out, is at the fair
        for i in sheets() {
            assert!(fair.blocks.iter().any(|b| matches!(b.source, Source::Sheet(s) if s == i)), "{} is not at the fair", SHEETS[i].name);
        }
        // nothing overlaps
        for (i, a) in fair.blocks.iter().enumerate() {
            for b in &fair.blocks[i + 1..] {
                assert!(a.hi.x <= b.lo.x || b.hi.x <= a.lo.x || a.hi.y <= b.lo.y || b.hi.y <= a.lo.y, "{} and {} overlap", a.source.name(), b.source.name());
            }
        }
        let far = fair.blocks.iter().fold(fair.ground.0, |a, b| a.max(b.hi));
        eprintln!(
            "the fair: {} districts, {} blocks; it reaches {:.2} cells past its ground, which runs {:.1} to {:.1} across and {:.1} to {:.1} down; the blocks to {:.1}, {:.1}",
            fair.districts.len(),
            fair.blocks.len(),
            fair.overflow(),
            fair.ground.0.x,
            fair.ground.1.x,
            fair.ground.0.y,
            fair.ground.1.y,
            far.x,
            far.y
        );
        for d in &fair.districts {
            eprintln!("  {}: {:.1} by {:.1} at {:.1},{:.1}", d.name, d.hi.x - d.lo.x, d.hi.y - d.lo.y, d.lo.x, d.lo.y);
        }
        assert!(fair.overflow() < 0.01, "the fair reaches {:.2} cells past its ground", fair.overflow());
    }

    #[test]
    fn the_rolling_stock_at_rest_is_named_as_the_stock_names_it() {
        let names: Vec<&str> = VEHICLES[2..].iter().map(|v| v.0).collect();
        assert_eq!(names, STOCK_AT_REST.map(|k| k.name()).to_vec());
        // and in order along the depot, each within it
        assert!(VEHICLES.windows(2).all(|w| w[0].1 < w[1].1) && VEHICLES.iter().all(|v| v.1 > 0.0 && v.1 < DEPOT.x));
    }

    #[test]
    fn each_kind_of_works_has_a_few_looks_at_least_twice_apart() {
        let look = crate::look::Look::standard();
        let mut said = Vec::new();
        for kind in WorksKind::ALL {
            let looks = looks(kind, &look.palette);
            for founded in [1760, 1870] {
                let mine: Vec<&Look> = looks.iter().filter(|l| l.founded == founded).collect();
                // the smallest first, and the last holds to the largest
                assert!(!mine.is_empty() && (mine[0].size - rung_size(rung(0.4, 0.0), 0.0)).abs() < 1e-4, "{kind:?}");
                assert!(mine.last().unwrap().until.is_none() && mine[..mine.len() - 1].iter().all(|l| l.until.is_some_and(|u| u >= l.size)), "{kind:?}");
                assert!(mine.len() <= 8, "{kind:?} {founded}: {} looks", mine.len());
            }
            said.push(format!("{} {}", kind.label(), looks.len()));
        }
        eprintln!("looks of each kind (both foundings): {}", said.join(", "));
    }
}
