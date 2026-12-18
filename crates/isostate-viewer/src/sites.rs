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
//! In a desert (`living::DESERT`: Cairo's by the Nile, Lexi, 7 December 2026, and the Tarim's),
//! whose rivers water their floodplains the year round and are all the water its ground has, the
//! floodplain and the land off it are told apart first, for that is what the ground is there: on the floodplain (`FLOODED`), the marsh wet, the shores,
//! and else moist ground but for its rock, watered all of it (`living::watered`); off it the
//! desert, rock, dry or fresh by its lie, its hollows and its banks no moister for the water
//! below them, which never reaches them.
//!
//! Where a place's waters rise over its land in a season (`living::Place::rises`: the Rio Negro's
//! and the Solimões' at Manaus, some ten metres from November to June; Lexi, 8 December 2026),
//! the land lower than they stand at their highest is under them for weeks or months of the year:
//! wet ground, the flooded forest's, but for its shores, the banks along the low water. On a game's
//! land each river rises in its own months, as the core works out from its basin's rain and snow
//! (`isostate_core::waters`), and the land its floods stand over at their highest is so too
//! (`flooded`).
//!
//! Where a place's level ground lies on a hardpan over some height (`living::Place::hardpan`: the
//! Serengeti's south-eastern plains, on the volcanic ash of the Crater Highlands set into a crust
//! of lime; Lexi, 8 December 2026), what would be fresh ground over it is dry (`pan_at`): the
//! short grass's thin soil over the crust, which holds some 100 mm of water and which the dry
//! months dry through (de Wit 1978).
//!
//! Where a place's slopes that face from the afternoon's sun hold a forest over some height and
//! nothing else of it does (`living::Place::shaded`: the forest-steppe's, Hustai's birch woods on
//! its upper north- and east-facing slopes; Lexi, 8 December 2026), those slopes are its fresh
//! ground, whatever their lie but the steepest (`shade_of`, `SHADE_ROCK_GRADE`), and what would
//! be fresh ground off them is dry, the steppe's: its months are too dry for a forest on its open
//! ground, and the slopes the sun is lowest on keep the frozen ground that thaws through the
//! summer and waters their trees.

use crate::living::{Band, Shade, Site, Waters};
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
/// Of a river's floodplain in a desert, which the river waters (`living::DESERT`): as much of the
/// land about the spot as this is the floodplain's (`world::flood_at`, read between its nodes), so
/// that its shores, out to where the water's edge is drawn between a node of it and the river's,
/// are of it.
pub const FLOODED: f32 = 0.2;

/// How far from the sea's shore its land is the sea's, salt, in cells (500 m): its shore, its
/// marsh and its low ground the spring tides reach (`TIDE_REACH`), as far as the ground's shader
/// paints a marsh as saltmarsh (terrain.wesl `sp.salt`: all salt to a tenth of a cell, none past
/// four tenths).
pub const SALT: f32 = 0.25;

/// The metres of a cell's side.
const CELL_M: f32 = 2000.0;

/// Whether a spot of the map (in cells) is ground, of any kind, as `site_at` has it: of a land that
/// keeps its metres, and out of the sea, the lakes and the rivers; and if it is, how far it is from
/// the sea's shore and from the nearest water's edge (in cells), which its kind turns on.
pub fn on_ground(g: &Ground, x: f32, z: f32) -> Option<(f32, f32)> {
    let laid = g.laid.as_ref()?;
    if laid.metres.len() != g.gw * g.gh || world::height_at(g, x, z) <= 0.0 {
        return None;
    }
    let sea = laid.sea_shore.at(x, z);
    let water = world::water_dist(g, x, z);
    (sea > 0.0 && water > 0.01).then_some((sea, water))
}

/// Whether a spot of the map (in cells) lies by the sea, its ground salt: ground (`on_ground`)
/// within `SALT` of the sea's shore, where the water its place's land meets is the sea's
/// (`Waters::sea`: the showcase's sea stands for an inland place's river or lake). A plant of the
/// salt stands only there (`living::Plant::salt`): a lake's shores and a river's are fresh.
pub fn by_the_sea(g: &Ground, x: f32, z: f32, waters: Waters) -> bool {
    waters.sea && on_ground(g, x, z).is_some_and(|(sea, _)| sea < SALT)
}

/// The kind of ground at a spot of the map (in cells), or none where there is no ground (under
/// the sea or a lake, in a river) or the land keeps no metres (the old island's); `waters`, what
/// the waters of the place the spot is of do to its land (`living::Place::waters`): in a desert,
/// whose rivers water their floodplains (`living::DESERT`), the spot is the floodplain's or the
/// desert's, and where they rise over it in a season (`living::Place::rises`) it is wet under them
/// (the module's note).
pub fn site_at(g: &Ground, x: f32, z: f32, waters: Waters) -> Option<Site> {
    let (sea, water) = on_ground(g, x, z)?;
    let laid = g.laid.as_ref()?;
    if grid_at(&laid.marsh, g.gw, g.gh, x, z) > 0.5 {
        return Some(Site::Wet);
    }
    if (waters.rises > 0.0 && grid_at(&laid.metres, g.gw, g.gh, x, z) < waters.rises) || flooded(g, x, z) {
        return Some(if sea < SHORE || water < SHORE { Site::Shore } else { Site::Wet });
    }
    if waters.desert {
        let (grade, rise, _) = shape(g, x, z);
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
    let (grade, rise, slope) = shape(g, x, z);
    let metres = grid_at(&laid.metres, g.gw, g.gh, x, z);
    let tidal = sea < MOIST_WATER && metres < TIDE_REACH;
    Some(if grade <= SHADE_ROCK_GRADE && shade_of(waters, metres, slope) {
        // a slope that faces from the afternoon's sun, the forest-steppe's woods', however it
        // lies but the steepest (`shade_of`)
        Site::Fresh
    } else if grade > ROCK_GRADE || rise > ROCK_RISE {
        Site::Rock
    } else if grade > DRY_GRADE || rise > DRY_RISE {
        Site::Dry
    } else if rise < -MOIST_FALL || water < MOIST_WATER || world::flood_at(g, x, z) > 0.4 || tidal {
        Site::Moist
    } else if pan_of(waters.hardpan, metres, grade, rise) > 0.5 || waters.shaded.is_some_and(|s| s.band.share > 0.5) {
        // the thin soil over a hardpan, which the dry months dry through (`pan_at`); or the
        // forest-steppe's open ground off its shaded slopes, the steppe's, where it is more
        // steppe than not (`living::Band`)
        Site::Dry
    } else {
        Site::Fresh
    })
}

/// Whether a spot of a game's land goes under its river's floods in the year: the river whose
/// floods reach its cell (`conditions::Field::stages_at`) stands over its ground at its highest
/// month's stage (`newland::one_ground::OneGround::flood_over`). None on the showcase's lands,
/// whose places' waters rise by their own months (`living::Place::rises`), or where the one ground
/// is not drawn.
pub fn flooded(g: &Ground, x: f32, z: f32) -> bool {
    let (Some(one), Some(stages)) = (&g.one, g.conditions.stages_at(x, z)) else { return false };
    let high = stages.iter().cloned().fold(f32::MIN, f32::max);
    high > 0.0 && one.flood_over(x, z, high) > 0.0
}

/// Of a place whose slopes that face from the afternoon's sun hold a forest over some heights
/// (`living::Place::shaded`), how far a slope must fall toward the north-east (south of the
/// equator, the south-east) to be one of them, over the upper of those heights: one in sixteen,
/// as steep as a north or an east face of one in eleven. Between the two heights it must fall the
/// more steeply the lower it is, twice as steeply halfway, so that the forest's lower edge comes
/// down the steepest of them; under the lower, none is.
pub const SHADE_FALL: f32 = 0.0625;

/// How steep one of those slopes may be and still be the forest's, not rock: one in two and a
/// half. Its lie does not make it rock (`ROCK_RISE`), as it would elsewhere: the woods on Hustai's
/// north and east faces reach up to the ridges' crests, whose slopes stand over the land round
/// them, their soil held under the trees and the snow.
pub const SHADE_ROCK_GRADE: f32 = 0.4;

/// Whether a spot of a place's land is one of its shaded slopes (`living::Place::shaded`, in
/// `waters` over the showcase's sea), from its metres and its slope (`slope_at`): its fall toward
/// the north-east, or the south-east south of the equator, at least `SHADE_FALL` over its upper
/// height and more below it. The afternoon's sun, in the south-west (the north-west), is the
/// hotter, so of the faces turned from the sun the eastern keep the cooler: Hustai's West forest
/// stands on north- and east-facing slopes, its East forest on east-facing ones (Verhoeven et al.
/// 2018). On a planet, whose cells say how far they are forest-steppe and not where its heights
/// are (`living::Band`), a slope must fall the more steeply the less they are, twice as steeply at
/// half. None where the place has none.
pub fn shade_of(waters: Waters, metres: f32, slope: [f32; 2]) -> bool {
    let Some(Shade { band, toward }) = waters.shaded else { return false };
    let fall = -(slope[0] * toward[0] + slope[1] * toward[1]);
    fall * band.at(metres) > SHADE_FALL
}

/// How level the ground must be for a hardpan to lie under it (`pan_at`): steeper than the first
/// of `PAN_GRADE` (one in a hundred), or standing over or lying under the land round it by more
/// than the first of `PAN_RISE` (metres), the less of it, and none by the second. The ash the
/// Serengeti's hardpan set from lay on the level plains; the rain took it off the slopes, the
/// hills and the kopjes, and gathered it in the hollows with the soil it washed down.
pub const PAN_GRADE: [f32; 2] = [0.01, 0.03];
pub const PAN_RISE: [f32; 2] = [1.0, 3.0];

/// How far a spot of a place's land lies on its hardpan (`living::Place::hardpan`, in `waters`
/// over the showcase's sea), 0 to 1: as far as its metres are from the hardpan's lower height to
/// its upper, or on a planet as far as its cells have one (`living::Band`), on level ground
/// (`PAN_GRADE`, `PAN_RISE`); none where the place has none. Its trees
/// thin out as far (showcase/wilds.rs `plants`), and fresh ground over halfway is dry
/// (`site_at`).
pub fn pan_at(g: &Ground, x: f32, z: f32, waters: Waters) -> f32 {
    if waters.hardpan.is_none() || g.laid.is_none() {
        return 0.0;
    }
    let (grade, rise, _) = shape(g, x, z);
    pan_of(waters.hardpan, metres_at(g, x, z), grade, rise)
}

/// The same from a spot's metres and its lie (`shape`).
fn pan_of(hardpan: Option<Band>, metres: f32, grade: f32, rise: f32) -> f32 {
    let Some(band) = hardpan else { return 0.0 };
    let level = (1.0 - crate::living::smoothstep(PAN_GRADE[0], PAN_GRADE[1], grade)) * (1.0 - crate::living::smoothstep(PAN_RISE[0], PAN_RISE[1], rise.abs()));
    band.at(metres) * level
}

/// How many metres a spot of the map (in cells) stands over the sea, as the land keeps them
/// between its nodes; nought where it keeps none (the old island's).
pub fn metres_at(g: &Ground, x: f32, z: f32) -> f32 {
    match g.laid.as_ref() {
        Some(laid) if laid.metres.len() == g.gw * g.gh => grid_at(&laid.metres, g.gw, g.gh, x, z),
        _ => 0.0,
    }
}

/// Which way and how steeply the land rises at a spot: metres up for each metre east and each
/// metre south (the map's x and its z, its rows going south), over 100 m either side.
pub fn slope_at(g: &Ground, x: f32, z: f32) -> [f32; 2] {
    let Some(laid) = g.laid.as_ref() else { return [0.0; 2] };
    let m = |x: f32, z: f32| grid_at(&laid.metres, g.gw, g.gh, x, z);
    let d = 0.05;
    [(m(x + d, z) - m(x - d, z)) / (2.0 * d * CELL_M), (m(x, z + d) - m(x, z - d)) / (2.0 * d * CELL_M)]
}

/// The lie of the land at a spot: how steep it is (metres up for each metre along, over 100 m
/// either side) and how many metres it stands over the land round it (under nought: lies under),
/// the sea round it counted at its face; and which way it rises (`slope_at`).
pub fn shape(g: &Ground, x: f32, z: f32) -> (f32, f32, [f32; 2]) {
    let Some(laid) = g.laid.as_ref() else { return (0.0, 0.0, [0.0; 2]) };
    let m = |x: f32, z: f32| grid_at(&laid.metres, g.gw, g.gh, x, z);
    let [sx, sz] = slope_at(g, x, z);
    let grade = sx.hypot(sz);
    let round: f32 = (0..8)
        .map(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            m(x + AROUND * a.cos(), z + AROUND * a.sin()).max(0.0)
        })
        .sum::<f32>()
        / 8.0;
    (grade, m(x, z) - round, [sx, sz])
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

/// How the kinds of ground of a spot of land with conditions are worked out (`SiteGrid::over_map`):
/// from the lie of its land, as a place's whose waters do what they do to it (a game's land and the
/// showcase's real places'); or not at all, its ground fresh and level at a height, metres (the
/// showcase's land of biomes, each district at the height its place's months were kept at).
#[derive(Clone, Copy, Debug)]
pub enum Lie {
    Sited(Waters),
    Level(f32),
}

/// The kinds of ground over the map, as the ground's shader reads them (terrain.wesl
/// `conditions_ground`, conditions.rs): a texel to every eighth of a cell, each of four numbers: how
/// dry the ground is (fresh 0, dry a half, rock 1), how much of it is moist, how much is the
/// shore, and how many degrees colder it is than its place's months would be at the sea
/// (`cold_at`, from nought: the field's months are brought down to the sea, conditions.rs `layers`,
/// so that a spot is as warm by its own height whatever place's months it has, and the land
/// changes from one place's to the next with no step where their months were kept at heights
/// apart). Each is the mean of four spots inside the texel, softened over its neighbours, and the
/// shader reads between texels, so one kind goes into the next over a texel or two. They are kept
/// as half floats and not bytes: read between texels, a byte's steps of a sixteenth of a degree drew
/// the snow's edge in the texels' squares. The wet ground is the marsh's, which the ground's mesh
/// carries itself. Worked out only over the land that asks (`Lie`); fresh, and as cold as the sea's
/// level, elsewhere. Empty where there is no such land.
#[derive(Clone, Debug, Default)]
pub struct SiteGrid {
    pub w: usize,
    pub h: usize,
    pub texels: Vec<[f32; 4]>,
    /// and texel by texel, where the plants stand, how far it is the woods' floor and how far the
    /// open ground's grass, each over its mean on its kind of ground at its place (1 is as much as
    /// the mean), so that the woods' flowers and floor are drawn under the trees and the open
    /// ground's in the gaps (showcase wilds.rs `floors`; a game's, which go with its years, scatter.rs
    /// `YearMeshes::floors`); empty where none is worked out, which is the mean
    pub floors: Vec<[f32; 2]>,
}

impl SiteGrid {
    /// The kinds of ground over a map of `w` by `h` cells, worked out over each texel as `lie`
    /// says for its square (from its first corner to its far one, in cells): as the land of a place
    /// whose waters do what they do to it (`site_at`), or as level ground (`Lie`), and fresh where it
    /// says nothing. The wet ground under the waters that rise over the land in a season
    /// (`living::Place::rises`), which is no marsh's, is counted moist: the ground they leave, damp
    /// and dark with their silt.
    pub fn over_map(g: &Ground, w: usize, h: usize, lie: &(dyn Fn([f32; 2], [f32; 2]) -> Option<Lie> + Sync)) -> SiteGrid {
        use rayon::prelude::*;
        let (w, h) = (w * PER_CELL, h * PER_CELL);
        let step = 1.0 / PER_CELL as f32;
        let lies: Vec<Option<Lie>> = (0..w * h)
            .into_par_iter()
            .map(|k| {
                let (x0, z0) = ((k % w) as f32 * step, (k / w) as f32 * step);
                lie([x0, z0], [x0 + step, z0 + step])
            })
            .collect();
        if lies.iter().all(Option::is_none) {
            return SiteGrid::default();
        }
        let raw: Vec<[f32; 4]> = (0..w * h)
            .into_par_iter()
            .map(|k| {
                let (i, j) = (k % w, k / w);
                let (x0, z0) = (i as f32 * step, j as f32 * step);
                let waters = match lies[k] {
                    None => return [0.0; 4],
                    Some(Lie::Level(m)) => return [0.0, 0.0, 0.0, LAPSE * m],
                    Some(Lie::Sited(waters)) => waters,
                };
                let (mut dry, mut moist, mut shore, mut cold, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
                for (a, b) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (x, z) = (x0 + a * step, z0 + b * step);
                    let site = site_at(g, x, z, waters);
                    cold += cold_at(g, x, z, site, 0.0);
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
        // the snow ends follows the land and not the texels' squares; but level ground's, which is
        // its place's height's through and through, not
        let mut texels = blur(&blur(&raw, w, h, [1, 1, 1, 2]), w, h, [0, 0, 0, 2]);
        for (t, (r, l)) in texels.iter_mut().zip(raw.iter().zip(&lies)) {
            if matches!(l, Some(Lie::Level(_))) {
                t[3] = r[3];
            }
        }
        SiteGrid { w, h, texels, floors: Vec::new() }
    }

    /// The kinds of ground over every cell of the map with conditions (`Ground::conditions`), each
    /// worked out as its place's land (a game's: conditions.rs `of_land`).
    pub fn over_field(g: &Ground) -> SiteGrid {
        let f = &g.conditions;
        let waters: Vec<Waters> = f.places.iter().map(|p| p.waters()).collect();
        let lie = |lo: [f32; 2], hi: [f32; 2]| {
            let (x, z) = ((0.5 * (lo[0] + hi[0])) as usize, (0.5 * (lo[1] + hi[1])) as usize);
            let (k, _) = (*f.cells.get(z * f.w + x)?)?;
            Some(Lie::Sited(waters[k]))
        };
        SiteGrid::over_map(g, g.w, g.h, &lie)
    }

    /// The four numbers at a spot of the map (in cells), read between texels as the shader reads
    /// them; nought where there are none.
    #[allow(dead_code)]
    pub fn at(&self, x: f32, z: f32) -> [f32; 4] {
        between(&self.texels, self.w, self.h, x, z).unwrap_or([0.0; 4])
    }

    /// How far a spot of the map (in cells) is the woods' floor and how far the open ground's
    /// grass, over their means (`floors`), read between texels as the shader reads them; the mean
    /// where they are not worked out.
    #[allow(dead_code)]
    pub fn floor_at(&self, x: f32, z: f32) -> [f32; 2] {
        between(&self.floors, self.w, self.h, x, z).unwrap_or([1.0; 2])
    }
}

/// Each kind of ground's share of a spot, in `Site`'s order (rock, dry, fresh, moist, wet, shore),
/// as the ground's shader lays them (terrain.wesl `site_shares`, held to it by shader_twin.rs),
/// each over those before it: fresh into dry into rock by how dry the ground is, the rock coming
/// through in slabs; the moist hollows; the shore; and the marsh's wet ground. From the kinds of
/// ground's four numbers there (`SiteGrid::at`), the marsh's, and two noises of the spot's own.
pub fn shares(k: [f32; 4], marsh: f32, n: f32, fine: f32) -> [f32; 6] {
    use crate::fields::smoothstep;
    let laid = |w: [f32; 6], k: usize, a: f32| {
        let mut v = w.map(|s| s * (1.0 - a));
        v[k] += a;
        v
    };
    let slabs = k[0] + 0.35 * (fine - 0.5) + 0.15 * (n - 0.5);
    let w = laid([0.0, 0.0, 1.0, 0.0, 0.0, 0.0], 1, smoothstep(0.1, 0.45, k[0] + 0.2 * (n - 0.5)));
    let w = laid(w, 0, smoothstep(0.62, 0.8, slabs));
    let w = laid(w, 3, smoothstep(0.2, 0.7, k[1]));
    let w = laid(w, 5, smoothstep(0.3, 0.8, k[2]));
    laid(w, 4, smoothstep(0.25, 0.6, marsh))
}

/// Each kind of ground's share of a spot of the map (in cells), as the ground's shader lays them
/// (`shares`): by the kinds of ground's numbers there, the new land's marsh (`Laid::marsh`, which
/// the ground's mesh carries) and the shader's noises.
pub fn shares_at(g: &Ground, x: f32, z: f32) -> [f32; 6] {
    let marsh = g.laid.as_ref().map_or(0.0, |l| grid_at(&l.marsh, g.gw, g.gh, x, z));
    shares(g.sites.at(x, z), marsh, world::vnoise(x * 2.3, z * 2.3, 181), world::vnoise(x * 9.0, z * 9.0, 183))
}

/// How far a spot of the map (in cells) is the woods' floor and how far the open ground's grass on
/// a game's year's woods' floor (scatter.rs `YearMeshes::floors`, laid on a grid as wide and high
/// as the kinds of ground's: `lay_floors`), read between texels as the shader reads them
/// (`SiteGrid::floor_at`); the mean where they are not worked out.
pub fn floor_on(floors: &[[f32; 2]], w: usize, h: usize, x: f32, z: f32) -> [f32; 2] {
    between(floors, w, h, x, z).unwrap_or([1.0; 2])
}

/// The numbers of a grid of `w` by `h` texels, `PER_CELL` to a cell, at a spot of the map (in
/// cells), read between texels as the shader reads them; none where the grid is empty.
fn between<const N: usize>(texels: &[[f32; N]], w: usize, h: usize, x: f32, z: f32) -> Option<[f32; N]> {
    if texels.is_empty() {
        return None;
    }
    let (u, v) = (x * PER_CELL as f32 - 0.5, z * PER_CELL as f32 - 0.5);
    let (i, j) = (u.floor(), v.floor());
    let (fu, fv) = (u - i, v - j);
    let t = |a: f32, b: f32| texels[(b.clamp(0.0, h as f32 - 1.0) as usize) * w + a.clamp(0.0, w as f32 - 1.0) as usize];
    let (p, q, r, s) = (t(i, j), t(i + 1.0, j), t(i, j + 1.0), t(i + 1.0, j + 1.0));
    Some(std::array::from_fn(|c| (p[c] * (1.0 - fu) + q[c] * fu) * (1.0 - fv) + (r[c] * (1.0 - fu) + s[c] * fu) * fv))
}

/// How far each texel of a grid of `w` by `h` (`PER_CELL` to a cell) is the woods' floor and how
/// far the open ground's grass, over their means (`SiteGrid::floors`), from the plants' slots of a
/// land (each where it stands, in cells, and what it is: the showcase's real places', wilds.rs
/// `floors`, and a game's, scatter.rs `build_year_inner`): a texel is what the slot nearest it is,
/// within `reach` cells of it, and the mean, one of each, where none is; the shader reads between
/// texels.
pub fn lay_floors(slots: &[(bevy::math::Vec2, [f32; 2])], w: usize, h: usize, reach: f32) -> Vec<[f32; 2]> {
    let per = PER_CELL as f32;
    let reach = reach * per;
    let mut laid = vec![(reach * reach, [1.0f32; 2]); w * h];
    for &(at, floor) in slots {
        // (a texel's middle is half a texel in from its corner)
        let q = at * per - 0.5;
        let (i0, i1) = ((q.x - reach).ceil().max(0.0) as usize, ((q.x + reach).floor().max(0.0) as usize).min(w.saturating_sub(1)));
        let (j0, j1) = ((q.y - reach).ceil().max(0.0) as usize, ((q.y + reach).floor().max(0.0) as usize).min(h.saturating_sub(1)));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let d = bevy::math::Vec2::new(i as f32, j as f32).distance_squared(q);
                let t = &mut laid[j * w + i];
                if d < t.0 {
                    *t = (d, floor);
                }
            }
        }
    }
    laid.into_iter().map(|(_, floor)| floor).collect()
}

/// Numbers as half floats' bytes one after another (`half_bits`): a texture's data.
pub fn half_bytes(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(|v| half_bits(v).to_le_bytes()).collect()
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
    use rayon::prelude::*;
    (0..w * h)
        .into_par_iter()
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

    /// A hardpan lies under the level ground over its heights (`pan_at`): all of it over the
    /// upper, none under the lower, halfway between; and none on a slope, on a crest or in a
    /// hollow, nor where the place has none.
    #[test]
    fn a_hardpan_lies_under_the_level_ground_over_its_heights() {
        let pan = Some(Band { heights: Some([30.0, 60.0]), share: 1.0 });
        assert_eq!((pan_of(pan, 70.0, 0.0, 0.0), pan_of(pan, 20.0, 0.0, 0.0)), (1.0, 0.0));
        assert!((pan_of(pan, 45.0, 0.0, 0.0) - 0.5).abs() < 1e-6);
        // a slope of one in twenty, a crest and a hollow five metres over and under the land
        // round them, and a gentle swell of half a metre on a slope of one in two hundred
        assert_eq!((pan_of(pan, 70.0, 0.05, 0.0), pan_of(pan, 70.0, 0.0, 5.0), pan_of(pan, 70.0, 0.0, -5.0)), (0.0, 0.0, 0.0));
        assert_eq!(pan_of(pan, 70.0, 0.005, 0.5), 1.0);
        assert_eq!(pan_of(None, 70.0, 0.0, 0.0), 0.0);
        // a planet's cell three quarters hardpan has it so far everywhere on its level ground
        assert_eq!(pan_of(Some(Band { heights: None, share: 0.75 }), 5.0, 0.0, 0.0), 0.75);
    }

    /// A place's shaded slopes (`shade_of`) are those that fall toward the north-east, or the
    /// south-east south of the equator, steeply enough over the upper of its heights, more
    /// steeply between them and none under the lower; a slope facing the afternoon's sun is none,
    /// nor any where the place has none.
    #[test]
    fn the_shaded_slopes_face_from_the_afternoon_s_sun() {
        let north = Waters { shaded: Some(Shade::new(Band { heights: Some([300.0, 450.0]), share: 1.0 }, 47.7)), ..Waters::default() };
        // a fall of one in eight to the north (the land rising to the south, the map's z), to the
        // east, to the north-east, and to the south-west, over the upper height
        let (to_north, to_east, to_north_east, to_south_west) = ([0.0, 0.125], [-0.125, 0.0], [-0.0884, 0.0884], [0.0884, -0.0884]);
        for slope in [to_north, to_east, to_north_east] {
            assert!(shade_of(north, 500.0, slope), "{slope:?}");
        }
        assert!(!shade_of(north, 500.0, to_south_west));
        // a gentler fall to the north, one in twelve, is too gentle to the north-east by a little
        assert!(!shade_of(north, 500.0, [0.0, 0.083]));
        // halfway between the heights only a fall of more than one in eight to the north-east is,
        // and under the lower none
        assert!(!shade_of(north, 375.0, [-0.08, 0.08]) && shade_of(north, 375.0, [-0.1, 0.1]));
        assert!(!shade_of(north, 250.0, [-0.2, 0.2]));
        // south of the equator the south-east's
        let south = Waters { shaded: Some(Shade::new(Band { heights: Some([300.0, 450.0]), share: 1.0 }, -47.7)), ..north };
        assert!(shade_of(south, 500.0, [-0.0884, -0.0884]) && !shade_of(south, 500.0, to_north_east));
        assert!(!shade_of(Waters::default(), 500.0, to_north_east));
        // a planet's cell half forest-steppe has them at any height, falling twice as steeply
        let half = Waters { shaded: Some(Shade::new(Band { heights: None, share: 0.5 }, 47.7)), ..north };
        assert!(!shade_of(half, 0.0, [-0.08, 0.08]) && shade_of(half, 0.0, [-0.1, 0.1]));
    }
}
