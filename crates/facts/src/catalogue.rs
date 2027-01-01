//! The facts as the world reads them. Made once, before a game begins, by
//! `matter::work_out`; copied into the game; changed afterwards only by a player's
//! edit to a recipe or a good.

pub use crate::load::Lies;
pub use crate::raw::{
    BuildKind, Does, Draught, Effect, FarmWork, FieldWork, Fodder, Formed, Grows, Limits, Measure, Medium, Mine, Origin, PlantFood, PlantShape, Strays, Task, Tells, Travels,
    TurnsBy, Upholds, Worked,
};
use base::*;
use serde::{Deserialize, Serialize};

/// Everything there is to know about what the world is made of and what can be done
/// with it. Shared by all, changed by none of the parts.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Catalogue {
    pub goods: Table<GoodId, Good>,
    /// Every way of making, from all three levels. Nothing says which level.
    pub recipes: Table<RecipeId, Recipe>,
    pub builds: Table<BuildId, Build>,
    pub helpers: Vec<Helper>,
    pub materials: Table<MaterialId, Material>,
    pub trades: Table<TradeId, Trade>,
    pub wants: Table<WantId, Want>,
    pub sicknesses: Vec<Sickness>,
    pub ideas: Table<IdeaId, Idea>,
    pub laws: Table<LawId, Law>,
    pub way_kinds: Table<WayKindId, WayKind>,
    pub crops: Table<CropId, Crop>,
    pub herds: Table<HerdId, Herd>,
    pub plants: Table<PlantId, Plant>,
    pub animals: Table<AnimalId, Animal>,
    pub rocks: Table<RockId, Rock>,
    pub ores: Table<OreId, Ore>,
    /// What everything is made of, for whoever counts.
    pub stuffs: crate::Stuffs,
    /// Everything a market can trade.
    pub wares: Table<WareId, Ware>,
    /// Where the numbers of recipes and builds come from ([`Recipe::told`]). Each text stands once,
    /// however many ways were written out of one entry.
    pub told: Vec<Told>,
    /// Newtons a kilogram, beside Earth at 1. Belongs to the planet; hauling and
    /// spans were worked out with it.
    pub gravity: f64,
    /// Weight of the air beside Earth at 1: what tall things were built against.
    pub air: f64,
    /// Filled by [`Catalogue::index`].
    pub find: Find,
}

/// Ways to look things up that are wanted all the time.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Find {
    pub good: std::collections::BTreeMap<String, GoodId>,
    pub build: std::collections::BTreeMap<String, BuildId>,
    pub trade: std::collections::BTreeMap<String, TradeId>,
    pub want: std::collections::BTreeMap<String, WantId>,
    pub idea: std::collections::BTreeMap<String, IdeaId>,
    pub law: std::collections::BTreeMap<String, LawId>,
    pub way_kind: std::collections::BTreeMap<String, WayKindId>,
    pub crop: std::collections::BTreeMap<String, CropId>,
    pub ore: std::collections::BTreeMap<String, OreId>,
    /// The recipes that make a good, and those that take it.
    pub made_by: Table<GoodId, Vec<RecipeId>>,
    pub used_by: Table<GoodId, Vec<RecipeId>>,
    /// The goods that serve a want.
    pub serves: Table<WantId, Vec<GoodId>>,
    pub good_ware: Table<GoodId, WareId>,
    /// Is a good raw: what fields, herds, woods, waters and pits give, and what is picked up when
    /// something is worn out? Such things find a new price at every market. All others are made, and
    /// stand on a shelf with their price on them (`market`).
    pub raw: Table<GoodId, bool>,
    pub trade_ware: Table<TradeId, WareId>,
    /// What people of every trade have in their hands and use up by the hour ([`load::KIT`]).
    pub kit: Option<GoodId>,
    /// Is a good that, or what a beast has on its feet ([`Good::uses_up`])?
    pub is_kit: Table<GoodId, bool>,
}

/// Something a market trades. Goods, work, rooms, ground and loans all meet their
/// buyers in the same way (Stella, 22 Dec 2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Ware {
    /// By the good's own measure.
    Good(GoodId),
    /// By the hour.
    Hours(TradeId),
    /// A room for a month.
    Room(RoomKind),
    /// A square metre for a year.
    Ground(GroundKind),
    /// A pound for a year. The price is the rate: 0.05 of a pound.
    Loan(LoanKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RoomKind {
    /// To live in, in one of the streets of a town.
    Home,
    /// At the front of a house, to sell in.
    Shop,
    /// To live in, in the lane of a village out on a town's land. Whoever has work in the town has no use for one, unless he
    /// can get there and back in a day, and whoever has his work out there none for a room in the town: so the two have rents of their own.
    Lane,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GroundKind {
    /// Inside a town or on its edge, for walls.
    Town,
    /// Level ground for works, by water, road or rail.
    Works,
    Farm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LoanKind {
    /// Against goods or land that can be sold: asks little.
    Safe,
    /// Against a plant or a plan: asks what waiting and risk are worth.
    Venture,
}

impl Ware {
    pub const ROOMS: [RoomKind; 3] = [RoomKind::Home, RoomKind::Shop, RoomKind::Lane];
    pub const GROUNDS: [GroundKind; 3] = [GroundKind::Town, GroundKind::Works, GroundKind::Farm];
    pub const LOANS: [LoanKind; 2] = [LoanKind::Safe, LoanKind::Venture];
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Good {
    pub key: Key,
    pub name: String,
    pub family: String,
    pub measure: Measure,
    /// Tonnes in one measure.
    pub weight_t: f64,
    pub bulk_m3: f64,
    /// Share lost to spoiling in a day.
    pub spoils_a_day: f64,
    pub travels: Travels,
    pub serves: Vec<(WantId, f64)>,
    /// The most of a want that can come of it, as a share. 1 for nearly everything.
    pub at_most: f64,
    /// Of what is only spread, fried or stirred in: a number for its kind, and the most of all that somebody eats that can come of
    /// everything of that kind.
    pub stirred_in: Option<(u8, f64)>,
    /// The want it is bought for, if that does not hang on what things cost.
    pub bought_for: Option<WantId>,
    /// The good that whoever has this one has had as well.
    pub counts_as: Option<GoodId>,
    /// Of what carries people, from door to door.
    pub km_an_hour: f64,
    pub lasts_years: f64,
    pub needs_at_home: Vec<GoodId>,
    pub uses: Vec<(GoodId, f64)>,
    /// What one of it uses up by its work until it is worn out: a horse its shoes. It stands already on every list on which the horse stands.
    pub uses_up: Vec<(GoodId, f64)>,
    /// A metre of the pipe or wire through which it comes to the houses of a street.
    pub laid_as: Option<BuildId>,
    pub novelty: bool,
    /// Megajoules in one measure and how hot it burns, if it is a fuel.
    pub burns: Option<Burns>,
    /// What it gives at the shaft and asks for that, if it turns a wheel.
    pub turns: Option<Turns>,
    /// Hay, straw, cake: what it counts for in a manger.
    pub fodder: Option<Fodder>,
    /// What a field has of it, if it is spread on one.
    pub plant_food: Option<PlantFood>,
    /// For scrap, rags and old paper: of which stuffs it is what is left, and what share by
    /// weight is picked up. What a thing leaves follows from it (`matter::leavings`).
    pub left_of: Option<(Vec<GoodId>, f64)>,
    pub cure: Option<Cure>,
    /// How it brings word of others, if it does.
    pub tells: Option<Tells>,
    /// Leaf that is smoked.
    pub smoked: bool,
    pub common: Option<i32>,
    pub wikipedia: Option<String>,
    pub mark: Mark,
}

/// What heals and is no hour of anybody's. The fields mean what they do at [`crate::raw::Cure`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cure { pub a_head: f64, pub by: Option<(GoodId, f64)>, pub keeps_years: f64 }

/// A fever that goes about, as [`crate::raw::Sickness`] has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sickness {
    pub key: Key,
    pub name: String,
    pub often: f64,
    pub by_water: f64,
    pub by_hunger: f64,
    /// The young, the grown, the old.
    pub hits: [f64; 3],
    pub safe_years: f64,
    pub held_by: Option<GoodId>,
    pub held_from: Option<IdeaId>,
    pub cured_by: Option<GoodId>,
    pub wikipedia: Option<String>,
}

impl Good {
    /// Is it electricity? Warmth is sold by the megawatt hour too, but nothing turns by it.
    pub fn is_current(&self) -> bool { self.measure == Measure::Mwh && self.travels == Travels::Wire }
    /// A gas is counted by the thousand cubic metres, and all else that is counted by the cubic metre by one.
    pub fn by_the_thousand(&self) -> bool { self.measure == Measure::CubicMetre && self.bulk_m3 >= 1000.0 }
    /// Cubic metres of a room that a measure of it takes up. What goes in sacks, boxes and barrels lies under a roof; coal, timber, stone and hay are thrown on a
    /// heap in the yard, gas keeps in a holder and cattle on a common.
    pub fn under_a_roof_m3(&self) -> f64 { if matches!(self.travels, Travels::Sacks | Travels::Boxed | Travels::Tank) { self.bulk_m3 } else { 0.0 } }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Burns { pub mj: f64, pub reaches_c: f64, pub smoke: f64 }

/// An engine, a wheel, a beast: whatever turns, lifts and crushes. Whoever needs power takes
/// what gives it cheapest there, bare hands ([`crate::HAND_KW`]) among them. What each number
/// means stands at [`crate::raw::Turns`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turns {
    pub by: TurnsBy,
    pub kw: f64,
    pub life_hours: f64,
    pub year_hours: f64,
    pub uses: f64,
    /// Empty for what is fed with nothing that burns, and for a boiler, which takes anything.
    pub feed: Vec<GoodId>,
    pub minding: f64,
    pub upkeep_share: f64,
    pub only_pumps: bool,
}

/// Hours of one trade doing one task.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hours { pub trade: TradeId, pub task: Task, pub hours: f64 }

/// What whoever wrote an entry says of its numbers, for the pages. No rule reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Told {
    pub source: String,
    /// Fields that are surer than the rest, as the files name them: "hours", "takes.charcoal".
    pub surer: Vec<(String, Mark)>,
}

/// One way to make things. All amounts are for one run, as fractions of a measure;
/// they become whole [`Amount`]s when a run is carried out.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipe {
    pub key: Key,
    pub name: String,
    /// The main product first. By-products follow, each a good with a price of its own.
    pub makes: Vec<(GoodId, f64)>,
    /// What is left that nobody has a use for, in tonnes: it goes on the heap.
    pub waste_t: f64,
    pub takes: Vec<(GoodId, f64)>,
    pub hours: Vec<Hours>,
    pub heat_mj: f64,
    pub heat_c: f64,
    /// Fuels hot and clean enough. The cheapest in the place is burnt.
    pub fuels: Vec<GoodId>,
    pub power_kwh: f64,
    /// Of that, what lifts water out of the ground, which an engine without a wheel can do as well.
    pub pumps_kwh: f64,
    pub electric_kwh: f64,
    pub plant: Option<BuildId>,
    pub runs_a_year: f64,
    /// For how many months of the year whoever works up what is reaped once a year is at it. Nought: all the year.
    pub campaign_months: f64,
    pub wears: Vec<(GoodId, f64)>,
    pub water_m3: f64,
    pub days: f64,
    pub knows: Vec<IdeaId>,
    pub at_home: bool,
    pub joins: bool,
    pub sky: Option<crate::raw::BySky>,
    /// Trades whose work it does without. A law may keep that work for them.
    pub spares: Vec<TradeId>,
    /// How what is made this way brings word of others, where that is not as the good says.
    pub tells: Option<Tells>,
    /// For a mine: which ore it wants under it.
    pub digs: Option<OreId>,
    /// And how deep that lies, and how rich it is. One way of digging is written out for
    /// several stretches of depth and richness ([`crate::load::suits`]).
    pub lies: Option<Lies>,
    /// That of its weakest number, those of the parts asked for by property among them.
    pub mark: Mark,
    /// Which of [`Catalogue::told`] says where its numbers come from.
    pub told: u32,
    /// Forbidden by the player. Kept, so that the card can say so.
    pub forbidden: bool,
}

impl Recipe {
    pub fn main(&self) -> GoodId { self.makes[0].0 }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Build {
    pub key: Key,
    pub name: String,
    pub kind: BuildKind,
    pub parts: Vec<BuildPart>,
    pub hours: Vec<Hours>,
    pub floor_m2: f64,
    pub yard_m2: f64,
    pub steepest: f64,
    pub weighs_t_m2: f64,
    pub months: f64,
    pub sizes: [f64; 2],
    pub crew: Vec<Hours>,
    pub knows: Vec<IdeaId>,
    /// How a mine gets at its ore. None for whatever takes nothing out of the ground.
    pub mine: Option<Mine>,
    /// For what carries a way: how high it stands, or how far a lock lifts, in metres.
    pub high_m: f64,
    /// For a bridge: metres from one pier to the next.
    pub span_m: f64,
    pub rooms: f64,
    pub storeys: [u32; 2],
    pub leaks_warmth: f64,
    /// It is put into walls that stand, and has none of its own.
    pub within: bool,
    /// A family can put it up by itself, out of what lies on its ground.
    pub own_hands: bool,
    /// Nobody builds it for others to live in.
    pub for_oneself: bool,
    pub mark: Mark,
    /// Which of [`Catalogue::told`] says where its numbers come from.
    pub told: u32,
}

/// A part with its goods. Where a property asked for could be met by several
/// materials there is one entry in `ways` for each, and whoever builds takes the one that
/// is cheapest to own: what it costs, for each year that it lasts, at their own patience
/// (`TREATIES.md`, 40). Every part of a build in the catalogue has at least one way.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildPart {
    pub name: String,
    pub ways: Vec<PartWay>,
    /// Walls, floors or a roof: what is left standing when everything that worked in it has been
    /// carried out, and serves for something else.
    pub shell: bool,
    pub grows: Grows,
    /// Years it lasts as it is usually made. What one way of making it lasts stands there.
    pub years: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PartWay {
    pub material: Option<MaterialId>,
    pub goods: Vec<(GoodId, f64)>,
    pub hours: Vec<Hours>,
    /// To raise it to its place (`TREATIES.md`, 34).
    pub power_kwh: f64,
    /// Years until it has to be made again: as long as its material stands the weather, if it
    /// is out in it, and no longer than its use lets it.
    pub years: f64,
    pub knows: Vec<IdeaId>,
}

/// Which of the ways of a part something was built by, and the material that shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    pub way: u16,
    pub material: Option<MaterialId>,
}

impl BuildPart {
    /// The way that a bill was reckoned with. Of a part that nobody can say anything about, the first.
    pub fn made(&self, by: Option<Made>) -> Option<&PartWay> { by.and_then(|m| self.ways.get(m.way as usize)).or_else(|| self.ways.first()) }
}

impl Grows {
    /// How much of a part a build of this size needs, beside size 1.
    pub fn at(self, size: f64) -> f64 {
        match self {
            Grows::Volume => size,
            Grows::Skin => maths::pow(size, 2.0 / 3.0),
            Grows::Edge => maths::cbrt(size),
            Grows::Once => 1.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Helper {
    pub key: Key,
    pub name: String,
    pub good: GoodId,
    pub task: Task,
    /// Empty lists mean any.
    pub trades: Vec<TradeId>,
    pub recipes: Vec<RecipeId>,
    /// Of what those trades make, the only recipes it is of use for, in order. Empty: all.
    pub of: Vec<RecipeId>,
    /// On a farm: which parts of the work it takes. Empty for all others.
    pub does: Vec<FarmWork>,
    pub share: f64,
    pub does_hours: f64,
    pub minding: Vec<Hours>,
    pub life_hours: f64,
    pub power_kwh: f64,
    pub burns: Vec<(GoodId, f64)>,
    pub upkeep_share: f64,
    pub knows: Vec<IdeaId>,
}

impl Helper {
    /// Is it of use to a trade in a way of making, or in work that stands in no recipe? The machines of a trade stand where
    /// it is hired: at a kitchen table only what names the very way is of use, and whoever asks for one looks at `recipes` alone.
    pub fn helps(&self, trade: TradeId, recipe: Option<RecipeId>) -> bool {
        self.trades.is_empty() && self.recipes.is_empty()
            || self.trades.contains(&trade) && recipe.is_none_or(|r| self.of.is_empty() || self.of.binary_search(&r).is_ok())
    }
    /// Does it name this very way of making?
    pub fn names(&self, recipe: RecipeId) -> bool { self.recipes.binary_search(&recipe).is_ok() }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Material {
    pub key: Key,
    pub name: String,
    pub good: GoodId,
    pub density: f64,
    pub crush: f64,
    pub pull: f64,
    pub bend: f64,
    pub stiff: f64,
    pub hard: f64,
    pub conducts: f64,
    pub heat: f64,
    pub serves_to_c: f64,
    /// Kilojoules a cubic metre that it holds as a magnet.
    pub magnet_kj_m3: f64,
    pub lasts: f64,
    pub work_hours: [f64; 2],
    pub can: Vec<String>,
    pub with: Vec<(GoodId, f64)>,
    pub mark: Mark,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trade {
    pub key: Key,
    pub name: String,
    pub does: Vec<(Task, f64)>,
    pub usual_for: Vec<Task>,
    pub school_years: f64,
    pub work_years: f64,
    /// Of the years at school, those at a university.
    pub study_years: f64,
    pub strength: f64,
    pub at_home: bool,
    /// Killed at it in a year, of a thousand. None: as many as in most work.
    pub killed: Option<f64>,
    /// Tonnes of hand tools ([`Find::kit`]) that its hands use up in an hour.
    pub kit_t_h: f64,
}

impl Trade {
    /// Is it a trade for which one is bound to a master for years, and which therefore has members who can let others in or keep them out? Nobody ever kept
    /// anybody from what is learnt at home or in a season.
    pub fn asks_a_master(&self) -> bool { !self.at_home && self.work_years >= 2.0 }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Want {
    pub key: Key,
    pub name: String,
    pub order: u32,
    pub least: f64,
    pub enough: f64,
    pub by_work: f64,
    pub sates: f64,
    pub weight: f64,
    pub by_cold: f64,
    pub young: f64,
    pub old: f64,
    pub swaps: f64,
    /// Hours a year that are given to it, if it is a want for hours.
    pub hours: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Idea {
    pub key: Key,
    pub name: String,
    pub branch: String,
    /// The player can move it. The people of the region are never told.
    pub year: i32,
    pub after: Vec<IdeaId>,
    pub in_use: Vec<Vec<GoodId>>,
    /// Ideas of one craft share a number.
    pub craft: u32,
    pub effects: Vec<Effect>,
    pub wikipedia: Option<String>,
    /// What it opens, for its card and for whoever asks what a region lost.
    pub opens_recipes: Vec<RecipeId>,
    pub opens_builds: Vec<BuildId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Law {
    pub key: Key,
    pub name: String,
    pub answers: Vec<LawAnswer>,
    /// Who upholds it, and how things are where nobody does.
    pub upheld_by: Option<Upholds>,
    pub without: Vec<Effect>,
    pub wikipedia: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LawAnswer {
    pub key: Key,
    pub name: String,
    pub year: Option<i32>,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WayKind {
    pub key: Key,
    pub name: String,
    pub medium: Medium,
    pub wide_m: f64,
    pub steepest: f64,
    pub tightest_m: f64,
    pub metre: Vec<(BuildId, f64)>,
    /// What carries it over water that anybody can cross, and what does where the water is wide and deep, so
    /// that piers in it cost more than longer beams.
    pub bridge: Option<BuildId>,
    pub wider: Vec<BuildId>,
    pub viaduct: Option<BuildId>,
    pub tunnel: Option<BuildId>,
    pub lock: Option<BuildId>,
    pub ferry: Option<BuildId>,
    pub rope: Option<BuildId>,
    pub deepest_cut_m: f64,
    pub carriers: Vec<Carrier>,
    pub worn: bool,
    pub fades_years: f64,
    pub betters: Vec<WayKindId>,
    pub knows: Vec<IdeaId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Carrier {
    pub key: Key,
    pub name: String,
    pub vehicle: Option<GoodId>,
    pub life_km: f64,
    pub carries_t: f64,
    pub seats: f64,
    pub km_an_hour: f64,
    pub hours_a_day: f64,
    pub crew: Vec<(TradeId, f64)>,
    pub spares: Vec<TradeId>,
    pub burns: Vec<(GoodId, f64)>,
    pub climb: f64,
    pub load_hours_t: f64,
    pub fills_t_day: f64,
    pub knows: Vec<IdeaId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Crop {
    pub key: Key,
    pub name: String,
    pub gives: Vec<(GoodId, f64)>,
    pub limits: Limits,
    pub yields_t_ha: f64,
    /// Tonnes that are sown on a hectare, by the good.
    pub seed_t_ha: Vec<(GoodId, f64)>,
    pub fears: Vec<Fear>,
    pub hours: Vec<(FieldWork, f64)>,
    /// Is it lifted, as roots, cane and cabbages are, and not picked piece by piece?
    pub lifts: bool,
    pub sown: Month,
    pub reaped: Month,
    pub takes_npk: [f64; 3],
    pub waits_years: f64,
    pub knows: Vec<IdeaId>,
}

/// A way in which a season harms a crop. The months are counted from where the crop's own year
/// begins or ends: on from the month in which it is sown, or back from the one in which it is reaped,
/// whichever is nearer. So they go with it where it is sown or reaped at another time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fear {
    pub side: Strays,
    pub from: Anchor,
    /// How many months.
    pub months: u8,
    /// The share of the crop that is lost when half of the usual rain falls in them, or half as
    /// much again, or when they are two degrees colder or warmer than usual.
    pub costs: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anchor {
    /// The first of its months is so many after the sowing.
    Sown(u8),
    /// The last of its months is so many before the reaping.
    Reaped(u8),
}

impl Crop {
    /// Which part of a farm's work something is that it asks for. Whatever leaves straw is cut as corn is.
    pub fn on_farm(&self, work: FieldWork, straw: Option<GoodId>) -> FarmWork {
        match work {
            FieldWork::Plough => FarmWork::Plough,
            FieldWork::Sow => FarmWork::Sow,
            FieldWork::Weed => FarmWork::Weed,
            FieldWork::Thresh => FarmWork::Thresh,
            FieldWork::Hay => FarmWork::Hay,
            FieldWork::Water => FarmWork::Water,
            FieldWork::Reap if self.gives.iter().any(|g| Some(g.0) == straw) => FarmWork::Reap,
            FieldWork::Reap => if self.lifts { FarmWork::Lift } else { FarmWork::Pick },
        }
    }
    /// What a hectare leaves that bears so many tonnes of the main good, when the seed for the
    /// next one is taken off it.
    pub fn leaves(&self, tonnes: f64) -> Vec<(GoodId, f64)> {
        self.gives.iter().map(|(good, each)| {
            let seed = self.seed_t_ha.iter().find(|s| s.0 == *good).map_or(0.0, |s| s.1);
            (*good, (tonnes * each - seed).max(0.0))
        }).collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Herd {
    pub key: Key,
    pub name: String,
    pub good: GoodId,
    pub gives: Vec<(GoodId, f64)>,
    pub killed: Vec<(GoodId, f64)>,
    /// What one of the young gives that is killed in its first weeks, and the share of them that
    /// is brought up.
    pub calf: Vec<(GoodId, f64)>,
    pub reared: f64,
    pub eats_t: f64,
    pub grass: f64,
    pub young_a_year: f64,
    pub grown_years: f64,
    pub hours_a_year: f64,
    pub limits: Limits,
    pub walks_km: f64,
    /// How it draws beside a horse, if it does.
    pub draught: Option<Draught>,
    /// Beasts of which other good can be broken to the same work.
    pub broken_from: Option<GoodId>,
    pub knows: Vec<IdeaId>,
}
impl Herd {
    /// Mouths for each grown one, itself among them, when this share of the young is brought up. A
    /// growing beast eats `young_eat` of what a grown one does. Whoever keeps a grown beast keeps
    /// its young until they are grown, and what goes to the butcher in its first weeks lives on its
    /// mother's milk, which is already taken off what she gives.
    pub fn mouths(&self, reared: f64, young_eat: f64) -> f64 { 1.0 + self.young_a_year * reared * self.grown_years * young_eat }
    /// Everything that one of them ever leaves behind, alive or dead.
    pub fn leaves(&self) -> impl Iterator<Item = GoodId> + '_ { self.gives.iter().chain(&self.killed).chain(&self.calf).map(|g| g.0) }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plant {
    pub key: Key,
    pub name: String,
    pub shape: PlantShape,
    pub limits: Limits,
    pub likes: Vec<RockId>,
    pub tall_m: f64,
    pub grown_years: f64,
    pub timber_m3_ha: f64,
    pub hard: bool,
    pub sheds: bool,
    pub flowers: Option<Month>,
    pub home: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Animal {
    pub key: Key,
    pub name: String,
    pub limits: Limits,
    pub lives: Vec<String>,
    pub weight_kg: f64,
    pub room_km2: f64,
    pub together: u32,
    pub bears_people: f64,
    pub home: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rock {
    pub key: Key,
    pub name: String,
    pub wears: f64,
    pub density: f64,
    pub dig_hours_m3: f64,
    pub needs_powder: bool,
    pub bears_t_m2: f64,
    pub leaks: f64,
    pub soil: f64,
    pub good: Option<GoodId>,
    pub also: Vec<GoodId>,
    pub ink: String,
}

impl Ore {
    /// Does it lie only where people left it? No planet has any, and nobody can count on it.
    pub fn is_old(&self) -> bool { self.formed.iter().any(|f| f.origin == Origin::LeftByPeople) }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ore {
    pub key: Key,
    pub name: String,
    pub good: GoodId,
    /// The element it is wanted for, by the chemist's sign, as in [`crate::Here::common`].
    pub wanted_for: Option<String>,
    /// As on Earth. How much more of it and how much richer it is on a planet where that
    /// element is common is for `planet` to say; there are digging recipes for all of it.
    pub formed: Vec<Formed>,
    pub hardness: f64,
    pub density: f64,
    pub shows: bool,
    pub key_ground: bool,
    /// What whoever holds the ground gets of the price at the pit, where this ore has a custom
    /// of its own.
    pub royalty: Option<f64>,
    /// Set for what lies only where people left it: in ruins, tips and the banks of mines.
    pub old: Option<crate::Old>,
}

impl Catalogue {
    pub fn good(&self, name: &str) -> Option<GoodId> { self.find.good.get(name).copied() }
    pub fn trade(&self, name: &str) -> Option<TradeId> { self.find.trade.get(name).copied() }
    pub fn want(&self, name: &str) -> Option<WantId> { self.find.want.get(name).copied() }
    pub fn idea(&self, name: &str) -> Option<IdeaId> { self.find.idea.get(name).copied() }
    pub fn build(&self, name: &str) -> Option<BuildId> { self.find.build.get(name).copied() }
    pub fn ware(&self, ware: Ware) -> WareId {
        match ware {
            Ware::Good(g) => self.find.good_ware[g],
            Ware::Hours(t) => self.find.trade_ware[t],
            // Rooms, grounds and loans stand at the end, in the order of the lists.
            Ware::Room(_) | Ware::Ground(_) | Ware::Loan(_) => {
                let at = self.wares.rows().iter().rposition(|w| *w == ware);
                WareId(at.expect("every ware is listed") as u32)
            }
        }
    }
    /// Is this what somebody has in his hands, the spade, the saw, the hammer, or what his horse has on its feet? Whoever lacks it borrows, mends and
    /// makes do. So it makes work slower, a little, and nobody ever waits for it: no run, no wall, no field, and no sum of what a thing costs.
    pub fn is_kit(&self, good: GoodId) -> bool { self.find.is_kit[good] }
    /// What so many hours of these trades use up of it.
    pub fn kit_worn(&self, hours: &[(TradeId, f64)]) -> Option<(GoodId, f64)> {
        let worn: f64 = hours.iter().map(|(t, h)| self.trades[*t].kit_t_h * h).sum();
        self.find.kit.filter(|_| worn > 0.0).map(|kit| (kit, worn))
    }
    /// All that a run cannot be begun without, the first time that anybody does it.
    pub fn begins_with<'a>(&'a self, r: &'a Recipe) -> impl Iterator<Item = &'a (GoodId, f64)> { r.takes.iter().chain(r.wears.iter().filter(|w| !self.is_kit(w.0))) }
    /// A key for a ware that holds when goods are added or taken away.
    pub fn ware_key(&self, ware: WareId) -> Key {
        match self.wares[ware] {
            Ware::Good(g) => self.goods[g].key,
            Ware::Hours(t) => self.trades[t].key.and(1),
            Ware::Room(r) => key_of("room").and(r as u64),
            Ware::Ground(g) => key_of("ground").and(g as u64),
            Ware::Loan(l) => key_of("loan").and(l as u64),
        }
    }
    /// Fills `wares` and [`Find`], and what each idea opens. Called by `matter` when
    /// everything else stands.
    pub fn index(&mut self) { load::index(self) }
}

use crate::load;
