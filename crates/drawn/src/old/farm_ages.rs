//! The farm by its age: a farmstead that keeps what it has and adds to it.
//!
//! `farm::farmstead` draws a farm of 1750 and draws it so in every year. This
//! module draws a farm as it stands in a year, from the year its ground was
//! first farmed and the years its farmer took up what the simulation has for
//! the land's work (`Holds`). Nothing here goes by a date of its own: a part
//! of the farm is built because something came, and only the cut of it (tile
//! or slate, iron or pale sheet) follows the year it was built in, as a
//! house's does.
//!
//! | what came | what is built, and why |
//! |---|---|
//! | the farm stands before the story opens | the old farmstead (`farm::farmstead`) |
//! | its ground was first farmed later | a farm planned at one go: a long barn and its ranges round a yard, in brick and slate or in stone |
//! | farm machinery (the idea `farm_machinery`: steam threshing) | on corn: a big farm's engine house and chimney behind the barn, a small farm's portable engine under a lean-to |
//! | steel-frame builders (`steel_frame`) | the Dutch barn; the crop comes in under it, and the ricks and the granary go |
//! | the tractor (use `tractor`, any rung) | the tractor's shed and a concrete yard; on grass the silo, which a tractor's belt fills |
//! | the self-propelled combine (use `combine`, rung 2) | on corn: grain bins, for corn now comes off the field loose and threshed |
//! | the pipeline milker (use `combine`, rung 3) | on grass: the milking parlour, the cow shed, the slurry store |
//! | the big four-wheel-drive tractor (use `tractor`, rung 4) | on corn: the great shed |
//! | the rotary combine (use `combine`, rung 4, which works on grass as on corn) | on corn: a blue-roofed grain store; on grass: tall blue steel silos |
//! | solar panels in the shops (the idea `make_solar_panel`) | the farm's household buys them, and lays them on the great shed |
//! | steering by satellite (use `tractor`, rung 5) | the mast that corrects it |
//! | models that judge (use `models`), with the steering | the tractor in the yard has no cab: nobody sits in it |
//!
//! The last three are all the 2040s add. The models are rented and have no
//! plant of their own (`plant = {}` in the table of uses), so there is no
//! building to draw for them.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use glam::{Quat, Vec3};

use crate::old::colour::{shade, Rgba};
use crate::old::farm::{farmstead, Farmstead};
use crate::old::hash::Seed;
use crate::old::houses::roof::{Cover, Roof, SLATE_FIRST};
use crate::old::houses::{farmhouse, villa, Farmhouse, Villa, PLOT};
use crate::old::kit::{Detail, End, Era, Kit, Open, Opening, Over, Range, RoofSpec, Side, Wall, FOOT};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::scale::{BAY, STOREY};
use crate::old::site::{Model, Site};
use crate::old::trees::{hedge_tree, Greenery};

/// The year the story opens (the content's `start_year`): a farm that stood
/// then is an old one.
pub const OPENING: i32 = 1750;

/// Sheds are roofed in red-painted iron before this year and in pale sheet
/// from it. (Picked by hand: a style by year, as `houses::roof` has slate's.)
pub(crate) const PALE_SHEET: i32 = 1945;

/// The year this farm took up each thing, or None if it has not. A town knows
/// an idea or a rung in a year (the record's `town_know` and `use_rungs`);
/// its farms take it up one after another (`takes_up_at`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Holds {
    /// steam threshing: the idea `farm_machinery`
    pub engine: Option<i32>,
    /// builders in steel: the method `steel_frame`
    pub steel: Option<i32>,
    /// the use `tractor`, its first rung
    pub tractor: Option<i32>,
    /// the use `combine`, its rung `self_propelled_combine`
    pub combine: Option<i32>,
    /// the use `combine`, its rung `corn_head` (which is the pipeline milker too)
    pub milker: Option<i32>,
    /// the use `tractor`, its rung `four_wheel_drive`
    pub big_tractor: Option<i32>,
    /// the use `combine`, its rung `rotary_combine`
    pub rotary: Option<i32>,
    /// the use `tractor`, its rung `satellite_steering`
    pub steering: Option<i32>,
    /// the use `models`
    pub models: Option<i32>,
    /// solar panels to be bought: the idea `make_solar_panel`, from which households have the good
    pub solar: Option<i32>,
}

impl Holds {
    /// The years of our own history, for the lab and the tests: each idea's
    /// own (the content's `[history]` and `target`), but for two that were
    /// known long before farms had them. The first tractor is of 1889 and is
    /// put at 1925 here, the steel frame of 1890 at 1895.
    pub const HISTORY: Holds = Holds {
        engine: Some(1812),
        steel: Some(1895),
        tractor: Some(1925),
        combine: Some(1938),
        milker: Some(1954),
        big_tractor: Some(1955),
        rotary: Some(1975),
        steering: Some(1999),
        models: Some(2022),
        solar: Some(1990),
    };
}

/// The share of its kind of land's work done by machine at which this farm
/// takes up the machine, from nearly 0 to 0.6: the big farms first. (For the
/// viewer, against the core's `TasksYear::land_held`, so that a countryside
/// changes a farm at a time. Picked by hand.)
pub fn takes_up_at(seed: Seed) -> f32 {
    let r = seed.pick(61);
    if seed.v > BIG { 0.02 + 0.25 * r } else { 0.12 + 0.48 * r }
}

/// The bigger farms, by the slot's own number, as `farm::farmstead` has them.
pub(crate) const BIG: f32 = 0.55;

/// A farm to draw, as it stands in a year. The site is the farmhouse, its
/// back to the hedge; the yard and all that is added lie behind it (toward -z).
#[derive(Clone, Copy, Debug)]
pub struct AgedFarm {
    /// the first year its ground was farmed from here (`OPENING` or before: it always was)
    pub founded: i32,
    /// the year it is seen in
    pub year: i32,
    pub holds: Holds,
    /// it grows corn, rather than keeping stock on grass
    pub arable: bool,
    /// it stands in the hills: stone and slate
    pub upland: bool,
    pub detail: Detail,
    pub seed: Seed,
}

/// A part of a farm, built at one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// the farmstead of before the story opens
    Old,
    /// a farm planned round a yard
    Planned,
    /// a farm begun once builders have steel: one low range
    Plain,
    EngineHouse,
    PortableEngine,
    DutchBarn,
    TractorShed,
    Silo,
    Bins,
    /// a second store of corn, in blue sheet
    GrainStore,
    /// silos of blue enamelled steel, taller than the first
    SteelSilos,
    Parlour,
    CowShed,
    Slurry,
    GreatShed,
    Mast,
}

/// What was built in a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    pub year: i32,
    pub part: Part,
}

impl AgedFarm {
    pub fn big(&self) -> bool {
        self.seed.v > BIG
    }

    /// The farm has a thing in the year it is seen in.
    pub(crate) fn has(&self, held: Option<i32>) -> bool {
        held.is_some_and(|y| y <= self.year)
    }

    /// The crop stands out in ricks, for want of a barn to take it or a machine to thresh it in the field.
    pub(crate) fn ricks(&self) -> bool {
        self.arable && !self.has(self.holds.steel) && !self.has(self.holds.combine)
    }

    /// Everything the farm has built up to the year it is seen in, the oldest
    /// first. What is built is never taken down, and a farm begun late does
    /// not build what was already past: no engine house after the tractor.
    pub fn stages(&self) -> Vec<Stage> {
        let h = &self.holds;
        let first = if self.founded <= OPENING {
            Part::Old
        } else if h.steel.is_some_and(|y| y <= self.founded) {
            Part::Plain
        } else {
            Part::Planned
        };
        let mut out = vec![Stage { year: self.founded, part: first }];
        let mut add = |held: Option<i32>, past: Option<i32>, part: Part| {
            let Some(year) = held.map(|y| y.max(self.founded)) else { return };
            if year <= self.year && past.is_none_or(|p| p > year) {
                out.push(Stage { year, part });
            }
        };
        if self.arable {
            add(h.engine, h.tractor, if self.big() { Part::EngineHouse } else { Part::PortableEngine });
        }
        add(h.steel, None, Part::DutchBarn);
        add(h.tractor, None, Part::TractorShed);
        if self.arable {
            add(h.combine, None, Part::Bins);
            add(h.big_tractor, None, Part::GreatShed);
            add(h.rotary, None, Part::GrainStore);
        } else {
            add(h.tractor, None, Part::Silo);
            add(h.milker, None, Part::CowShed);
            add(h.milker, None, Part::Parlour);
            add(h.milker, None, Part::Slurry);
            add(h.rotary, None, Part::SteelSilos);
        }
        add(h.steering, None, Part::Mast);
        out.sort_by_key(|s| s.year);
        out
    }

    /// The most ground a farm takes in any year, from its site: along the
    /// front each way, behind the house, and before it.
    pub const GROUND: (f32, f32, f32) = (0.112, 0.2, 0.09);

    /// Which side of the yard the side range stands on, as `farm::farmstead` has it.
    pub(crate) fn side(&self) -> f32 {
        if self.seed.u < 0.16 { 1.0 } else { -1.0 }
    }
}

/// The back wall of every farm's barn, which the additions stand behind.
pub(crate) const BARN_BACK: f32 = -0.108;

/// A farm as it stands in a year: what it was begun with, and each part added
/// since, in the place kept for it, in the cut of the year it was added.
///
/// From far off, walls and roofs, the silo and the bins. At the distance the
/// game is played from, doors and open bays, the frames of the sheds, the
/// tractor in the yard. Close to, ribs, hoops, and the machines in full.
pub fn aged_farm(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, flat: &mut MeshBuf, site: &Site, f: &AgedFarm, pal: &Palette) {
    let stages = f.stages();
    let s = f.side();
    let yaw = site.yaw;
    let (far, near) = (f.detail == Detail::Far, f.detail == Detail::Near);
    // a building's own site: its middle at a place in the farm's frame, turned `turn` from it
    let on = |x: f32, z: f32, turn: f32| site.moved(site.at(x, z), yaw + turn);
    let has = |p: Part| stages.iter().find(|t| t.part == p).map(|t| t.year);
    // toward the side range's side of the yard, and away from it
    let (to_s, from_s) = (s * FRAC_PI_2, -s * FRAC_PI_2);

    for st in &stages {
        match st.part {
            Part::Old => {
                // (its own tree is larger than its house: `farm_tree` stands in for it)
                farmstead(solid, smoke, &mut Greenery::default(), site, &Farmstead { arable: f.ricks(), upland: f.upland, detail: f.detail, seed: f.seed }, pal);
                farm_tree(green, site, f, pal);
            }
            Part::Planned => planned(solid, smoke, green, site, f, pal),
            Part::Plain => plain(solid, smoke, green, flat, site, f, pal),
            Part::EngineHouse => engine_house(solid, &on(s * 0.012, BARN_BACK - 0.0085, PI), s, f, st.year, pal),
            Part::PortableEngine => portable(solid, &on(s * 0.012, BARN_BACK, PI), f, pal),
            Part::DutchBarn => dutch_barn(solid, &on(-s * 0.08, -0.062, FRAC_PI_2), f, st.year, pal),
            Part::TractorShed => {
                // it is laid as far as the great shed once there is one
                let whole = has(Part::GreatShed).or(has(Part::CowShed)).is_some();
                concrete_yard(flat, site, s, whole, far, pal);
                tractor_shed(solid, &on(s * 0.086, -0.1235, from_s), f.detail, st.year, pal);
            }
            Part::Silo => {
                silo(solid, site.at(-s * 0.0675, -0.1), 0.066, yaw, f.detail, pal);
                if f.big() {
                    silo(solid, site.at(-s * 0.0865, -0.1035), 0.056, yaw, f.detail, pal);
                }
            }
            Part::Bins => {
                for i in 0..if f.big() { 3 } else { 2 } {
                    bin(solid, site.at(-s * (0.054 + 0.0205 * i as f32), -0.1185), 0.0092, 0.022, yaw, f.detail, pal);
                }
            }
            Part::GrainStore => grain_store(solid, &on(-s * 0.0925, -0.162, to_s), f, pal),
            Part::SteelSilos => {
                for i in 0..if f.big() { 2 } else { 1 } {
                    steel_silo(solid, site.at(-s * 0.0935, -0.156 - 0.0265 * i as f32), yaw, f.detail, pal);
                }
            }
            Part::GreatShed | Part::CowShed => great_shed(solid, &on(-s * 0.012, -0.17, 0.0), f, st.part == Part::CowShed, pal),
            Part::Parlour => parlour(solid, &on(-s * 0.082, -0.131, 0.0), f.detail, pal),
            Part::Slurry => slurry(solid, site.at(s * 0.083, -0.174), yaw, f.detail, pal),
            Part::Mast => mast(solid, site.at(s * 0.0735, -0.149), near, far, pal),
        }
    }
    if far {
        return;
    }
    // the tractor stands out in the concrete yard, the newest kind the farm has; the combine
    // by the great shed it is kept in
    if has(Part::TractorShed).is_some() {
        let machine = if f.has(f.holds.steering) && f.has(f.holds.models) {
            Machine::Driverless
        } else if f.has(f.holds.big_tractor) {
            Machine::BigTractor
        } else {
            Machine::Tractor
        };
        farm_machine(solid, &on(s * 0.0595, -0.128, from_s + 0.25), &FarmMachine { machine, detail: f.detail, seed: f.seed }, pal);
    }
    if has(Part::GreatShed).is_some() {
        let machine = if f.has(f.holds.rotary) { Machine::RotaryCombine } else { Machine::Combine };
        farm_machine(solid, &on(-s * 0.026, -0.1335, to_s), &FarmMachine { machine, detail: f.detail, seed: f.seed }, pal);
    }
}

// ------------------------------------------------------------------ what a farm is begun with

/// What the walls and roofs of a farm's buildings of the age of brick are of, by the year they went up.
pub(crate) struct Masonry {
    wall: Wall,
    roof: Rgba,
    cover: Cover,
}

impl Masonry {
    pub(crate) fn of(year: i32, f: &AgedFarm, pal: &Palette) -> Masonry {
        let slate = f.upland || year >= SLATE_FIRST;
        let col = if f.upland { *pal.stone.upland_barn } else if f.seed.pick(31) < 0.25 { *pal.brick.pale } else { *pal.brick.barn };
        Masonry {
            wall: Wall { col, plinth: Some(shade(col, 0.84)), frame: *pal.walls.window_frame, sill: *pal.stone.sill },
            roof: if f.upland { *pal.slate.upland_barn } else if slate { *pal.slate.house } else { *pal.roofs.tile_farm },
            cover: if slate { Cover::Slate } else { Cover::Tile },
        }
    }
}

/// A great door of two leaves.
pub(crate) fn great_door(u: f32, w: f32, h: f32, paint: Rgba, round: bool) -> Opening {
    Opening { u, y: FOOT, w, h, kind: Open::Leaves { paint, round } }
}

pub(crate) fn small_door(u: f32, paint: Rgba) -> Opening {
    Opening { u, y: FOOT, w: 0.0052, h: 0.0124, kind: Open::Door { paint, over: Over::Nothing } }
}

/// The beaten earth of a yard in the farm's frame.
pub(crate) fn earth_yard(solid: &mut MeshBuf, site: &Site, w: f32, pal: &Palette) {
    let yc = site.at(0.0, -0.05);
    solid.block(yc - Vec3::Y * 0.004, w, 0.052, 0.0055, site.yaw, *pal.ground.farmyard_edge, Some(*pal.ground.farmyard), 0.01);
}

/// A midden: the winter's dung, forked out of the byres into the middle of the yard.
pub(crate) fn midden(solid: &mut MeshBuf, at: Vec3, detail: Detail, pal: &Palette) {
    if detail == Detail::Far {
        return;
    }
    let dung = *pal.ground.midden;
    solid.frustum_turned(at, 0.0105, 0.006, 0.0042, if detail == Detail::Near { 8 } else { 6 }, 0.4, 0.003, dung, Some(shade(dung, 1.12)));
}

/// How long the barn of a planned farm is: its ranges stand in from its ends.
pub(crate) fn barn_len(big: bool) -> f32 {
    if big { 0.116 } else { 0.092 }
}

/// A farm planned and built at one go: the house, square and upright, facing
/// away from the work; behind it a yard with a long barn across the back and
/// ranges down the sides (one on a small farm, whose other side is walled),
/// the midden in the middle. Corn has great doors in the barn and cart bays
/// in the ranges; stock has a byre door to each standing.
pub(crate) fn planned(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, site: &Site, f: &AgedFarm, pal: &Palette) {
    let big = f.big();
    let m = Masonry::of(f.founded, f, pal);
    let (s, yaw) = (f.side(), site.yaw);
    if f.founded < SLATE_FIRST || !big {
        let house = Farmhouse { storeys: 2, upland: f.upland, thatch: false, wing: false, detail: f.detail, seed: f.seed };
        farmhouse(solid, smoke, &site.moved(site.origin, yaw + PI), &house, pal);
    } else {
        let v = Villa { era: Era::of(f.founded), upland: f.upland, detail: f.detail, ..Villa::new(PLOT.0, PLOT.1, Roof::of(f.founded, f.year, f.upland, false, f.seed), f.seed) };
        villa(solid, smoke, green, site, &v, pal);
    }
    earth_yard(solid, site, 0.08, pal);
    let doors = *pal.timber.door;
    let lie = m.cover.lie();
    // the barn across the back
    {
        let len = barn_len(big);
        let at = site.moved(site.at(0.0, BARN_BACK + 0.016), yaw);
        let mut k = Kit::new(solid, &at, pal, f.detail, 0.0);
        let (hl, hd, h) = (len * 0.5, 0.016, 1.5 * STOREY);
        let rg = Range::rect(-hl, hl, -hd, hd);
        let vent = |u: f32| Opening { u, y: STOREY * 0.82, w: 0.0044, h: 0.0052, kind: Open::Louvre };
        let bays = if big { 5 } else { 3 };
        let cell = len / bays as f32;
        let (mut front, mut back) = (Vec::new(), Vec::new());
        for c in 0..bays {
            let u = cell * (c as f32 + 0.5);
            let door = if f.arable { c % 2 == 1 } else { c == bays / 2 };
            if door {
                front.push(great_door(u, 0.0125, 0.0178, doors, true));
                back.push(great_door(len - u, 0.0125, 0.0178, doors, true));
            } else {
                front.push(vent(u));
                back.push(vent(len - u));
            }
        }
        let y0 = -k.drop(&rg);
        k.walls(&rg, y0, h, &m.wall, [Side::free(&front), Side::PLAIN, Side::free(&back), Side::PLAIN], true, true);
        k.roof(&rg, &RoofSpec { h, rise: 2.0 * hd * lie.rise * 0.85, eaves: lie.eaves, verge: lie.verge, ends: [End::Gable, End::Gable], col: m.roof, gable: m.wall.col, thick: lie.thick });
        if k.near() {
            for i in [1usize, 3] {
                k.strip(&rg, i, hd - 0.0024, hd + 0.0024, h - 0.0052, h + 0.0004, 0.0007, shade(doors, 0.85));
            }
        }
    }
    // the ranges down the sides, their fronts to the yard
    for side in [s, -s] {
        if side != s && !big {
            continue;
        }
        let at = site.moved(site.at((barn_len(big) * 0.5 - 0.0115) * side, -0.0555), yaw - side * FRAC_PI_2);
        let mut k = Kit::new(solid, &at, pal, f.detail, 0.0);
        // (its end runs a little way into the barn)
        let (len, hd, h) = (0.053f32, 0.0115, STOREY);
        let rg = Range::rect(-len * 0.5, len * 0.5, -hd, hd);
        let cell = len / 3.0;
        let ops: Vec<Opening> = if f.arable && side == s {
            (0..3).map(|c| Opening { u: cell * (c as f32 + 0.5), y: FOOT, w: 0.0105, h: 0.0138, kind: Open::Arch }).collect()
        } else {
            (0..3).flat_map(|c| [small_door(cell * (c as f32 + 0.3), m.wall.frame), Opening { u: cell * (c as f32 + 0.74), y: FOOT + 0.0062, w: 0.005, h: 0.0052, kind: Open::Louvre }]).collect()
        };
        let y0 = -k.drop(&rg);
        k.walls(&rg, y0, h, &m.wall, [Side::free(&ops), Side::PLAIN, Side::PLAIN, Side::PLAIN], true, true);
        // one end runs in under the eaves of the barn, the other is a gable to the house
        let ends = if side > 0.0 { [End::Gable, End::Party] } else { [End::Party, End::Gable] };
        k.roof(&rg, &RoofSpec { h, rise: 2.0 * hd * lie.rise * 0.7, eaves: lie.eaves, verge: lie.verge, ends, col: m.roof, gable: m.wall.col, thick: lie.thick });
    }
    {
        let mut k = Kit::new(solid, site, pal, f.detail, 0.0);
        if !big && !k.far() {
            // the open side of a small yard is walled
            k.low_wall((-s * 0.0395, BARN_BACK + 0.034), (-s * 0.0395, -0.03), 0.0064, 0.0019, m.wall.col);
        }
    }
    midden(solid, site.at(-s * 0.008, -0.05), f.detail, pal);
    if f.ricks() {
        for z in [-0.047, -0.072] {
            long_rick(solid, &site.moved(site.at(-s * 0.082, z), yaw), f.detail, pal);
        }
    }
    farm_tree(green, site, f, pal);
}

/// The tree by the house of some farms, no taller than the house's ridge.
pub(crate) fn farm_tree(green: &mut Greenery, site: &Site, f: &AgedFarm, pal: &Palette) {
    if f.seed.v < 0.6 {
        hedge_tree(green, &site.moved(site.at(-0.05 * f.side(), 0.016), 0.0), 0.36 + 0.1 * f.seed.u, f.seed.v, site.yaw, pal);
    }
}

/// A long rick of corn under its thatch.
pub(crate) fn long_rick(solid: &mut MeshBuf, site: &Site, detail: Detail, pal: &Palette) {
    let straw = *pal.thatch.rick;
    let p = site.origin;
    solid.block(p, 0.021, 0.0125, 0.0095, site.yaw, shade(straw, 0.9), None, 0.003);
    solid.gable(p, 0.021, 0.0125, 0.0095, 0.0085, site.yaw, if detail == Detail::Near { 0.0014 } else { 0.0 }, straw, shade(straw, 0.86));
}

/// A farm begun once builders have steel: a house of its day in its garden,
/// and one low range behind for beasts, tools and feed, its walls of block
/// and its roof of sheet.
pub(crate) fn plain(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, flat: &mut MeshBuf, site: &Site, f: &AgedFarm, pal: &Palette) {
    if f.founded < 1919 {
        let v = Villa { era: Era::Late, upland: f.upland, detail: f.detail, ..Villa::new(PLOT.0, PLOT.1, Roof::of(f.founded, f.year, f.upland, true, f.seed), f.seed) };
        villa(solid, smoke, green, site, &v, pal);
    } else {
        // (the forms are built into a model of their own)
        use crate::old::forms::detached::{detached, Detached, SUBURB_PLOT};
        let mut m = Model::default();
        detached(&mut m, &site.moved(site.at(0.0, 0.004), site.yaw), &Detached { plot_w: SUBURB_PLOT.0, plot_d: SUBURB_PLOT.1, built: f.founded, cars: 0, detail: f.detail, seed: f.seed }, pal);
        solid.append(m.solid);
        smoke.append(m.smoke);
        flat.append(m.flat);
        for (mine, its) in green.parts_mut().into_iter().zip(m.green.parts()) {
            mine.merge(its);
        }
    }
    earth_yard(solid, site, 0.08, pal);
    let col = if f.upland { *pal.stone.upland_barn } else if f.founded >= PALE_SHEET { *pal.modern.concrete } else { *pal.brick.barn };
    let wall = Wall { col, plinth: Some(shade(col, 0.84)), frame: *pal.walls.window_frame, sill: *pal.stone.sill };
    let at = site.moved(site.at(0.0, BARN_BACK + 0.014), site.yaw);
    let mut k = Kit::new(solid, &at, pal, f.detail, 0.0);
    let (len, hd, h) = (if f.big() { 0.104 } else { 0.078 }, 0.014, 1.1 * STOREY);
    let rg = Range::rect(-len * 0.5, len * 0.5, -hd, hd);
    let bays = (len / 0.0215).round() as usize;
    let cell = len / bays as f32;
    let light = |u: f32| Opening { u, y: FOOT + 0.0068, w: 0.0078, h: 0.0058, kind: Open::Paned { cols: 2, rows: 2, round: false, lit: false } };
    let front: Vec<Opening> = (0..bays).map(|c| (c, cell * (c as f32 + 0.5))).map(|(c, u)| if c == bays / 2 { great_door(u, 0.0125, 0.0168, *pal.timber.boards, false) } else if c % 2 == 0 { small_door(u, *pal.timber.boards) } else { light(u) }).collect();
    let back: Vec<Opening> = (0..bays).map(|c| light(cell * (c as f32 + 0.5))).collect();
    let y0 = -k.drop(&rg);
    k.walls(&rg, y0, h, &wall, [Side::free(&front), Side::PLAIN, Side::free(&back), Side::PLAIN], true, true);
    k.roof(&rg, &RoofSpec { h, rise: 0.0072, eaves: 0.0022, verge: 0.0016, ends: [End::Gable, End::Gable], col: sheet(f.founded, pal), gable: col, thick: 0.0008 });
}

/// What a farm's sheds are roofed in, by the year they went up: iron painted red, then pale sheet.
pub(crate) fn sheet(year: i32, pal: &Palette) -> Rgba {
    if year < PALE_SHEET { *pal.roofs.sheet_iron } else { *pal.modern.shed_roof }
}

// ------------------------------------------------------------------ what steam added

/// The threshing engine's house against the back of a big farm's barn, its
/// gable to the side and its chimney standing at its corner. Its front (+z)
/// is away from the barn. No smoke: the simulation does not say in which
/// weeks the farm threshes.
pub(crate) fn engine_house(solid: &mut MeshBuf, site: &Site, s: f32, f: &AgedFarm, year: i32, pal: &Palette) {
    let m = Masonry::of(year.max(SLATE_FIRST), f, pal);
    let col = if f.upland { m.wall.col } else { *pal.brick.red };
    let wall = Wall { col, plinth: Some(shade(col, 0.84)), ..m.wall };
    {
        let mut k = Kit::new(solid, site, pal, f.detail, 0.0);
        let (hl, hd, h) = (0.013, 0.0085, 0.92 * STOREY);
        let rg = Range::rect(-hl, hl, -hd, hd);
        let pane = |u: f32| Opening { u, y: FOOT + 0.0045, w: 0.0062, h: 0.0095, kind: Open::Paned { cols: 2, rows: 3, round: true, lit: false } };
        let front = [small_door(0.006, *pal.timber.door), pane(0.0178)];
        let end = [pane(hd)];
        let y0 = -k.drop(&rg);
        k.walls(&rg, y0, h, &wall, [Side::free(&front), Side::free(&end), Side::NONE, Side::free(&end)], true, true);
        k.roof(&rg, &RoofSpec { h, rise: 0.0078, eaves: 0.0022, verge: 0.0016, ends: [End::Gable, End::Gable], col: m.roof, gable: col, thick: 0.0009 });
    }
    // (the site is turned about, so the outer end of the house is toward -s)
    let foot = site.at(-s * 0.0186, -0.001);
    let (brick, seg, turn) = (*pal.brick.chimney, if f.detail == Detail::Near { 8 } else { 4 }, FRAC_PI_4 - site.yaw);
    let tall = 0.074;
    solid.frustum_turned(foot, 0.0052, 0.0034, tall, seg, turn, 0.006, brick, Some(*pal.smoke.soot));
    if f.detail == Detail::Near {
        solid.frustum_turned(foot, 0.0062, 0.006, 0.008, seg, turn, 0.006, shade(brick, 0.92), Some(shade(brick, 1.05)));
        solid.frustum_turned(foot + Vec3::Y * (tall - 0.005), 0.0045, 0.0045, 0.0026, seg, turn, 0.0, shade(brick, 0.88), Some(shade(brick, 0.95)));
    }
}

/// A small farm's threshing: a lean-to on the back of the barn, open in
/// front, and the hired engine standing before it, its funnel up and its
/// belt running in.
pub(crate) fn portable(solid: &mut MeshBuf, site: &Site, f: &AgedFarm, pal: &Palette) {
    let boards = *pal.timber.boards;
    {
        let mut k = Kit::new(solid, site, pal, f.detail, 0.0);
        let wall = Wall { col: boards, plinth: None, frame: *pal.timber.door, sill: *pal.stone.sill };
        let rg = Range::rect(-0.015, 0.015, 0.0, 0.0125);
        let ops: Vec<Opening> = [0.0078, 0.0222].map(|u| Opening { u, y: FOOT, w: 0.0118, h: 0.0092, kind: Open::Mouth { within: *pal.smoke.soot, round: false } }).to_vec();
        k.lean_to(&rg, 0.0142, 0.0205, &wall, *pal.slate.works, 0.0018, Side::free(&ops), [true, true]);
    }
    // the lean-to is kept when the tractor has taken over the belt, and the engine is not
    if f.detail == Detail::Far || f.has(f.holds.tractor) {
        return;
    }
    farm_machine(solid, &site.moved(site.at(0.004, 0.0205), site.yaw + FRAC_PI_2), &FarmMachine { machine: Machine::PortableEngine, detail: f.detail, seed: f.seed }, pal);
    if f.detail == Detail::Near {
        // the belt
        let (a, b) = (site.at(-0.004, 0.0205) + Vec3::Y * 0.005, site.at(-0.004, 0.011) + Vec3::Y * 0.007);
        solid.beam(a, b, 0.0007, *pal.timber.barn_tarred);
    }
}

// ------------------------------------------------------------------ steel and iron

/// A Dutch barn: two rows of steel posts under a round roof of sheet, open
/// all round, and the crop stacked within to near the eaves.
pub(crate) fn dutch_barn(solid: &mut MeshBuf, site: &Site, f: &AgedFarm, year: i32, pal: &Palette) {
    let len = if f.big() { 0.056 } else { 0.043 };
    let (hl, hw, h, rise) = (len * 0.5, 0.0135, 0.0275, 0.0085);
    let roof = sheet(year, pal);
    let (far, near) = (f.detail == Detail::Far, f.detail == Detail::Near);
    let mut k = Kit::new(solid, site, pal, f.detail, 0.0);
    let straw = if f.arable { *pal.thatch.rick } else { shade(*pal.thatch.weathered, 1.05) };
    // the crop: full at one end, cut down in steps toward the other
    let full = h * (0.72 + 0.2 * f.seed.pick(41));
    let cut = hl * (0.1 + 0.5 * f.seed.pick(42));
    let inset = 0.0022;
    k.boxy(-hl + inset, cut, -hw + inset, hw - inset, -0.004, full, straw, Some(shade(straw, 1.05)));
    k.boxy(cut, hl - inset, -hw + inset, hw - inset, -0.004, full * 0.5, shade(straw, 0.96), Some(straw));
    // the posts
    if !far {
        let post = shade(roof, 0.7);
        let bays = (len / BAY).round() as usize;
        let t = if near { 0.0011 } else { 0.002 };
        for i in 0..=bays {
            let x = -hl + (len - t) * i as f32 / bays as f32;
            for z in [-hw, hw - t] {
                k.boxy(x, x + t, z, z + t, -0.004, h + 0.0004, post, None);
            }
        }
    }
    // the round of the roof, and its two ends
    let n = if near { 8 } else if far { 2 } else { 4 };
    let over = if far { 0.0 } else { 0.0014 };
    let at = |i: usize| {
        let a = PI * i as f32 / n as f32;
        (-(hw + over) * a.cos(), h + rise * a.sin())
    };
    let (x0, x1) = (-hl - over, hl + over);
    for i in 0..n {
        let ((za, ya), (zb, yb)) = (at(i), at(i + 1));
        let p = [k.pt(x0, ya, za), k.pt(x1, ya, za), k.pt(x1, yb, zb), k.pt(x0, yb, zb)];
        // the flanks darker than the crown, as a slope of a pitched roof is on its far side
        let lit = 0.86 + 0.16 * ((i as f32 + 0.5) / n as f32 * PI).sin();
        let toward = k.dir(0.0, 1.0, (za + zb) * 20.0);
        k.quad(p, shade(roof, lit), toward);
    }
    for (x, way) in [(x0, -1.0f32), (x1, 1.0)] {
        let toward = k.dir(way, 0.0, 0.0);
        let end = shade(roof, 0.8);
        for i in 0..n {
            let ((za, ya), (zb, yb)) = (at(i), at(i + 1));
            let p = [k.pt(x, h, 0.0), k.pt(x, ya, za), k.pt(x, yb, zb)];
            k.solid.tri_toward(p, [end; 3], toward);
        }
    }
}

/// A steel tower or tank's hoops, close to.
pub(crate) fn hoops(solid: &mut MeshBuf, at: Vec3, r: f32, from: f32, to: f32, n: usize, seg: usize, turn: f32, col: Rgba) {
    for i in 0..n {
        let y = from + (to - from) * (i as f32 + 0.5) / n as f32;
        solid.frustum_turned(at + Vec3::Y * y, r + 0.0003, r + 0.0003, 0.0006, seg, turn, 0.0, col, None);
    }
}

/// A silo: a tower of concrete staves in iron hoops under a pale dome, the
/// chute it is emptied by up one side.
pub(crate) fn silo(solid: &mut MeshBuf, at: Vec3, h: f32, yaw: f32, detail: Detail, pal: &Palette) {
    let r = 0.0084;
    let (staves, dome) = (*pal.modern.concrete, galvanised(pal));
    let seg = [5, 6, 10][detail as usize];
    solid.frustum_turned(at, r, r, h, seg, -yaw, 0.006, staves, None);
    let top = at + Vec3::Y * h;
    if detail != Detail::Near {
        solid.frustum_turned(top, r, 0.0, 0.007, seg, -yaw, 0.0, dome, None);
        return;
    }
    solid.frustum_turned(top, r + 0.0004, r * 0.72, 0.0042, seg, -yaw, 0.0, dome, None);
    solid.frustum_turned(top + Vec3::Y * 0.0042, r * 0.72, 0.0, 0.0026, seg, -yaw, 0.0, shade(dome, 1.05), None);
    hoops(solid, at, r, 0.002, h - 0.001, 7, seg, -yaw, shade(staves, 0.78));
    let q = Quat::from_rotation_y(yaw);
    solid.block(at + q * Vec3::new(0.0, 0.0, r + 0.0004), 0.0034, 0.0026, h - 0.002, yaw, shade(dome, 0.86), Some(dome), 0.004);
}

/// A grain bin of galvanised iron under its cone.
pub(crate) fn bin(solid: &mut MeshBuf, at: Vec3, r: f32, h: f32, yaw: f32, detail: Detail, pal: &Palette) {
    let iron = galvanised(pal);
    let seg = [5, 8, 12][detail as usize];
    solid.frustum_turned(at, r, r, h, seg, -yaw, 0.006, shade(iron, 0.94), None);
    let top = at + Vec3::Y * h;
    let rise = r * 0.55;
    if detail != Detail::Near {
        solid.frustum_turned(top, r, 0.0, rise, seg, -yaw, 0.0, iron, None);
        return;
    }
    solid.frustum_turned(top, r + 0.0006, 0.0012, rise, seg, -yaw, 0.0, iron, None);
    solid.frustum_turned(top + Vec3::Y * rise, 0.0014, 0.0014, 0.0014, 6, -yaw, 0.0006, shade(iron, 0.8), Some(iron));
    hoops(solid, at, r, 0.001, h, (h / 0.0042).round() as usize, seg, -yaw, shade(iron, 0.8));
    // the door at its foot
    let q = Quat::from_rotation_y(yaw);
    solid.block(at + q * Vec3::new(0.0, 0.0, r - 0.0004), 0.0036, 0.0016, 0.0072, yaw, shade(iron, 0.7), Some(iron), 0.004);
}

/// Bare galvanised iron: the pale sheet of the sheds, new and bright.
pub(crate) fn galvanised(pal: &Palette) -> Rgba {
    shade(*pal.modern.shed_roof, 1.14)
}

/// The blue of the later farm's enamelled steel and painted sheet.
pub(crate) fn steel_blue(pal: &Palette) -> Rgba {
    shade(*pal.modern.panels[1], 0.82)
}

/// A silo of enamelled steel, airtight, blue to the top of its low dome.
pub(crate) fn steel_silo(solid: &mut MeshBuf, at: Vec3, yaw: f32, detail: Detail, pal: &Palette) {
    let (r, h, blue) = (0.0108, 0.078, steel_blue(pal));
    let seg = [5, 6, 10][detail as usize];
    solid.frustum_turned(at, r, r, h, seg, -yaw, 0.006, blue, None);
    solid.frustum_turned(at + Vec3::Y * h, r, 0.0, 0.005, seg, -yaw, 0.0, shade(blue, 1.15), None);
    if detail == Detail::Near {
        hoops(solid, at, r, 0.002, h, 3, seg, -yaw, shade(blue, 0.8));
        let q = Quat::from_rotation_y(yaw);
        solid.block(at + q * Vec3::new(0.0, 0.0, r + 0.0002), 0.0022, 0.0016, h, yaw, galvanised(pal), Some(galvanised(pal)), 0.004);
    }
}

/// The grain store the rotary combine fills: closed, of pale concrete panels under blue sheet, a great door at each end of its front.
pub(crate) fn grain_store(solid: &mut MeshBuf, site: &Site, f: &AgedFarm, pal: &Palette) {
    let mut k = Kit::new(solid, site, pal, f.detail, 0.0);
    let len: f32 = if f.big() { 0.064 } else { 0.046 };
    let (hd, h) = (0.0145, 1.15 * STOREY);
    let rg = Range::rect(-len * 0.5, len * 0.5, -hd, hd);
    let (blue, col) = (steel_blue(pal), *pal.modern.concrete);
    let wall = Wall { col, plinth: Some(shade(col, 0.8)), frame: col, sill: col };
    let front = [great_door(0.0125, 0.0155, 0.0186, blue, false), great_door(len - 0.0125, 0.0155, 0.0186, blue, false)];
    let y0 = -k.drop(&rg);
    k.walls(&rg, y0, h, &wall, [Side::free(&front), Side::PLAIN, Side::PLAIN, Side::PLAIN], true, false);
    for i in 1..4 {
        ribs(&mut k, &rg, i, FOOT, h - 0.0006, col);
    }
    k.roof(&rg, &RoofSpec { h, rise: 0.0062, eaves: 0.0016, verge: 0.0012, ends: [End::Gable, End::Gable], col: blue, gable: col, thick: 0.0008 });
}

// ------------------------------------------------------------------ the tractor's farm

/// The concrete between the barn and the sheds, following the ground.
pub(crate) fn concrete_yard(flat: &mut MeshBuf, site: &Site, s: f32, whole: bool, far: bool, pal: &Palette) {
    let col = shade(*pal.modern.concrete, 0.86);
    let (z0, z1) = (-0.149, BARN_BACK + 0.002);
    let n = if far { 1 } else { 4 };
    let at = |x: f32, z: f32| site.at(x, z) + Vec3::Y * 0.0028;
    for i in 0..n {
        let x = |i: usize| s * (0.074 - if whole { 0.148 } else { 0.082 } * i as f32 / n as f32);
        flat.quad_toward([at(x(i), z1), at(x(i + 1), z1), at(x(i + 1), z0), at(x(i), z0)], [col; 4], Vec3::Y);
    }
}

/// The skin of a shed of sheets on a frame: the stanchions a bay apart, and
/// close to the ribs of the sheets between them.
pub(crate) fn ribs(k: &mut Kit, rg: &Range, side: usize, y0: f32, y1: f32, col: Rgba) {
    if k.far() {
        return;
    }
    let len = rg.face(side).len;
    let m = (len / BAY).round().max(1.0) as usize;
    for j in 0..=m {
        let u = (len * j as f32 / m as f32).clamp(0.0009, len - 0.0009);
        k.strip(rg, side, u - 0.0009, u + 0.0009, y0, y1, 0.0006, shade(col, 0.88));
    }
    if k.near() {
        for j in (0..m * 5).filter(|j| j % 5 != 0) {
            let u = len * j as f32 / (m * 5) as f32;
            k.strip(rg, side, u - 0.0002, u + 0.0002, y0, y1, 0.0003, shade(col, 0.94));
        }
    }
}

/// The tractor's shed: a low range of boards under sheet, three open bays to
/// the yard, and the fuel tank on its stand at the end.
pub(crate) fn tractor_shed(solid: &mut MeshBuf, site: &Site, detail: Detail, year: i32, pal: &Palette) {
    let mut k = Kit::new(solid, site, pal, detail, 0.0);
    let (len, hd, h) = (0.043f32, 0.0105, 0.88 * STOREY);
    let rg = Range::rect(-len * 0.5, len * 0.5, -hd, hd);
    let col = *pal.timber.barn_tarred;
    let wall = Wall { col, plinth: Some(shade(*pal.modern.concrete, 0.8)), frame: *pal.timber.door, sill: *pal.stone.sill };
    let cell = len / 3.0;
    let front: Vec<Opening> = (0..3).map(|c| Opening { u: cell * (c as f32 + 0.5), y: FOOT, w: cell - 0.0026, h: h - 0.006, kind: Open::Mouth { within: *pal.smoke.soot, round: false } }).collect();
    let y0 = -k.drop(&rg);
    k.walls(&rg, y0, h, &wall, [Side::free(&front), Side::PLAIN, Side::PLAIN, Side::PLAIN], true, true);
    for i in 1..4 {
        ribs(&mut k, &rg, i, FOOT, h - 0.0014, col);
    }
    k.roof(&rg, &RoofSpec { h, rise: 0.0048, eaves: 0.0018, verge: 0.0012, ends: [End::Gable, End::Gable], col: sheet(year, pal), gable: col, thick: 0.0008 });
    if k.near() {
        let (red, x) = (*pal.modern.panels[0], len * 0.5 + 0.0046);
        k.boxy(x - 0.0016, x + 0.0016, 0.0, 0.0075, 0.0052, 0.0084, red, Some(shade(red, 1.1)));
        for z in [0.0008, 0.0062] {
            k.boxy_on(x - 0.0012, x + 0.0012, z, z + 0.0006, 0.0052, *pal.iron.winding_gear, None);
        }
    }
}

/// The great shed of a steel frame, long and pale. For corn (and the
/// machines) it is closed, with doors as tall as itself; for cows it is open
/// along the front above the wall they feed over, and vented at its ridge.
pub(crate) fn great_shed(solid: &mut MeshBuf, site: &Site, f: &AgedFarm, cows: bool, pal: &Palette) {
    let mut k = Kit::new(solid, site, pal, f.detail, 0.0);
    let len: f32 = if f.big() { 0.112 } else { 0.084 };
    let (hl, hd, h, rise) = (len * 0.5, 0.0205, 1.28 * STOREY, 0.0066);
    let rg = Range::rect(-hl, hl, -hd, hd);
    let concrete = *pal.modern.concrete;
    let clad = if cows { *pal.modern.cladding_timber } else { [*pal.modern.cladding_green, *pal.modern.cladding_white, *pal.modern.cladding_blue][(f.seed.pick(51) * 3.0) as usize % 3] };
    let wall = Wall { col: clad, plinth: Some(shade(concrete, 0.8)), frame: concrete, sill: concrete };
    let bays = (len / (2.0 * BAY)).round() as usize;
    let cell = len / bays as f32;
    let front: Vec<Opening> = (0..bays)
        .filter(|b| cows || b % 2 == 0)
        .map(|b| {
            let u = cell * (b as f32 + 0.5);
            if cows {
                Opening { u, y: 0.0062, w: cell - 0.003, h: h - 0.0105, kind: Open::Mouth { within: *pal.smoke.soot, round: false } }
            } else {
                great_door(u, 0.0175, 0.0212, shade(clad, 0.72), false)
            }
        })
        .collect();
    let y0 = -k.drop(&rg);
    k.walls(&rg, y0, h, &wall, [Side::free(&front), Side::PLAIN, Side::PLAIN, Side::PLAIN], true, false);
    // the concrete the sheets stand on, and the sheets
    let foot = h * 0.36;
    if !k.far() {
        for i in 1..4 {
            k.strip(&rg, i, 0.0, rg.face(i).len, FOOT, foot, 0.0005, concrete);
            ribs(&mut k, &rg, i, foot, h - 0.0006, clad);
        }
    }
    // weathered darker than the walls and the yard, which it is told from by its colour
    let roof = shade(*pal.modern.shed_roof, 0.88);
    let spec = RoofSpec { h, rise, eaves: 0.0018, verge: 0.0012, ends: [End::Gable, End::Gable], col: roof, gable: clad, thick: 0.0008 };
    k.roof(&rg, &spec);
    if f.has(f.holds.solar) {
        // a field of panels over each slope, in place of the clear sheets
        let rows = if k.near() { 3 } else { 1 };
        let (x0, x1) = (-hl + 0.005, hl - 0.005);
        let y = |c: f32| h + rise * (1.0 - c / hd) + 0.0014;
        for side in [1.0f32, -1.0] {
            for r in 0..rows {
                let c = |i: usize| hd * (0.16 + 0.74 * i as f32 / rows as f32);
                let (c0, c1) = (c(r) + if r > 0 { 0.0006 } else { 0.0 }, c(r + 1));
                let p = [k.pt(x0, y(c1), side * c1), k.pt(x1, y(c1), side * c1), k.pt(x1, y(c0), side * c0), k.pt(x0, y(c0), side * c0)];
                k.quad(p, *pal.modern.solar_panel, Vec3::Y);
            }
        }
        return;
    }
    if k.far() {
        return;
    }
    // the clear sheets let into both slopes, one to a bay
    for b in 0..bays {
        let x = -hl + cell * (b as f32 + 0.5);
        for side in [1.0f32, -1.0] {
            let y = |c: f32| h + rise * (1.0 - c / hd) + 0.0013;
            let (c0, c1) = (hd * 0.24, hd * 0.8);
            let p = [k.pt(x - 0.002, y(c1), side * c1), k.pt(x + 0.002, y(c1), side * c1), k.pt(x + 0.002, y(c0), side * c0), k.pt(x - 0.002, y(c0), side * c0)];
            k.quad(p, shade(*pal.glass.roof_light, if side > 0.0 { 1.0 } else { 0.86 }), Vec3::Y);
        }
    }
    if cows {
        // the raised ridge the warm air leaves by
        k.boxy(-hl + 0.006, hl - 0.006, -0.0022, 0.0022, h + rise - 0.001, h + rise + 0.0022, shade(roof, 0.72), Some(roof));
    }
}

/// The milking parlour and dairy: a low white building, and the steel tank
/// the milk runs to at its end.
pub(crate) fn parlour(solid: &mut MeshBuf, site: &Site, detail: Detail, pal: &Palette) {
    let mut k = Kit::new(solid, site, pal, detail, 0.0);
    let (hl, hd, h) = (0.0165f32, 0.008, 0.78 * STOREY);
    let rg = Range::rect(-hl, hl, -hd, hd);
    let col = *pal.walls.limewash;
    let wall = Wall { col, plinth: Some(*pal.modern.concrete), frame: *pal.modern.mullion, sill: *pal.modern.concrete };
    let light = |u: f32| Opening { u, y: 0.0078, w: 0.0072, h: 0.0044, kind: Open::Casement };
    let front = [small_door(0.0055, *pal.modern.panels[1]), light(0.0155), light(0.0265)];
    let back = [light(0.0085), light(0.0245)];
    let y0 = -k.drop(&rg);
    k.walls(&rg, y0, h, &wall, [Side::free(&front), Side::PLAIN, Side::free(&back), Side::PLAIN], true, true);
    k.roof(&rg, &RoofSpec { h, rise: 0.0036, eaves: 0.0018, verge: 0.0012, ends: [End::Gable, End::Gable], col: *pal.modern.shed_roof, gable: col, thick: 0.0008 });
    let steel = galvanised(pal);
    let seg = [5, 6, 10][detail as usize];
    let at = site.at(hl + 0.0052, 0.0);
    solid.frustum_turned(at, 0.0038, 0.0038, 0.0135, seg, -site.yaw, 0.004, steel, Some(shade(steel, 1.05)));
}

/// The slurry store: a wide ring of concrete, open to the sky.
pub(crate) fn slurry(solid: &mut MeshBuf, at: Vec3, yaw: f32, detail: Detail, pal: &Palette) {
    let (r, h) = (0.0165, 0.0095);
    let (ring, seg) = (*pal.modern.concrete, [6, 8, 14][detail as usize]);
    solid.frustum_turned(at, r, r, h, seg, -yaw, 0.008, ring, None);
    // the rim, and the slurry a little below it, seen as a darker round within
    let turned = |r: f32, i: usize| {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU - yaw;
        at + Vec3::new(a.cos() * r, h, a.sin() * r)
    };
    let inner = r - 0.0022;
    for i in 0..seg {
        solid.quad_toward([turned(r, i), turned(r, i + 1), turned(inner, i + 1), turned(inner, i)], [shade(ring, 1.08); 4], Vec3::Y);
        solid.tri_toward([at + Vec3::Y * h, turned(inner, i), turned(inner, i + 1)], [*pal.ground.midden; 3], Vec3::Y);
    }
    if detail == Detail::Near {
        hoops(solid, at, r, 0.0, h, 1, seg, -yaw, shade(ring, 0.78));
    }
}

/// The mast by the machines' shed whose signal corrects the satellites'.
pub(crate) fn mast(solid: &mut MeshBuf, at: Vec3, near: bool, far: bool, pal: &Palette) {
    if far {
        return;
    }
    let (steel, t, h) = (galvanised(pal), if near { 0.0009 } else { 0.0018 }, 0.052);
    solid.beam(at - Vec3::Y * 0.004, at + Vec3::Y * h, t, steel);
    solid.frustum_turned(at + Vec3::Y * h, 0.0024, 0.0018, 0.0024, if near { 6 } else { 4 }, 0.0, 0.0, *pal.walls.lighthouse_white, Some(*pal.walls.lighthouse_white));
}

// ------------------------------------------------------------------ machines

/// A machine of the land's work, by what the town holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Machine {
    /// the engine that drives a threshing machine, drawn from farm to farm (the idea `farm_machinery`)
    PortableEngine,
    /// a reaper behind two horses (the idea `farm_machinery`, whose story names it)
    Reaper,
    /// the use `tractor`, its first three rungs
    Tractor,
    /// `four_wheel_drive`: four great wheels and a cab
    BigTractor,
    /// `satellite_steering` with the use `models`: no cab
    Driverless,
    /// `self_propelled_combine`
    Combine,
    /// `rotary_combine`
    RotaryCombine,
}

impl Machine {
    pub const ALL: [Machine; 7] = [Machine::PortableEngine, Machine::Reaper, Machine::Tractor, Machine::BigTractor, Machine::Driverless, Machine::Combine, Machine::RotaryCombine];

    pub fn label(self) -> &'static str {
        match self {
            Machine::PortableEngine => "portable engine",
            Machine::Reaper => "reaper",
            Machine::Tractor => "tractor",
            Machine::BigTractor => "four-wheel-drive tractor",
            Machine::Driverless => "tractor with no driver",
            Machine::Combine => "combine",
            Machine::RotaryCombine => "rotary combine",
        }
    }
}

/// A machine to draw, standing with its front toward +z.
#[derive(Clone, Copy, Debug)]
pub struct FarmMachine {
    pub machine: Machine,
    pub detail: Detail,
    /// its paint, for those that are painted
    pub seed: Seed,
}

/// A machine of the farm, at a car's scale (`forms`). From far off one block
/// of its colour; at the distance the game is played from its body, its cab
/// or its funnel; close to its wheels.
pub fn farm_machine(solid: &mut MeshBuf, site: &Site, f: &FarmMachine, pal: &Palette) {
    let mut m = Maker { solid, at: site.origin, q: site.turn(), yaw: site.yaw, detail: f.detail, tyre: *pal.vehicles.cart_wheels };
    let paint = *pal.modern.panels[(f.seed.pick(71) * 3.0) as usize % 3];
    let (glass, dark) = (*pal.glass.window, *pal.vehicles.engine_black);
    match f.machine {
        Machine::PortableEngine => {
            let green = *pal.vehicles.engine;
            m.body(0.0, 0.0, 0.0032, 0.0092, 0.0024, 0.0062, green);
            if m.far() {
                return;
            }
            m.body(0.0, 0.0034, 0.0022, 0.0022, 0.0062, 0.0148, dark);
            m.wheels(0.0026, 0.0026, 0.0017);
            m.wheels(0.0026, -0.003, 0.0024);
            if m.near() {
                // the head of the funnel, the flywheel
                m.body(0.0, 0.0034, 0.0029, 0.0029, 0.0141, 0.0153, dark);
                m.wheel(0.0028, 0.0068, -0.001, 0.0024, *pal.vehicles.engine_red);
            }
        }
        Machine::Reaper => {
            let (horse, wood) = (*pal.vehicles.horse, *pal.modern.panels[0]);
            m.body(0.0014, -0.0046, 0.0072, 0.0046, 0.0012, 0.0026, wood);
            if m.far() {
                return;
            }
            for x in [-0.0018, 0.0018] {
                m.body(x, 0.0056, 0.0017, 0.0056, 0.0024, 0.005, horse);
                m.body(x, 0.0088, 0.0018, 0.0019, 0.0042, 0.0066, shade(horse, 0.9));
                if m.near() {
                    for z in [0.0034, 0.0078] {
                        m.body(x, z, 0.001, 0.0008, 0.0, 0.0024, shade(horse, 0.75));
                    }
                }
            }
            if m.near() {
                // the pole, the wheel it is driven by, and the sails of its reel
                m.body(0.0, 0.001, 0.0006, 0.007, 0.0026, 0.0032, *pal.vehicles.cart_wood);
                m.wheel(-0.0026, 0.0018, -0.0046, 0.0018, m.tyre);
                let hub = Vec3::new(0.002, 0.0046, -0.0032);
                for i in 0..4 {
                    let a = i as f32 * FRAC_PI_2 + 0.5;
                    let (dy, dz) = (a.sin() * 0.0026, a.cos() * 0.0026);
                    let p = |x: f32| m.at + m.q * (hub + Vec3::new(x, dy, dz));
                    let (a, b) = (p(-0.003), p(0.003));
                    m.solid.beam(a, b, 0.0006, *pal.timber.planks);
                }
            }
        }
        Machine::Tractor => {
            m.body(0.0, 0.0008, 0.0026, 0.0088, 0.0022, 0.0048, paint);
            if m.far() {
                return;
            }
            // the driver's seat and wheel at the back, low; the great wheels behind
            m.body(0.0, -0.0026, 0.0036, 0.0022, 0.0044, 0.0061, dark);
            m.wheels(0.0026, -0.0026, 0.0026);
            m.wheels(0.0021, 0.0042, 0.0014);
            if m.near() {
                m.body(0.0008, 0.0024, 0.0007, 0.0007, 0.0048, 0.0082, dark);
            }
        }
        Machine::BigTractor | Machine::Driverless => {
            let driven = f.machine == Machine::BigTractor;
            m.body(0.0, 0.0006, 0.0038, 0.0128, 0.0032, if driven { 0.0064 } else { 0.0072 }, paint);
            if m.far() {
                return;
            }
            m.wheels(0.0042, -0.0038, 0.0032);
            m.wheels(0.0042, 0.0042, 0.0032);
            if driven {
                m.body(0.0, -0.0022, 0.0042, 0.0044, 0.0064, 0.0102, glass);
                m.body(0.0, -0.0022, 0.0046, 0.0048, 0.0102, 0.0117, shade(paint, 1.06));
            } else {
                // what it sees by, where the cab was
                m.body(0.0, 0.0044, 0.0032, 0.002, 0.0072, 0.0092, dark);
            }
            if m.near() {
                m.body(0.0013, 0.0024, 0.0007, 0.0007, 0.0064, 0.0104, dark);
            }
        }
        Machine::Combine | Machine::RotaryCombine => {
            let late = f.machine == Machine::RotaryCombine;
            let g = if late { 1.25 } else { 1.0 };
            m.body(0.0, -0.001, 0.0062 * g, 0.0132 * g, 0.003, 0.0092 * g, paint);
            m.body(0.0, 0.0082 * g, 0.0122 * g, 0.0032, 0.0006, 0.0034, shade(*pal.modern.panels[2], 0.94));
            if m.far() {
                return;
            }
            m.wheels(0.0036 * g, 0.0028 * g, 0.003 * g);
            m.wheels(0.0032 * g, -0.0056 * g, 0.0018 * g);
            if late {
                m.body(0.0, 0.0046 * g, 0.0052, 0.0036, 0.0092 * g, 0.0092 * g + 0.0036, glass);
            } else {
                // a man on a platform in the open, under an awning
                m.body(0.0, 0.004, 0.0044, 0.0032, 0.0092, 0.0106, dark);
            }
            if m.near() {
                // the auger it unloads by, folded back, and the neck the crop goes up
                let (a, b) = (m.at + m.q * Vec3::new(0.0034 * g, 0.0088 * g, 0.003 * g), m.at + m.q * Vec3::new(0.0034 * g, 0.0104 * g, -0.0092 * g));
                m.solid.beam(a, b, 0.0012, shade(paint, 0.85));
                m.body(0.0, 0.0062 * g, 0.004, 0.0028, 0.0018, 0.0062, dark);
            }
        }
    }
}

/// What a machine is put together with.
pub(crate) struct Maker<'a> {
    solid: &'a mut MeshBuf,
    at: Vec3,
    q: Quat,
    yaw: f32,
    detail: Detail,
    tyre: Rgba,
}

impl Maker<'_> {
    pub(crate) fn far(&self) -> bool {
        self.detail == Detail::Far
    }

    pub(crate) fn near(&self) -> bool {
        self.detail == Detail::Near
    }

    /// A block about x, z: `w` across, `l` along, from y0 to y1.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn body(&mut self, x: f32, z: f32, w: f32, l: f32, y0: f32, y1: f32, col: Rgba) {
        self.solid.block(self.at + self.q * Vec3::new(x, y0, z), w, l, y1 - y0, self.yaw, col, Some(shade(col, 1.08)), 0.0);
    }

    /// A pair of wheels `x` each way from the middle, of radius `r`, on an axle at `z`.
    pub(crate) fn wheels(&mut self, x: f32, z: f32, r: f32) {
        for side in [-1.0, 1.0] {
            self.wheel(side * x, r, z, r, self.tyre);
        }
    }

    /// A wheel: a flat block from the play distance, round close to.
    pub(crate) fn wheel(&mut self, x: f32, y: f32, z: f32, r: f32, col: Rgba) {
        let t = 0.0014;
        if !self.near() {
            self.body(x, z, t, r * 1.8, (y - r).max(0.0), y + r * 0.85, col);
            return;
        }
        const N: usize = 9;
        let p = |x: f32, i: usize| {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            self.at + self.q * Vec3::new(x, y + a.sin() * r, z + a.cos() * r)
        };
        let (a, b) = (x - t * 0.5, x + t * 0.5);
        for i in 0..N {
            let ang = (i as f32 + 0.5) / N as f32 * std::f32::consts::TAU;
            let out = self.q * Vec3::new(0.0, ang.sin(), ang.cos());
            self.solid.quad_toward([p(a, i), p(b, i), p(b, i + 1), p(a, i + 1)], [col; 4], out);
            for (x, way) in [(a, -1.0f32), (b, 1.0)] {
                let hub = self.at + self.q * Vec3::new(x, y, z);
                self.solid.tri_toward([hub, p(x, i), p(x, i + 1)], [shade(col, 2.2), shade(col, 1.1), shade(col, 1.1)], self.q * Vec3::new(way, 0.0, 0.0));
            }
        }
    }
}
