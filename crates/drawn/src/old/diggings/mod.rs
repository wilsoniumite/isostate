//! What comes out of the ground other than by a quarry or an open pit: oil
//! and gas wells, brine and salt, the washing of river gravel, and the
//! underground mine by its age and its size, at work and long after.
//!
//! A digging is drawn from what the simulation holds of a working
//! (`mines::Working` in the core's mines.rs): the year it was opened, the
//! year it was given up, its hands, what it raises in a year and all it has
//! raised. How it is worked follows from the name of its sector (`dug`).
//! Depth is not drawn, as the simulation holds none.
//!
//! What stands there is computed from those numbers alone, never carried
//! over from the year before. A thing that has been put up stays where it
//! is as the working grows (the next well is drilled beyond the last, the
//! next tip is begun beside the old one), and is put up afresh in the style
//! of its day when it is worn out (`fitted`), each at a time of its own.

pub(crate) mod parts;
pub(crate) mod placer;
pub(crate) mod salt;
pub(crate) mod shaft;
pub(crate) mod wells;

pub use placer::{placer, Placer};
pub use salt::{saltern, Saltern};
pub use shaft::{mine, Frame, Mine, Ore};
pub use wells::{wells, Well, Wells};

use crate::old::hash::Seed;
use crate::old::kit::Detail;

/// How a sector's ground is dug.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dug {
    /// from the surface: a quarry or an open pit, which are drawn elsewhere
    Surface,
    /// down a shaft
    Shaft(Ore),
    /// by wells
    Well(Well),
    /// washed out of river gravel
    Placer,
    /// dried from brine in pans
    Saltern,
}

/// How a sector works its ground, by the name on its card in
/// data/matter/content.toml: nothing for one that digs no ground (a farm, a
/// wood, the fishery). It stands in for the word `method` that matter's
/// data/deposits.toml has for each deposit, until the export writes it on
/// the card; a test holds this table to that file.
pub fn dug(sector: &str) -> Option<Dug> {
    Some(match sector {
        "coalmine" => Dug::Shaft(Ore::Coal),
        "ironmine" => Dug::Shaft(Ore::Iron),
        "mine_volcanogenic_massive_sulfide"
        | "mine_native_copper_in_basalt"
        | "mine_layered_intrusion_chromite_and_platinum_reef"
        | "mine_podiform_chromite"
        | "mine_lode_tin"
        | "mine_tungsten_skarn"
        | "mine_lead_and_zinc_in_limestone"
        | "mine_sedimentary_exhalative_lead_zinc_and_silver"
        | "mine_epithermal_gold_and_silver"
        | "mine_cobalt_nickel_arsenide_and_silver_veins"
        | "mine_antimony_vein"
        | "mine_fluorspar_vein" => Dug::Shaft(Ore::Metal),
        "mine_oil_field" => Dug::Well(Well::Oil),
        "mine_natural_gas_field" => Dug::Well(Well::Gas),
        "mine_native_sulfur_in_salt_domes" => Dug::Well(Well::Sulphur),
        "mine_lithium_brine" => Dug::Well(Well::Brine),
        "mine_gold_placer" | "mine_tin_placer" => Dug::Placer,
        "saltern" => Dug::Saltern,
        "quarry"
        | "claypit"
        | "mine_nickel_laterite"
        | "mine_bauxite"
        | "mine_zinc_oxide_ore"
        | "mine_rare_metal_pegmatite"
        | "mine_carbonatite"
        | "mine_ion_adsorption_clay"
        | "mine_bedded_barite"
        | "mine_magnesite"
        | "mine_gypsum_bed"
        | "mine_cryolite_pegmatite" => Dug::Surface,
        _ => return None,
    })
}

/// A working as the simulation holds it, in the year it is seen.
#[derive(Clone, Copy, Debug)]
pub struct Working {
    /// the year it was opened (`Working::opened`)
    pub opened: i32,
    /// the year it is seen
    pub year: i32,
    /// the year it was given up, if it has been (`Working::left`)
    pub left: Option<i32>,
    /// its mean hands over the year (`Working::hands`), or in its last year if it has been left
    pub hands: f32,
    /// tonnes raised in the year (`Working::out`, in loads, by the good's `unit_t`), or in its last year
    pub out: f32,
    /// tonnes raised so far (`Working::heap`, likewise)
    pub raised: f32,
    /// when the town it lies in the land of came to know what dates its gear
    pub learnt: Learnt,
    /// how much of it to draw
    pub detail: Detail,
    pub seed: Seed,
}

impl Working {
    /// How many years it has been left, if it has.
    pub fn idle(&self) -> Option<i32> {
        self.left.map(|l| (self.year - l).max(0))
    }

    /// The last year it was at work.
    pub(crate) fn last(&self) -> i32 {
        self.left.unwrap_or(self.year).min(self.year).max(self.opened)
    }

    /// The year its `n`th thing that lasts `life` years was last put up afresh.
    pub(crate) fn fitted(&self, life: f32, n: i32) -> i32 {
        fitted(self.opened, self.last(), life, self.seed.pick(n))
    }
}

/// The year a working's town came to know each thing that changes how its
/// diggings look: the first year the record says so (`town_know` for an
/// idea, `use_rungs` for a machine's use), `NEVER` if it has not. What is
/// put up in a year is of the kind its town knew that year, so a region
/// that learns late has timber derricks late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Learnt {
    /// the idea `cable_tool`: an engine drills and pumps by a walking beam under a derrick
    pub cable_tool: i32,
    /// the idea `steel_frame`: a derrick, a headframe, a dredge may be built up of steel
    pub steel_frame: i32,
    /// the idea `nitrogen_works`: vessels that hold gas under great pressure
    pub nitrogen_works: i32,
    /// the idea `diesel_lorry`: a small oil engine that may be stood anywhere and left to run
    pub diesel_lorry: i32,
    /// the idea `articulated_lorry`: gravel is cheaper carried to the washing than the washing floated to it
    pub articulated_lorry: i32,
    /// the idea `cnc`: a tool steered by numbers, which a drill must be to reach several places from one pad
    pub cnc: i32,
    /// the first rung of the use `hoist`: steam winds and lifts
    pub hoist: i32,
    /// the first rung of the use `cutter`: electricity at the pit
    pub cutter: i32,
    /// its third rung, the power loader: more comes up one shaft than an old headframe can wind
    pub power_loader: i32,
    /// the first rung of the use `tractor`: pans are raked by machine
    pub tractor: i32,
}

/// The year of what a town has not come to know.
pub const NEVER: i32 = i32::MAX;

impl Learnt {
    /// The ideas and the uses' rungs above, by their names in data/matter, with
    /// the year history had each: the ideas' from content.toml's `history`; the
    /// uses' from tasks.toml, the hoist's from its idea.
    pub const NAMES: [(&'static str, i32); 10] = [
        ("cable_tool", 1859),
        ("steel_frame", 1890),
        ("nitrogen_works", 1905),
        ("diesel_lorry", 1924),
        ("articulated_lorry", 1964),
        ("cnc", 1972),
        ("hoist", 1763),
        ("cutter", 1920),
        ("power_loader", 1934),
        ("tractor", 1915),
    ];

    /// What a town knows, from the year it came to know each name.
    pub fn of(year: impl Fn(&str) -> i32) -> Learnt {
        Learnt {
            cable_tool: year("cable_tool"),
            steel_frame: year("steel_frame"),
            nitrogen_works: year("nitrogen_works"),
            diesel_lorry: year("diesel_lorry"),
            articulated_lorry: year("articulated_lorry"),
            cnc: year("cnc"),
            hoist: year("hoist"),
            cutter: year("cutter"),
            power_loader: year("power_loader"),
            tractor: year("tractor"),
        }
    }

    /// A town that learnt each thing when history did: the lab's, and a test's.
    pub fn as_history() -> Learnt {
        Learnt::of(|name| Learnt::NAMES.iter().find(|n| n.0 == name).map_or(NEVER, |n| n.1))
    }
}

/// The scrub that takes a place left for more than a generation: a bush at
/// each of the places, more of them the longer it has been left.
pub(crate) fn scrub(green: &mut crate::old::trees::Greenery, p: &parts::Pen, idle: Option<i32>, at: impl Iterator<Item = (f32, f32)>, seed: Seed) {
    let share = idle.map_or(0.0, |y| (y as f32 - 22.0) / 24.0);
    for (i, (x, z)) in at.enumerate() {
        let own = seed.pick(500 + i as i32);
        if share > own {
            let (dx, dz) = (0.02 * (own - 0.5), 0.02 * (seed.pick(600 + i as i32) - 0.5));
            let foot = p.r(x + dx, -0.002, z + dz);
            crate::old::trees::bush(green, &crate::old::site::Site::level(foot, 0.0), 0.55 + 0.45 * own, own * 6.0, p.pal);
        }
    }
}

/// The year a thing that lasts `life` years was last put up afresh, at a
/// place opened in `opened` and seen in `year`. `phase` (0 to 1) says when
/// in its life the first renewal falls, so that things that stand side by
/// side are not all renewed in one year.
pub fn fitted(opened: i32, year: i32, life: f32, phase: f32) -> i32 {
    let gone = phase * life;
    let turns = (((year - opened).max(0) as f32 + gone) / life).floor();
    ((opened as f32 + turns * life - gone).ceil() as i32).max(opened)
}

/// How many of a thing a working shows for so many tonnes a year: `first`
/// at `unit` tonnes, and about a third more for each doubling.
pub(crate) fn many(tonnes: f32, unit: f32, first: f32, least: usize, most: usize) -> usize {
    ((first * (tonnes.max(0.0) / unit).powf(0.42)).round() as usize).clamp(least, most)
}

/// How long a thing that has been left stands before it is cleared or falls, in years.
pub(crate) const STANDS: i32 = 12;
