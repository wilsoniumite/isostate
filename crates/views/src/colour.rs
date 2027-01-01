//! Inks for maps: pale to dark for an amount, red through pale to blue for two sides, at
//! most six soft tints for kinds. None is the green of the fields.
//!
//! Colours are written as a screen has them (sRGB), and mixed in a space in which equal
//! steps look equal (Oklab), so that a scale that is even in its numbers is even to the eye.

use base::Key;
use board::Thing;
use scene::Colour;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Range { ThisYear, #[default] ThirtyYears, WholeGame }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inks { Amount(u8), Sides, Kinds, Trend }

/// How solid a colour lies on the ground. The shape of the land still shows through it.
pub(crate) const ON_GROUND: f32 = 0.84;
/// And how solid the darkest does. Of pale ground a sixth is enough to make brick red and navy into mud and slate, which nobody finds in the key. The hills are
/// still seen, by the light on them.
const DARKEST_ON_GROUND: f32 = 0.985;
/// Nothing at all: the ground stays bare.
pub(crate) const BARE: Colour = [0.0, 0.0, 0.0, 0.0];

/// Pale and dark end of each ink an amount can have. The pale end is a clear tint and not
/// white, so that "little" looks different from "nothing known".
const AMOUNTS: [[u32; 3]; 6] = [
    [0xf3dfb4, 0xc77f2f, 0x5e2a10], // ochre to umber: prices, rents
    [0xd9e4ee, 0x5b8cbc, 0x153a66], // navy: people, water, capacity
    [0xf0dccf, 0xc4694c, 0x5f1d1a], // brick: work, power
    [0xe4dcec, 0x9168a8, 0x3c1c55], // plum: ideas, banks
    [0xd6e8e6, 0x3f9691, 0x0c4346], // sea green, bluer than any field: soil, woods
    [0xe6e2da, 0x8d867a, 0x33302b], // stone: ways, ground
];
/// Red, pale, blue: less, the middle, more.
const SIDES: [u32; 5] = [0x8f1f24, 0xd8776a, 0xf1ebde, 0x6d9dcb, 0x1d4a86];
/// Straw, rose, sky, plum, umber, slate. They stay apart for eyes that do not see red from
/// green, because they differ in how light they are as well.
const TINTS: [u32; 6] = [0xf2d987, 0xe2937d, 0xa2ceee, 0xa37fc6, 0x8a521c, 0x3a5a80];
/// Grass on the map of land use: a pale grey-green, lighter than any field. In sky blue a country of meadows looked flooded, for blue is water.
const GRASSLAND: u32 = 0xc3d0b6;
/// Lines in graphs. Neighbours in this row are easy to tell apart, so a graph takes them
/// from the front.
const LINES: [u32; 8] = [0x2f62a8, 0xc2572b, 0x7a4a86, 0x00928a, 0xb8801a, 0xa33a5c, 0x4f58ab, 0x8a4f16];
/// The same for dark paper, and both once more for eyes that see red and green alike: these
/// differ in blue against yellow and in how light they are.
const LINES_ON_DARK: [u32; 8] = [0x86b2ee, 0xf09262, 0xc79ad2, 0x4fc7bf, 0xe6b24c, 0xe288a6, 0xa6adf0, 0xc99258];
const LINES_APART: [u32; 8] = [0x0054a6, 0xc24a00, 0x56a4d8, 0xb8820a, 0x102c5c, 0xb06a94, 0x00785c, 0x62605c];
const LINES_APART_ON_DARK: [u32; 8] = [0x62b8f0, 0xf4923c, 0xbad0f0, 0xecc030, 0x4692d2, 0xde96bc, 0x3cb08c, 0xa8a49c];

/// Which of the four holds is a setting of the program, like the papers the graphs lie on.
static SET: AtomicU8 = AtomicU8::new(0);
pub fn choose(dark: bool, apart: bool) { SET.store(u8::from(dark) | u8::from(apart) << 1, Ordering::Relaxed); }
fn lines() -> &'static [u32; 8] { [&LINES, &LINES_ON_DARK, &LINES_APART, &LINES_APART_ON_DARK][usize::from(SET.load(Ordering::Relaxed) & 3)] }

const SAFFRON_INK: u32 = 0xf2a81d;
const CHARCOAL_INK: u32 = 0x37322e;
/// Goods on the move, and the rings where they are used up.
const LOADS: u32 = 0x5a3b32;

pub(crate) fn saffron(solid: f32) -> Colour { hex(SAFFRON_INK, solid) }
pub(crate) fn charcoal(solid: f32) -> Colour { hex(CHARCOAL_INK, solid) }
pub(crate) fn loads(solid: f32) -> Colour { hex(LOADS, solid) }
/// The ink of a second good on the move beside the first.
pub(crate) fn second(solid: f32) -> Colour { hex(0x6a3d8f, solid) }
pub(crate) fn blue_side(solid: f32) -> Colour { hex(0x2b5f9f, solid) }
pub(crate) fn red_side(solid: f32) -> Colour { hex(0xb23a33, solid) }

/// A colour for a value between the two ends. `ratio` spaces the steps by ratio.
///
/// For kinds the value is the number of the kind. A change without end stands for ground
/// newly used (saffron), one without end below nought for ground given up (charcoal).
pub fn ink(inks: Inks, value: f32, ends: (f32, f32), ratio: bool) -> Colour {
    if value.is_nan() { return BARE; }
    match inks {
        Inks::Kinds => { let c = tint(value.max(0.0) as usize, 1.0); solid(c, on_ground(lab([c[0], c[1], c[2]])[0])) }
        Inks::Trend if value == f32::INFINITY => saffron(ON_GROUND),
        Inks::Trend if value == f32::NEG_INFINITY => charcoal(0.7),
        _ => along(inks, place(inks, value, ends, ratio)),
    }
}

/// How far along its ink a value lies, 0 to 1. One with two sides has its middle at nought, however far either of them goes.
fn place(inks: Inks, value: f32, (lo, hi): (f32, f32), ratio: bool) -> f32 {
    if !matches!(inks, Inks::Sides | Inks::Trend) || ratio || lo >= 0.0 || hi <= 0.0 { return share(value, (lo, hi), ratio); }
    (0.5 + 0.5 * value / if value < 0.0 { -lo } else { hi }).clamp(0.0, 1.0)
}

/// How far between the ends a value lies, 0 to 1.
pub(crate) fn share(value: f32, (lo, hi): (f32, f32), ratio: bool) -> f32 {
    let t = if ratio && lo > 0.0 && hi > lo {
        if value <= 0.0 { 0.0 } else { (value / lo).ln() / (hi / lo).ln() }
    } else if hi > lo {
        (value - lo) / (hi - lo)
    } else {
        0.5
    };
    if t.is_nan() { 0.5 } else { t.clamp(0.0, 1.0) }
}

pub(crate) fn grassland(solid: f32) -> Colour { hex(GRASSLAND, solid) }

/// One of six soft tints.
pub fn tint(kind: usize, solid: f32) -> Colour { hex(TINTS[kind % TINTS.len()], solid) }
pub const TINTS_THERE_ARE: usize = TINTS.len();

fn along(inks: Inks, t: f32) -> Colour {
    match inks {
        Inks::Amount(n) => between(&AMOUNTS[n as usize % AMOUNTS.len()], t),
        _ => between(&SIDES, t),
    }
}

/// The colour a share of the way through a row of them.
fn between(row: &[u32], t: f32) -> Colour {
    let at = t.clamp(0.0, 1.0) * (row.len() - 1) as f32;
    let i = (at as usize).min(row.len() - 2);
    let (a, b, t) = (lab(rgb(row[i])), lab(rgb(row[i + 1])), at - i as f32);
    let m = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let c = unlab(m);
    [c[0], c[1], c[2], on_ground(m[0])]
}

/// How solid a colour so light lies on the ground.
fn on_ground(light: f32) -> f32 { ON_GROUND + (DARKEST_ON_GROUND - ON_GROUND) * ((0.78 - light) / 0.38).clamp(0.0, 1.0) }

/// The inks of one view, worked out once for the sixty thousand places that want one.
pub(crate) struct Shades { inks: Inks, ends: (f32, f32), ratio: bool, row: Vec<Colour> }

impl Shades {
    const STEPS: usize = 128;
    pub fn new(inks: Inks, ends: (f32, f32), ratio: bool) -> Shades {
        let row = (0..=Self::STEPS).map(|i| along(inks, i as f32 / Self::STEPS as f32)).collect();
        Shades { inks, ends, ratio, row }
    }
    pub fn of(&self, value: f32) -> Colour {
        if !value.is_finite() || self.inks == Inks::Kinds { return ink(self.inks, value, self.ends, self.ratio); }
        let at = place(self.inks, value, self.ends, self.ratio) * Self::STEPS as f32;
        let i = (at as usize).min(Self::STEPS - 1);
        let (a, b, t) = (self.row[i], self.row[i + 1], at - i as f32);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3]]
    }
    /// The whole row from the lower end to the upper, in so few blocks that one can point at each.
    pub fn bar(&self) -> Vec<Colour> { self.row.iter().step_by(Self::STEPS / 8).copied().collect() }
    /// As a mark of its own on the map, where nothing has to shine through.
    pub fn mark(&self, value: f32) -> Colour { solid(self.of(value), 0.94) }
}

pub(crate) fn solid(c: Colour, solid: f32) -> Colour { [c[0], c[1], c[2], if c[3] > 0.0 { solid } else { 0.0 }] }

// ---------------------------------------------------------------- graphs

/// The ink a thing has in every graph. It follows from the thing itself, so a town that
/// was blue among people is blue among wages.
pub fn line_ink(of: Thing) -> Colour { hex(lines()[place_of(of)], 1.0) }

/// Inks for the lines of one graph. Each thing gets its own; where two would share one, the
/// later takes the next that is free.
pub fn line_inks(of: &[Thing]) -> Vec<Colour> {
    let mut taken = [false; LINES.len()];
    of.iter()
        .map(|t| {
            let own = place_of(*t);
            let free = (0..LINES.len()).map(|i| (own + i) % LINES.len()).find(|i| !taken[*i]).unwrap_or(own);
            taken[free] = true;
            hex(lines()[free], 1.0)
        })
        .collect()
}

/// Inks in a fixed order, for parts and shares that are always the same few.
pub fn nth_ink(n: usize) -> Colour { hex(lines()[n % LINES.len()], 1.0) }

fn place_of(of: Thing) -> usize {
    let (kind, n) = match of {
        Thing::Town(t) => (1, t.0),
        Thing::Good(g) => (2, g.0),
        Thing::Works(w) => (3, w.0),
        Thing::Firm(f) => (4, f.0),
        Thing::Group(g) => (5, g.0),
        Thing::Bank(b) => (6, b.0),
        Thing::Idea(i) => (7, i.0),
        Thing::Tract(t) => (8, t.0),
        Thing::Link(l) => (9, l.0),
        _ => (0, 0),
    };
    // The region itself is always the first ink.
    if kind == 0 { 0 } else { (Key(kind).and(n as u64).0 % LINES.len() as u64) as usize }
}

// ---------------------------------------------------------------- mixing

pub(crate) fn hex(c: u32, solid: f32) -> Colour {
    let [r, g, b] = rgb(c);
    [r, g, b, solid]
}
fn rgb(c: u32) -> [f32; 3] {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

/// From a screen's numbers to amounts of light, and back.
fn light(v: f32) -> f32 { if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn screen(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// To Oklab: how light, how red or green, how yellow or blue. The numbers are Björn
/// Ottosson's, 2020.
fn lab(c: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = c.map(light);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}
fn unlab(c: [f32; 3]) -> [f32; 3] {
    let l = (c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2]).powi(3);
    let m = (c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2]).powi(3);
    let s = (c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]).powi(3);
    [
        screen(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        screen(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
        screen(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
    ]
}
