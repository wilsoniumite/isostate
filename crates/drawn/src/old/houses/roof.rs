//! What a house is roofed with. The covering is settled when the house goes
//! up, by where it stands and what could be had that year: thatch on the
//! older lowland cottages, clay tile in the lowland, stone slates in the
//! hills, and blue slate from the quarries once it can be carried, which is
//! soonest where the railway has come. A roof then weathers in steps, a
//! quiet tint toward moss and lichen, each at ages of its own.

use crate::old::colour::{lerp, Rgba};
use crate::old::hash::Seed;
use crate::old::houses::Street;
use crate::old::palette::Palette;

/// What covers a roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Thatch,
    /// thick sandstone slates, as the hills have them
    StoneSlate,
    Tile,
    /// thin blue slate brought from far off
    Slate,
}

/// How a covering lies on a house: thatch steep and deep at the eaves, tile
/// steep, the heavy stone slates of the hills and the thin blue slate low.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lie {
    /// how high the ridge stands above the eaves, as a share of the house's depth
    pub rise: f32,
    /// how far it oversails the walls at the eaves and at the gable ends
    pub eaves: f32,
    pub verge: f32,
    /// how thick its edge is
    pub thick: f32,
}

impl Cover {
    /// What it is, in plain words.
    pub fn label(self) -> &'static str {
        match self {
            Cover::Thatch => "thatch",
            Cover::StoneSlate => "stone slate",
            Cover::Tile => "tile",
            Cover::Slate => "blue slate",
        }
    }

    pub fn lie(self) -> Lie {
        match self {
            Cover::Thatch => Lie { rise: 0.72, eaves: 0.0042, verge: 0.003, thick: 0.0034 },
            Cover::Tile => Lie { rise: 0.58, eaves: 0.003, verge: 0.0022, thick: 0.0012 },
            Cover::StoneSlate => Lie { rise: 0.46, eaves: 0.0026, verge: 0.0016, thick: 0.0018 },
            Cover::Slate => Lie { rise: 0.48, eaves: 0.0028, verge: 0.002, thick: 0.0009 },
        }
    }
}

/// A house's roof: what it is covered with and how weathered it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roof {
    pub cover: Cover,
    /// from 0, new, to 3, a century old
    pub weathering: u8,
}

/// Blue slate begins to reach the towns in this year, and by `SLATE_COMMON` most new roofs are of it.
pub const SLATE_FIRST: i32 = 1815;
pub const SLATE_COMMON: i32 = 1860;
/// New cottages in the lowland are thatched less and less up to this year, and not after.
pub const THATCH_LAST: i32 = 1800;

/// The year a house that was standing when the story opens, in `start`, was
/// built: some time in the sixty years before, by a number of its own.
pub fn built_before(start: i32, seed: Seed) -> i32 {
    start - (60.0 * (seed.u * 5.3 + seed.v * 3.1).fract()) as i32
}

impl Roof {
    /// The year the roof a house has in `year` was laid. A roof lasts from
    /// seventy to a hundred and ten years, by a number of the house's own,
    /// and is then laid again in what can be had that year: so the blue
    /// slate comes to the old middle of a town as well as to its new edges,
    /// a roof at a time.
    pub fn laid(built: i32, year: i32, seed: Seed) -> i32 {
        let life = 70 + (40.0 * (seed.u * 3.7 + seed.v * 11.3).fract()) as i32;
        built + (year - built).max(0) / life * life
    }

    /// The roof of a house built in the year `built`, as it is in `year`.
    /// `upland` is whether it stands in the hills; `by_rail` whether the
    /// railway had reached its ground when the roof was laid (see `laid`).
    /// `seed` is the house's own, so the same house has the same roof.
    pub fn of(built: i32, year: i32, upland: bool, by_rail: bool, seed: Seed) -> Roof {
        let laid = Roof::laid(built, year, seed);
        let pick = (seed.u * 13.37 + seed.v * 7.11).fract();
        let slate = if laid < SLATE_FIRST {
            0.0
        } else {
            (0.7 * ((laid - SLATE_FIRST) as f32 / (SLATE_COMMON - SLATE_FIRST) as f32).min(1.0) + if by_rail { 0.25 } else { 0.0 }).max(0.04)
        };
        // only a house's first roof is thatch
        let thatch = if upland || laid > built { 0.0 } else { (0.45 * (THATCH_LAST - built) as f32 / 50.0).clamp(0.0, 0.45) };
        let cover = if pick < slate {
            Cover::Slate
        } else if pick > 1.0 - thatch {
            Cover::Thatch
        } else if upland {
            Cover::StoneSlate
        } else {
            Cover::Tile
        };
        // a step every forty years, begun at an age of the house's own
        let age = (year - laid).max(0) as f32;
        Roof { cover, weathering: (((age + 30.0 * seed.v) / 40.0) as u8).min(3) }
    }

    /// The same roof on a house that has been raised or rebuilt: thatch does
    /// not go back on, and the new roof is of tile.
    pub fn rebuilt(self) -> Roof {
        if self.cover == Cover::Thatch { Roof { cover: Cover::Tile, weathering: self.weathering.min(1) } } else { self }
    }

    /// The colour of the roof: its covering's, in a tint of the house's own, weathered.
    pub fn colour(&self, pal: &Palette, seed: Seed) -> Rgba {
        self.colour_in(pal, seed, &Street::ALONE)
    }

    /// The same for a house in a street: the tint of its tiles or its slate
    /// runs in the street's family (`Street::family`), since a street was
    /// roofed from the same kiln or the same quarry.
    pub fn colour_in(&self, pal: &Palette, seed: Seed, street: &Street) -> Rgba {
        let tint = (seed.u * 29.3 + seed.v * 17.9).fract();
        let tint = match self.cover {
            Cover::Tile => street.choice(4, 5, tint, seed.pick(43)),
            Cover::Slate => street.choice(2, 6, tint, seed.pick(44)),
            _ => tint,
        };
        let w = self.weathering.min(3) as usize;
        match self.cover {
            Cover::Thatch => lerp(*pal.thatch.cottage, *pal.thatch.weathered, [0.0, 0.35, 0.7, 1.0][w]),
            Cover::StoneSlate => lerp(*pal.slate.stone, *pal.roofs.moss, [0.0, 0.1, 0.2, 0.3][w]),
            Cover::Tile => {
                let tile = [pal.roofs.tile_red, pal.roofs.tile_orange, pal.roofs.tile_red, pal.roofs.tile_dark][(tint * 4.0) as usize % 4];
                lerp(*tile, *pal.roofs.moss, [0.0, 0.1, 0.2, 0.3][w])
            }
            Cover::Slate => {
                let slate = if tint < 0.5 { pal.slate.house } else { pal.slate.town };
                lerp(*slate, *pal.roofs.moss, [0.0, 0.07, 0.14, 0.22][w])
            }
        }
    }
}
