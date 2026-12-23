//! The kinds of housing that stand between the ones the game has: what a
//! town builds on crowded cheap ground before 1875, on dear ground before
//! 1870, in its tall streets from 1840, and in its suburbs and its rebuilt
//! streets from 1919 to 2050, where `houses/` and `forms/` have nothing or
//! one thing for every value of land.
//!
//! On 22 December 2026 the designer asked for "other kinds of housing and
//! architectural styles maybe that we're going to need". The houses are the
//! standard; nothing that exists is changed by what is here.
//!
//! What the simulation knows of a lot is the year it is built, what its
//! ground is worth, how full its square is, the storeys that asks for,
//! whether it lies in the hills, and what its town knows how to build. It
//! does not know who lives in a house, who paid for it, or what a town's
//! walls are made of. So each kind is named for what it is, and `KINDS` says
//! of each, as data, which of those things call for it: the form of the
//! catalogue in `forms::FORMS`, with the land's value and the crowding on it
//! added (`Asks`), by which a cheap kind and a dear kind of one year are told
//! apart. The game asks for them beside the forms, with the same chance each
//! (`kind_of` in the viewer's `lots.rs`).
//!
//! Walls: the hills build in their own stone to 1918, and after it wash
//! their walls and roof them in slate; the lowland builds in brick, and in
//! wash after 1919. That is as much as the simulation holds of materials
//! (`terrain`); a town's own brickworks and quarries are not asked.

pub(crate) mod flats;
pub(crate) mod old;
pub(crate) mod rows;
pub(crate) mod small;
use crate::old::colour::{pick, shade, Rgba};
use crate::old::forms::{Know, Lot};
use crate::old::hash::Seed;
use crate::old::houses::roof::{Cover, Roof};
use crate::old::houses::{Street, BACK_ROOM};
use crate::old::kit::{Detail, Kit, Open, Opening, Over, Range, Side, Wall, FOOT, STOREY};
use crate::old::palette::Palette;
use crate::old::site::{Model, Site};

/// The kinds, in the order of the years they begin in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// a uniform terrace of tall houses behind one long front, its middle under a pediment
    FrontedTerrace,
    /// back-to-backs on the street, one room deep each way, and a blind row behind them round a court
    Court,
    /// flats on common stairs behind one flat front of three to five storeys
    Tenement,
    /// four to six cottages under one low roof, a gable at each end, in gardens
    CottageRow,
    /// a bungalow of between the wars: a steep hipped roof, a gabled bay, a veranda
    VerandaBungalow,
    /// a bungalow of panels cast in a works, under a sheet roof all but flat
    PanelBungalow,
    /// flats and maisonettes reached along open decks, three to six storeys
    DeckFlats,
    /// a row of narrow houses, each over its garage
    GarageRow,
    /// a row of narrow houses with their gables to the street and a room in each
    GableRow,
    /// a block of flats with its balconies in stacks up the front
    BalconyFlats,
    /// flats that step back storey by storey, a planted terrace on every step
    SteppedFlats,
}

/// What a kind is for: a line of the catalogue. (The same questions as a
/// form's line, `forms::Spec`, answers, and one more: `asks`.)
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub kind: Kind,
    pub name: &'static str,
    /// a name of a few words, for a label
    pub short: &'static str,
    pub lot: Lot,
    /// the first and last years in which it is built
    pub years: (i32, i32),
    pub storeys: (u8, u8),
    /// what its builders must know. (Concrete, the lift and the motor car are
    /// years standing in for ideas the content lacks: `Know::year`.)
    pub needs: &'static [Know],
    /// how dear and how full its ground is
    pub asks: Asks,
    /// the ground it is drawn on when nothing else is said, along the street and back from it
    pub ground: (f32, f32),
}

/// The two things of a square that tell the kinds of one year apart, by
/// what the record holds in that year. Every level is picked by hand, and
/// none has been held against a played game: they are where to begin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asks {
    /// Up to 1900, when neither a square's land value nor its density is
    /// recorded: its `rent` over the mean of its town's squares that year, and
    /// its residents (`res`). The fullest square of 1900 has some 1,430; 900
    /// is five in eight of that.
    Early { rent: (f32, f32), residents: (f32, f32) },
    /// From 1901: the record's `value` and `dens`. A value asks for
    /// `2 * value^0.75` storeys off the main streets (the towns' layout), and
    /// each line's values are those that ask for its storeys.
    Late { value: (f32, f32), dens: (f32, f32) },
}

/// What a square of town ground is, as the record holds it in a year.
#[derive(Clone, Copy, Debug)]
pub enum Square {
    /// up to 1900
    Early { rent: f32, residents: f32 },
    /// from 1901
    Late { value: f32, dens: f32 },
}

impl Line {
    /// Whether it is built in `year` on such a square. A kind asked for by the
    /// early measures that is built after 1900 (the tenement, to 1918) reads
    /// the value as the rent, both being over their town's middling ground, and
    /// takes any square built more densely than one plain house to a plot as full.
    pub fn suits(&self, year: i32, on: Square) -> bool {
        let within = |v: f32, r: (f32, f32)| v >= r.0 && v < r.1;
        (self.years.0..=self.years.1).contains(&year)
            && match (self.asks, on) {
                (Asks::Early { rent, residents }, Square::Early { rent: r, residents: p }) => within(r, rent) && within(p, residents),
                (Asks::Early { rent, residents }, Square::Late { value, dens }) => within(value, rent) && (dens > 1.0) == (residents.0 > 0.0),
                (Asks::Late { value, dens }, Square::Late { value: v, dens: d }) => within(v, value) && within(d, dens),
                (Asks::Late { .. }, Square::Early { .. }) => false,
            }
    }
}

pub(crate) const ANY: f32 = f32::INFINITY;

/// Every kind.
pub static KINDS: &[Line] = &[
    Line { kind: Kind::FrontedTerrace, name: "uniform terrace behind one front", short: "fronted terrace", lot: Lot::Joined, years: (1760, 1870), storeys: (3, 4), needs: &[Know::BrickAndTimber], asks: Asks::Early { rent: (1.5, ANY), residents: (0.0, 900.0) }, ground: (0.2, 0.036) },
    Line { kind: Kind::Court, name: "court of back-to-backs", short: "back-to-backs", lot: Lot::Joined, years: (1780, 1875), storeys: (2, 3), needs: &[Know::BrickAndTimber], asks: Asks::Early { rent: (0.0, 1.0), residents: (900.0, ANY) }, ground: (0.138, 0.036) },
    Line { kind: Kind::Tenement, name: "tenement", short: "tenement", lot: Lot::Joined, years: (1840, 1918), storeys: (3, 5), needs: &[Know::BrickAndTimber], asks: Asks::Early { rent: (1.0, ANY), residents: (900.0, ANY) }, ground: (0.15, 0.036) },
    Line { kind: Kind::CottageRow, name: "row of cottages in gardens", short: "cottage row", lot: Lot::Joined, years: (1919, 1944), storeys: (2, 2), needs: &[Know::BrickAndTimber], asks: Asks::Late { value: (0.68, 1.1), dens: (1.0, 1.5) }, ground: (0.15, 0.044) },
    Line { kind: Kind::VerandaBungalow, name: "bungalow with a veranda", short: "bungalow 1919", lot: Lot::House, years: (1919, 1945), storeys: (1, 1), needs: &[Know::BrickAndTimber], asks: Asks::Late { value: (0.0, 0.68), dens: (1.0, 1.2) }, ground: (0.056, 0.044) },
    Line { kind: Kind::PanelBungalow, name: "bungalow of cast panels", short: "panel bungalow", lot: Lot::House, years: (1944, 1956), storeys: (1, 1), needs: &[Know::Concrete], asks: Asks::Late { value: (0.0, 0.68), dens: (1.0, 1.5) }, ground: (0.044, 0.036) },
    Line { kind: Kind::DeckFlats, name: "flats on open decks", short: "deck flats", lot: Lot::Joined, years: (1953, 1980), storeys: (3, 6), needs: &[Know::Concrete], asks: Asks::Late { value: (1.35, 4.8), dens: (1.5, ANY) }, ground: (0.17, 0.036) },
    Line { kind: Kind::GarageRow, name: "row of houses over garages", short: "garage row", lot: Lot::Joined, years: (1960, 1994), storeys: (2, 3), needs: &[Know::BrickAndTimber, Know::MotorCar], asks: Asks::Late { value: (0.68, 2.1), dens: (1.0, 1.5) }, ground: (0.15, 0.036) },
    Line { kind: Kind::GableRow, name: "row of houses, gables to the street", short: "gable row", lot: Lot::Joined, years: (1995, 2050), storeys: (3, 4), needs: &[Know::BrickAndTimber], asks: Asks::Late { value: (1.35, 2.95), dens: (1.0, 2.0) }, ground: (0.15, 0.036) },
    Line { kind: Kind::BalconyFlats, name: "block of flats with balconies", short: "balcony flats", lot: Lot::Joined, years: (1998, 2050), storeys: (4, 8), needs: &[Know::Concrete, Know::Lift], asks: Asks::Late { value: (2.1, ANY), dens: (2.0, ANY) }, ground: (0.11, 0.036) },
    Line { kind: Kind::SteppedFlats, name: "stepped flats with planted terraces", short: "stepped flats", lot: Lot::Joined, years: (2030, 2050), storeys: (3, 7), needs: &[Know::Concrete, Know::Lift], asks: Asks::Late { value: (1.35, ANY), dens: (1.5, ANY) }, ground: (0.13, 0.036) },
];

/// The line of the catalogue for a kind.
pub fn line(kind: Kind) -> &'static Line {
    KINDS.iter().find(|l| l.kind == kind).expect("every kind has a line in KINDS")
}

/// One building to draw.
#[derive(Clone, Copy, Debug)]
pub struct Housing {
    pub kind: Kind,
    /// the storeys its ground's value asks for (`storeys_for` in the towns'
    /// layout): held within what the kind stands
    pub storeys: u8,
    /// the year it went up: held within the kind's years; its style follows
    pub built: i32,
    /// the plots it stands on, along the street and back from it: a row
    /// takes as many homes as they hold
    pub ground: (f32, f32),
    /// its street carries enough trade for shops (`houses::shop_at`, by the
    /// density of its ground): the tenement and the balcony flats have them
    pub shops: bool,
    /// it stands in the hills (the record's `terrain`)
    pub upland: bool,
    /// a roof of solar panels, where the kind has a slope or a flat for
    /// them. The simulation makes and sells the good (`solar_panel`) and does
    /// not say which roof it goes on, so nothing should set this until it does
    pub panels: bool,
    /// what it was roofed with (a flat roof has nothing of it)
    pub roof: Roof,
    /// the family its street's walls run in
    pub street: Street,
    pub detail: Detail,
    pub seed: Seed,
}

impl Housing {
    /// A kind on the ground its line gives, in the lowland, drawn in full, its roof new.
    pub fn new(kind: Kind, storeys: u8, built: i32, seed: Seed) -> Housing {
        Housing { kind, storeys, built, ground: line(kind).ground, shops: false, upland: false, panels: false, roof: Roof::of(built, built, false, false, seed), street: Street::ALONE, detail: Detail::Near, seed }
    }

    /// The same in the hills, roofed as the hills are.
    pub fn in_the_hills(self) -> Housing {
        Housing { upland: true, roof: Roof::of(self.built, self.built, true, false, self.seed), ..self }
    }
}

/// Draw one building: the middle of its plots at the site's origin, its
/// front to +z.
pub fn housing(m: &mut Model, site: &Site, h: &Housing, pal: &Palette) {
    let l = line(h.kind);
    let h = &Housing { storeys: h.storeys.clamp(l.storeys.0, l.storeys.1), built: h.built.clamp(l.years.0, l.years.1), ..*h };
    match h.kind {
        Kind::FrontedTerrace => old::fronted(m, site, h, pal),
        Kind::Court => old::court(m, site, h, pal),
        Kind::Tenement => old::tenement(m, site, h, pal),
        Kind::CottageRow => small::cottage_row(m, site, h, pal),
        Kind::VerandaBungalow => small::veranda_bungalow(m, site, h, pal),
        Kind::PanelBungalow => small::panel_bungalow(m, site, h, pal),
        Kind::DeckFlats => flats::deck_flats(m, site, h, pal),
        Kind::GarageRow => rows::garage_row(m, site, h, pal),
        Kind::GableRow => rows::gable_row(m, site, h, pal),
        Kind::BalconyFlats => flats::balcony_flats(m, site, h, pal),
        Kind::SteppedFlats => flats::stepped_flats(m, site, h, pal),
    }
}

// ------------------------------------------------------------------ what the kinds share

impl Housing {
    pub(crate) fn r(&self, n: i32) -> f32 {
        self.seed.pick(n)
    }

    /// One of a few colours as a number from 0 to 1: three in four of a
    /// street's buildings take the street's, where the street has a family.
    pub(crate) fn choice(&self, slot: i32) -> f32 {
        match self.street.family {
            Some(f) if self.r(200 + slot) < 0.75 => f.pick(200 + slot),
            _ => self.r(slot),
        }
    }

    /// Brick in the lowland, the hills' own stone in the hills.
    pub(crate) fn masonry(&self, pal: &Palette) -> Wall {
        let v = self.choice(1);
        let col = if self.upland { pick(&pal.stone.upland_farm, v) } else { pal.brick.terrace(v) };
        Wall { col, plinth: None, frame: *pal.walls.window_frame, sill: *pal.stone.sill }
    }

    /// A washed wall, of roughcast.
    pub(crate) fn washed(&self, pal: &Palette) -> Wall {
        let col = [*pal.modern.render, *pal.walls.limewash, *pal.walls.cream][(self.choice(2) * 3.0) as usize % 3];
        let foot = if self.upland { pal.stone.plinth } else { pal.brick.dark };
        Wall { col, plinth: Some(*foot), frame: *pal.walls.window_frame, sill: *pal.stone.sill }
    }

    /// The colour of its pitched roof, never thatch.
    pub(crate) fn roof_colour(&self, pal: &Palette) -> Rgba {
        self.roof.rebuilt().colour_in(pal, self.seed, &self.street)
    }

    /// The tile of between the wars and after, or slate in the hills.
    pub(crate) fn tile(&self, pal: &Palette) -> Rgba {
        if self.upland || self.roof.cover == Cover::StoneSlate {
            return *pal.slate.house;
        }
        [*pal.roofs.tile_red, *pal.roofs.tile_orange, *pal.roofs.tile_dark][(self.choice(3) * 3.0) as usize % 3]
    }

    pub(crate) fn paint(&self, pal: &Palette, n: usize) -> Rgba {
        pick(&pal.walls.door_paints, self.r(300 + n as i32))
    }

    /// The back edge of the ground it may use.
    pub(crate) fn rear(&self) -> f32 {
        -self.ground.1 * 0.5 - BACK_ROOM + 0.001
    }
}

/// A window on storey `s` at `u` along its wall: `w` wide, `h` tall, its sill `sill` over the floor.
pub(crate) fn window(u: f32, s: usize, sill: f32, w: f32, h: f32, kind: Open) -> Opening {
    Opening { u, y: s as f32 * STOREY + sill, w, h, kind }
}

pub(crate) fn door(u: f32, paint: Rgba, over: Over) -> Opening {
    Opening { u, y: FOOT, w: 0.0052, h: 0.0126, kind: Open::Door { paint, over } }
}

/// A door on an upper floor, to a deck or a balcony.
pub(crate) fn door_up(u: f32, s: usize, paint: Rgba) -> Opening {
    Opening { u, y: s as f32 * STOREY + 0.0008, w: 0.0048, h: 0.0128, kind: Open::Glazed { glass: paint, cols: 1, rows: 1 } }
}

/// The openings of a wall as a side, or a blank side from far off, where none is drawn.
pub(crate) fn side<'o>(k: &Kit, ops: &'o [Opening]) -> Side<'o> {
    if k.far() { Side::PLAIN } else { Side::with(ops) }
}

/// A window to each storey from `s0` to `s1` in the middle of an end wall `dep` deep.
pub(crate) fn end_windows(dep: f32, s0: usize, s1: usize, kind: Open) -> Vec<Opening> {
    (s0..s1).map(|s| window(dep * 0.5, s, 0.0064, 0.0056, 0.0078, kind)).collect()
}

/// A bay that stands `out` from the front at `z` and runs from `y0` to
/// `y1`, a window to each storey from `s0`, under a flat lead.
#[allow(clippy::too_many_arguments)]
pub(crate) fn front_bay(k: &mut Kit, x0: f32, x1: f32, z: f32, out: f32, y0: f32, y1: f32, wall: &Wall, storeys: (usize, usize), glazing: Open, cap: Rgba) {
    let rg = Range::rect(x0, x1, z, z + out);
    let ops: Vec<Opening> = (storeys.0..storeys.1).map(|s| window((x1 - x0) * 0.5, s, 0.0062, (x1 - x0) * 0.7, 0.0092, glazing)).collect();
    k.walls(&rg, y0, y1, wall, [side(k, &ops), Side::PLAIN, Side::NONE, Side::PLAIN], y0 <= 0.0, false);
    let e = 0.0006;
    let p = [k.pt(x0 - e, y1, z + out + e), k.pt(x1 + e, y1, z + out + e), k.pt(x1 + e, y1 + 0.0016, z), k.pt(x0 - e, y1 + 0.0016, z)];
    k.quad(p, cap, glam::Vec3::Y);
}

/// A flat panel laid on a slope or a flat: from x0 to x1, its low front edge
/// at (`z0`, `y0`) and its high back edge at (`z1`, `y1`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn sloped(k: &mut Kit, x0: f32, x1: f32, z0: f32, y0: f32, z1: f32, y1: f32, col: Rgba) {
    let p = [k.pt(x0, y0, z0), k.pt(x1, y0, z0), k.pt(x1, y1, z1), k.pt(x0, y1, z1)];
    k.quad(p, col, glam::Vec3::Y);
}

/// Gardens before and behind a house and the walls or hedges round them:
/// `x0` to `x1` is the whole plot, `zb` and `zf` the back and the front of the house.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gardens(k: &mut Kit, h: &Housing, x0: f32, x1: f32, zb: f32, zf: f32, paths: &[f32], bound: Option<(Rgba, f32, f32)>) {
    if k.far() {
        return;
    }
    let (rear, front) = (h.rear(), h.ground.1 * 0.5 + 0.0038);
    let (lawn, path) = (*k.pal.ground.garden, *k.pal.ground.garden_path);
    k.patch(x0, x1, rear, zb, 0.0034, lawn);
    k.patch(x0, x1, zf, front, 0.0034, lawn);
    if !k.near() {
        return;
    }
    for &x in paths {
        k.patch(x - 0.0018, x + 0.0018, zf, front, 0.004, path);
    }
    if let Some((col, high, thick)) = bound {
        // round the front, with a gap at every path
        let mut at = x0;
        let mut ps = paths.to_vec();
        ps.sort_by(f32::total_cmp);
        for p in ps.into_iter().map(|p| (p - 0.003, p + 0.003)).chain([(x1, x1)]) {
            if p.0 - at > 0.003 {
                k.low_wall((at, front - thick * 0.5), (p.0, front - thick * 0.5), high, thick, col);
            }
            at = p.1;
        }
        for x in [x0 + thick * 0.5, x1 - thick * 0.5] {
            k.low_wall((x, front - thick), (x, zf), high, thick, col);
        }
        k.low_wall((x0, rear + thick * 0.5), (x1, rear + thick * 0.5), high, thick, col);
    }
}

/// A tone of the wall's own, darker, for a band on it.
pub(crate) fn band_of(w: &Wall) -> Rgba {
    shade(w.col, 0.84)
}
