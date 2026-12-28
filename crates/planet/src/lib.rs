//! The making of a planet (design pages 3 and 4), and picking a piece of it.
//!
//! Knows: rock, water, ice, sky, and where every ore came to lie and why.
//! Does not know: people, prices, towns. A planet would be the same with nobody on it.
//! Promises: the same settings make the same planet on every machine. A planet is
//! never changed once made; a changed one is another planet.
//!
//! There are no squares here. A planet is a net of some millions of points strewn
//! evenly over the ball, each joined to its neighbours. Rivers, plates, ice and
//! climate all work on that one net, and the region of a game is cut from it.

mod beds;
mod counts;
mod crust;
mod ice;
mod knobs;
mod making;
mod net;
mod place;
mod region;
mod rivers;
mod sky;
mod soil;
mod strata;
mod wear;
mod work;

use base::*;
use facts::Catalogue;
pub use beds::shape::SHOWS_TO_M;
pub use facts::Here;
pub use region::shores::{Shore, Shores, ShoresAsk};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Every setting of design page 3. All are shares or multipliers round a usual value,
/// so that any mixture makes a planet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub seed: u64,
    pub radius_km: f64,
    /// Kilometres between neighbours on the finished net. 0.7 is the usual.
    pub spacing_km: f64,
    // Plates and crust
    pub land: f64,
    pub continents: f64,
    pub plates: u32,
    pub plate_speed: f64,
    pub ages: u32,
    /// One, two, or chance (None).
    pub supercontinents: Option<u32>,
    pub hotspots: f64,
    pub islands: f64,
    pub axial_tilt: f64,
    pub stiff_crust: f64,
    pub deep_time: f64,
    // Water and ice
    pub warmth: f64,
    pub rain: f64,
    pub sky_squeeze: f64,
    pub wear: f64,
    pub young_ranges: f64,
    pub river_load: f64,
    pub wandering_rivers: f64,
    pub ice_ages: f64,
    pub sea_fall_m: f64,
    pub ice_cycles: u32,
    // In the ground
    pub coal: f64,
    pub ore: f64,
    pub oil: f64,
}

/// One setting as the screen needs it: where it stands, its ends, and which stage of
/// the making it changes, so that everything before that stage can be kept.
pub struct Knob {
    /// The field it turns. Its words are `planet.knob.<name>` and `tip.planet.knob.<name>`.
    pub name: &'static str,
    pub group: Group,
    pub lo: f64,
    pub hi: f64,
    pub usual: f64,
    pub get: fn(&Settings) -> f64,
    pub set: fn(&mut Settings, f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Group { Crust, Water, Ground }

impl Default for Settings {
    fn default() -> Self { knobs::usual() }
}

pub fn knobs() -> &'static [Knob] { &knobs::KNOBS }

/// Every number of the planet's nature that is given and does not come out, for the
/// screen of rules. A planet is made with the game's own.
pub fn givens() -> Vec<&'static Given> {
    [
        crust::GIVENS, crust::edges::GIVENS, sky::GIVENS, sky::wind::GIVENS, wear::GIVENS, wear::grade::GIVENS, wear::shore::GIVENS,
        ice::GIVENS, ice::sheet::GIVENS, ice::scour::GIVENS, ice::dust::GIVENS, strata::GIVENS, strata::stands::GIVENS, making::GIVENS,
        rivers::GIVENS, soil::GIVENS, beds::GIVENS, beds::places::GIVENS, beds::shape::GIVENS, place::GIVENS, region::GIVENS, region::card::GIVENS, region::offer::GIVENS,
    ]
    .iter()
    .flat_map(|list| list.iter().copied())
    .collect()
}

/// A direction from the middle of the planet, of length 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Way(pub [f32; 3]);

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LatLon {
    /// Degrees; north and east above nought.
    pub lat: f64,
    pub lon: f64,
}

/// The points and who is next to whom. Neighbours of a point run round it, turning left.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Net {
    pub points: Vec<Way>,
    /// Where each point's neighbours begin in `links`; one longer than `points`.
    pub starts: Vec<u32>,
    pub links: Vec<u32>,
    pub area_km2: Vec<f32>,
}

impl Net {
    /// Strews points evenly but without any pattern, and joins them.
    pub fn strew(radius_km: f64, spacing_km: f64, chance: Chance) -> Net { net::strew(radius_km, spacing_km, chance) }
    pub fn len(&self) -> usize { self.points.len() }
    pub fn is_empty(&self) -> bool { self.points.is_empty() }
    pub fn around(&self, p: usize) -> &[u32] {
        &self.links[self.starts[p] as usize..self.starts[p + 1] as usize]
    }
    /// The point nearest to a direction. Walks over the net from a guess.
    pub fn nearest(&self, to: Way) -> usize { net::nearest(self, to) }
}

/// What a point of the finished planet is like. One entry for each point of the net.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Skin {
    /// Metres above the sea of today.
    pub height: Vec<f32>,
    /// The rock at the surface, and how deep the loose stuff over it is, in metres.
    pub rock: Vec<RockId>,
    pub cover_m: Vec<f32>,
    /// Goodness of the soil before anybody ploughed it, 0 to 1.
    pub soil: Vec<f32>,
    /// Mean warmth of each month, °C, and rain, in units of 4 mm.
    pub warmth: Vec<[i8; 12]>,
    pub rain: Vec<[u8; 12]>,
    /// Cubic metres a second, mean of the year, and the month it is highest.
    pub flow: Vec<f32>,
    pub high_water: Vec<Month>,
    /// The point a drop of rain goes to next; itself at a river's end.
    pub down: Vec<u32>,
    pub water: Vec<Water>,
    /// How near the water in the ground is, 0 dry to 1 marsh.
    pub wet: Vec<f32>,
    /// Marks left by ice, 0 to 1.
    pub iced: Vec<f32>,
    /// Which of the old lands it was once part of, for what lives there.
    pub old_land: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Water {
    #[default]
    Dry,
    Sea,
    /// Which lake; its level is `Planet::lakes`.
    Lake(LakeId),
    Ice,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lake {
    pub level_m: f32,
    pub salt: bool,
    /// The point where it flows out, unless it is shut in.
    pub outlet: Option<u32>,
}

/// The planet as it was at the end of one age, on a coarser net, for the timeline.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Age {
    pub million_years_ago: f32,
    pub sea_m: f32,
    pub warmer_c: f32,
    pub height: Vec<f32>,
    pub plate: Vec<u8>,
    pub rock: Vec<RockId>,
    pub ice: Vec<bool>,
    pub swamp: Vec<bool>,
    pub flow: Vec<f32>,
    /// What happened, for the line under the globe: "Two continents meet".
    pub said: Vec<Said>,
}

/// A layer of rock under a place, from the surface down.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub rock: RockId,
    pub from_m: f32,
    pub to_m: f32,
    /// The age it was laid down in, counted from the first.
    pub age: u8,
}

/// A body of ore, where the planet's history left it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bed {
    pub key: Key,
    pub ore: OreId,
    pub origin: facts::Origin,
    pub age: u8,
    pub middle: Way,
    /// Its outline as seen from above.
    pub edge: Vec<Way>,
    /// Metres below the surface to its top, at the middle; how it dips, metres down for
    /// each kilometre, and toward which direction: 0 is east, turning towards north, in
    /// radians, as for a `Spot`.
    pub top_m: f32,
    pub dips_m_km: f32,
    pub dips_to: f32,
    pub thick_m: f32,
    /// Share of clean ore, and tonnes of clean ore, in the rich, ordinary and lean part.
    pub grade: [f32; 3],
    pub tonnes: [f64; 3],
    /// Does it reach the surface anywhere?
    pub shows: bool,
}

/// A finished planet.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Planet {
    pub name: String,
    /// The planet it was changed from.
    pub from: Option<String>,
    pub settings: Settings,
    pub here: Here,
    pub net: Net,
    pub skin: Skin,
    pub lakes: Table<LakeId, Lake>,
    pub beds: Table<BedId, Bed>,
    /// The coarser net the ages stand on, and the ages from first to last.
    pub old_net: Net,
    pub ages: Vec<Age>,
    /// Layers under each point of the coarser net.
    pub layers: Vec<Vec<Layer>>,
    /// Which settings were asked for from which age on: all that is needed to go back to
    /// an age and run on from there.
    pub(crate) asked: Vec<making::Asked>,
    /// What each age was like at each point of the coarser net: ore is found from it.
    pub(crate) past: strata::Past,
}

/// Whoever watches the making. Called from the thread that makes; must not wait.
pub trait Watch: Sync {
    /// A new line under the globe, and how far the work has come, 0 to 1.
    fn stage(&self, said: Said, share: f32);
    /// Something new to look at.
    fn look(&self, view: Arc<Glimpse>);
    /// True once the player has pressed stop. The age being made is finished first.
    fn stop(&self) -> bool { false }
}

/// The planet while it is being made, on whichever net it has at the time.
#[derive(Clone, Debug, Default)]
pub struct Glimpse {
    pub net: Arc<Net>,
    pub height: Vec<f32>,
    pub plate: Vec<u8>,
    pub ice: Vec<bool>,
    pub flow: Vec<f32>,
    pub sea_m: f32,
}

/// Nobody is watching.
pub struct Alone;
impl Watch for Alone {
    fn stage(&self, _: Said, _: f32) {}
    fn look(&self, _: Arc<Glimpse>) {}
}

/// Makes a planet: ten ages of plates, rain, rivers and ice, then the last ice, then
/// today's water, soil and sky. About a minute on an ordinary computer.
///
/// Pressing stop in the middle gives a planet all the same: it is closed as it stood at
/// the end of that age, on the coarser net, and [`remake`] can run on from there.
pub fn make(settings: &Settings, here: &Here, all: &Catalogue, watch: &dyn Watch) -> Planet {
    making::make(settings, here, all, watch)
}

/// Goes back to the end of an age, takes new settings and lets the making run on from
/// there. The planet given is left as it is. When only what lies in the ground was
/// changed the land stays, and it takes a second.
pub fn remake(from: &Planet, after_age: usize, settings: &Settings, all: &Catalogue, watch: &dyn Watch) -> Planet {
    making::remake(from, after_age, settings, all, watch)
}

/// Metres a second of the usual wind over open water so many degrees from the equator, on the mean
/// of the months. The belts follow the sun.
pub fn wind_ms(lat: f64) -> f64 { sky::usual_wind(lat) }

/// What a click on the planet tells.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place {
    pub at: LatLon,
    pub height_m: f32,
    pub rock: RockId,
    pub warmth: [f32; 12],
    pub rain_mm: [f32; 12],
    pub climate: Climate,
    pub water: Water,
    pub flow: f32,
    pub layers: Vec<Layer>,
    pub beds: Vec<BedId>,
}

/// Only a name for what came out of warmth and rain. No rule reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Climate {
    Ice, Tundra, NorthernForest, Temperate, DrySummer, Steppe, ColdDesert, HotDesert, Savanna, Monsoon, Rainforest,
}

impl Climate {
    pub fn of(warmth: &[f32; 12], rain_mm: &[f32; 12]) -> Climate { place::climate(warmth, rain_mm) }
}

impl Planet {
    pub fn place(&self, at: LatLon) -> Place { place::place(self, at) }
}

impl LatLon {
    pub fn way(self) -> Way { place::way(self) }
}
impl Way {
    pub fn lat_lon(self) -> LatLon { place::lat_lon(self) }
}

// ---------------------------------------------------------------- counting what came out

/// The kinds of rock by how they came about, as the counts tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laid {
    /// Granite and gneiss: the ground that everything else was laid on, or rose into.
    Old,
    /// Schist, slate, quartzite and marble.
    Baked,
    Lava,
    /// Limestone and chalk.
    Lime,
    /// Mud, sand and salt that were pressed to rock.
    Mud,
    /// What a spade can move.
    Loose,
}

/// A finished planet in numbers, for whoever works on the making. Shares are of the land.
#[derive(Clone, Debug, Default)]
pub struct Counted {
    pub land_km2: f64,
    /// What lies open, by [`Laid`]; and each rock by itself, the most first.
    pub open: [f64; 6],
    pub rocks: Vec<(RockId, f64)>,
    /// The solid rock under whatever loose ground lies on it, by [`Laid`].
    pub solid: [f64; 6],
    /// With limestone, chalk or marble less than 30, 100 and 500 metres down.
    pub lime: [f64; 3],
    /// Metres of soft rock, limestone among it, in the mean and in the middle.
    pub soft_m: f64,
    pub soft_middle_m: f64,
    /// Lower than 100, 200, 500, 1,000, 2,000 and 3,000 metres.
    pub under: [f64; 6],
    pub middle_m: f64,
    pub highest_m: f64,
    /// Leaning less than 1 in 100 to every neighbour; more than 1 in 10 to one of them.
    pub level: f64,
    pub steep: f64,
    /// Higher than 300 metres and leaning less than 1 in 50: tablelands and high plains.
    pub high_plain: f64,
    /// Kilometres of river with such ground at least 200 metres above it on a fifth of all
    /// that lies within three kilometres.
    pub canyon_km: f64,
    /// The longest of them: where its middle lies, how many kilometres of it lie within ten of that, and how far the
    /// rims stand above the river.
    pub canyons: Vec<(LatLon, f64, f64)>,
    /// Lakes beside the land without them, and the largest river, m³ a second.
    pub lakes: f64,
    pub largest_river: f64,
    /// How many beds of each ore, and the share of the land that has one within reach.
    pub ores: Vec<(OreId, usize, f64)>,
    pub ages: Vec<CountedAge>,
}

/// What one age did to the ground that is land today.
#[derive(Clone, Copy, Debug, Default)]
pub struct CountedAge {
    /// Shares that were shallow sea, swamp, desert, and rising range or volcanoes.
    pub sea: f64,
    pub swamp: f64,
    pub desert: f64,
    pub range: f64,
    /// Metres of solid rock taken off, and metres it laid that are still there.
    pub cut_m: f64,
    pub lime_left_m: f64,
    pub mud_left_m: f64,
}

impl Planet {
    /// Counts what the planet is made of. Takes a few seconds; no rule reads it.
    pub fn count(&self, all: &Catalogue) -> Counted { counts::count(self, all) }
}

// ---------------------------------------------------------------- picking a region

/// The sizes in which a region is offered. Whoever wants another draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// A handful of towns, whose years pass quickest.
    Small,
    /// Ten to twenty towns: as many as one can know by name.
    #[default]
    Usual,
    /// Twice the usual one, with more kinds of country in it and more in the ground.
    Large,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Small, Size::Usual, Size::Large];
    /// Kilometres from west to east and from south to north.
    pub fn km(self) -> [f64; 2] { region::size_km(self) }
}

/// The piece of the planet a game is played on. An outline of any shape; one that is offered
/// is a rectangle with north at the top.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Region {
    /// The middle, where the flat sheet touches the ball.
    pub middle: LatLon,
    pub outline: Ring,
}

impl Region {
    pub fn rectangle(middle: LatLon, wide_km: f64, tall_km: f64) -> Region { region::rectangle(middle, wide_km, tall_km) }
    /// From the ball to the flat sheet and back. True in the middle, a little
    /// stretched at the ends.
    pub fn to_spot(&self, way: Way, radius_km: f64) -> Option<Spot> { region::to_spot(self, way, radius_km) }
    pub fn to_way(&self, spot: Spot, radius_km: f64) -> Way { region::to_way(self, spot, radius_km) }
}

/// What one gets, said before one starts.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegionCard {
    pub area_km2: f64,
    pub land_share: f64,
    pub highest_m: f64,
    pub mean_m: f64,
    pub climates: Vec<(Climate, f64)>,
    /// Each kind of ground, the share of the land with it in reach, the key ones first.
    pub ores: Vec<(OreId, f64)>,
    pub crops: Vec<CropId>,
    pub warnings: Vec<Said>,
    /// Too long for a flat sheet, or over a pole. Then the game cannot start here.
    pub refused: Option<Said>,
}

impl Planet {
    /// The region of this size that is offered: what most goods are made from, good soil, and several
    /// climates.
    pub fn offer(&self, all: &Catalogue, size: Size) -> Region { region::offer(self, all, size) }
    /// A click: a region of this size there, grown until it holds enough land.
    pub fn region_at(&self, at: LatLon, size: Size) -> Region { region::region_at(self, at, size) }
    pub fn card(&self, region: &Region, all: &Catalogue) -> RegionCard { region::card(self, region, all) }
    /// Regions that hold two lands and a wide sea between them, the best first. Takes a second or two.
    pub fn shores(&self, all: &Catalogue, ask: &ShoresAsk) -> Vec<Shores> { region::shores::shores(self, all, ask) }
}
