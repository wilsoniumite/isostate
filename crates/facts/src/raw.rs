//! How the files under `facts/` are written. Every struct here is one kind of entry.
//! Fields left out take the value shown by `#[serde(default)]`.
//!
//! A reference to another entry is its key, in lower case with underscores. Every
//! entry that holds a number carries a `mark` and a `source` (design page 6): what
//! was written from memory says so.
//!
//! **An entry may name something that nobody has written.** It is no fault: the smallest
//! piece that needs it goes, and the report says so (`standing.rs`). Where a thing can be
//! done without, in more hours or with something else, say so under `instead`.

use base::Mark;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// So many of each thing, by key.
pub type Bill = BTreeMap<String, f64>;

/// Everything that can stand in one file. A file may hold any mixture; the loader
/// adds all files together. Tables are written `[[good]]`, `[[recipe]]` and so on.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct File {
    pub element: Vec<Element>,
    pub mineral: Vec<Mineral>,
    pub ore: Vec<Ore>,
    pub rock: Vec<Rock>,
    pub stuff: Vec<Stuff>,
    pub material: Vec<Material>,
    pub process: Vec<Process>,
    pub good: Vec<Good>,
    pub recipe: Vec<Recipe>,
    pub ask: Vec<PropertyRecipe>,
    pub build: Vec<Build>,
    pub helper: Vec<Helper>,
    pub trade: Vec<Trade>,
    pub want: Vec<Want>,
    pub sickness: Vec<Sickness>,
    pub idea: Vec<Idea>,
    pub law: Vec<Law>,
    pub way: Vec<WayKind>,
    pub crop: Vec<Crop>,
    pub herd: Vec<Herd>,
    pub plant: Vec<Plant>,
    pub animal: Vec<Animal>,
    pub rot: Vec<Rot>,
    pub food: Vec<Food>,
    pub vessel: Vec<Vessel>,
    pub bench: Vec<Bench>,
    pub keeping: Vec<Keeping>,
}

// ---------------------------------------------------------------- nature

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Element {
    /// The chemist's sign: "Fe".
    pub key: String,
    pub weight: f64,
    pub melts_c: f64,
    pub boils_c: f64,
    /// Kilograms per cubic metre.
    pub density: f64,
    /// Share of the crust by weight.
    pub crust: f64,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// A mineral or a plain compound.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mineral {
    pub key: String,
    /// "Fe3O4", "CuFeS2", "CaMg(CO3)2".
    pub formula: String,
    /// Heat given off when it forms from its elements, kJ a mole. Above nought means
    /// it holds together.
    pub forms_kj: f64,
    /// Kilograms per cubic metre.
    pub density: f64,
    /// Mohs.
    pub hardness: f64,
    pub melts_c: f64,
    /// How much disorder a mole of it holds at room warmth, in joules a mole and degree,
    /// where it was measured. Nought: it is reckoned from the room the mole takes.
    pub entropy: f64,
    /// Other elements it usually carries, as shares by weight.
    pub traces: Bill,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// A mineral as it is dug: what the planet lays down and a mine brings up.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ore {
    /// "magnetite", "hematite", "black_coal".
    pub key: String,
    /// The good a mine of it sells.
    pub good: String,
    /// Which minerals it is, as shares by weight of clean ore. Empty for coal, stone.
    pub made_of: Bill,
    /// The element it is wanted for, by the chemist's sign. On a planet where that is common
    /// there is more of the ore, and it is richer. Empty: as on Earth everywhere.
    pub wanted_for: String,
    /// How it came to lie there. `planet` knows how each of these is formed.
    pub formed: Vec<Formed>,
    pub hardness: f64,
    /// Tonnes in a cubic metre of it as it lies.
    pub density: f64,
    /// Can it be seen at the surface by somebody who passes?
    pub shows: bool,
    /// Something many other goods need: named first on the card of a region.
    pub key_ground: bool,
    /// What whoever holds the ground gets of the price at the pit, as a share, where this ore
    /// has a custom of its own. Nought: the usual (`cost::given::ROYALTY`).
    pub royalty: f64,
    /// Megajoules a tonne of the good, where a fire has to win it out of what is dug. For what lies in heaps:
    /// there it is worked out from the stuffs and nobody writes it.
    pub smelts_mj: f64,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Beds laid on the floors of the first seas.
    BandedIron,
    SwampCoal,
    Bog,
    ShallowSeaIron,
    /// Under old volcanoes, huge and lean.
    Porphyry,
    /// By hot springs on an old sea floor.
    SeaFloorVent,
    RiftShale,
    /// Limestone beside an old range.
    LimestoneLead,
    Vein,
    CollisionGranite,
    RiverGravel,
    /// Old sea floor pushed up onto land.
    SeaFloorOnLand,
    DarkMeltBody,
    /// Red soil from which rain has washed the rest.
    TropicalSoil,
    ShutInSeaMud,
    ShutInSeaSalt,
    DrySaltLake,
    DesertCoast,
    SaltDome,
    UpwellingSea,
    HotSpring,
    RedSandstone,
    Beach,
    BakedMud,
    /// Magnetite where granite met limestone or in dark melts.
    Contact,
    #[default]
    OrdinaryRock,
    SeaWater,
    /// Nobody laid it but people: a ruin, a tip, the bank of a mine. No planet has any.
    LeftByPeople,
}

impl Origin {
    /// Sand, gravel, soil and what lies in heaps: it is shovelled from above, and nobody stands in it between two walls.
    pub fn is_loose(self) -> bool {
        matches!(self, Origin::RiverGravel | Origin::Beach | Origin::Bog | Origin::TropicalSoil | Origin::DrySaltLake | Origin::LeftByPeople)
    }
}

/// One way an ore comes to lie somewhere, with the usual size of what is found.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Formed {
    pub origin: Origin,
    /// Share of clean ore in the rock: rich, ordinary, lean.
    pub grade: [f64; 3],
    /// Share of the body that is rich, ordinary, lean.
    pub split: [f64; 3],
    /// Metres below the surface, from and to.
    pub depth_m: [f64; 2],
    pub thick_m: [f64; 2],
    /// Square kilometres, from and to.
    pub across_km2: [f64; 2],
    /// Share of the land with it in reach, on a planet left alone.
    pub share: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rock {
    pub key: String,
    /// How hard rivers find it, beside shale at 1. Granite is near 0.1.
    pub wears: f64,
    /// Kilograms per cubic metre.
    pub density: f64,
    /// Hours by hand to dig and lift a cubic metre with pick, or with powder.
    pub dig_hours_m3: f64,
    pub needs_powder: bool,
    /// Tonnes a square metre of it carries under a wall.
    pub bears_t_m2: f64,
    /// How readily water runs in: decides pumping and springs, 0 to 1.
    pub leaks: f64,
    /// How good a soil it weathers to, 0 to 1.
    pub soil: f64,
    /// The good a quarry in it sells, if any.
    pub good: Option<String>,
    /// What else is dug in it, where it lies near enough to the surface.
    pub also: Vec<String>,
    /// Its colour in cliffs and in the cut, as "#a89f91".
    pub ink: String,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// What things are made of, for counting: so many shares of so many elements, and what becomes of it when
/// it lies (`facts/nature/stuffs.toml`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stuff {
    pub key: String,
    /// Shares by weight, by the chemist's sign. The rest is oxygen, hydrogen and what nobody watches.
    pub holds: Bill,
    /// Goods that are this, and what share of their weight.
    pub goods: Bill,
    /// The same for the raw goods of a whole family that nobody names.
    pub families: Bill,
    pub kind: StuffKind,
    /// Its turn among the stuffs that loose elements are laid down as after a fire.
    pub binds: Option<u8>,
    /// The good that comes of it when it is picked out of a heap.
    pub back: Option<String>,
    pub smelts_mj: f64,
    /// Share of the pieces that come out of a wall whole.
    pub whole: f64,
    /// Mohs of what holds them there.
    pub holds_fast: f64,
    /// Years until half of what lies has become something else. Nought: it stays what it is.
    pub lies_years: f64,
    pub into: Option<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StuffKind {
    /// It floats.
    Air,
    /// Burnt when it is used up or goes into a fire.
    Fuel,
    /// Eaten, and it rots.
    Living,
    /// Worn, and it rots.
    Cloth,
    #[default]
    Solid,
    /// Rain and rivers take it.
    Washes,
    /// Counted by weight alone, and worked by nobody.
    Shut,
}

/// A stuff with properties, for recipes that ask for a property and no name.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Material {
    pub key: String,
    /// The good it is bought as.
    pub good: String,
    /// Kilograms per cubic metre.
    pub density: f64,
    /// Megapascals it bears in use, with an engineer's margin already taken off.
    pub crush: f64,
    pub pull: f64,
    pub bend: f64,
    /// Gigapascals.
    pub stiff: f64,
    /// Mohs.
    pub hard: f64,
    /// Megasiemens a metre.
    pub conducts: f64,
    /// Watts a metre and degree.
    pub heat: f64,
    pub serves_to_c: f64,
    /// Kilojoules that a cubic metre of it holds outside itself as a magnet, at best.
    pub magnet_kj_m3: f64,
    /// Years in the weather.
    pub lasts: f64,
    /// Hours to work a tonne of it into shape, by hand and by machine.
    pub work_hours: [f64; 2],
    /// Can it be drawn to a wire, cast, forged, sawn, laid?
    pub can: Vec<String>,
    /// Goes with it when it is laid or joined, for each tonne: lime and sand for brick. More
    /// of its own good is what burns off in making it ready: two tonnes of stone for one of
    /// burnt magnesia.
    pub with: Bill,
    /// Ideas it waits for wherever it is used. What only one use of it asks stands under
    /// `knows` there.
    pub knows: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// A process that nature applies to every stuff that suits it (design page 6, level
/// one). What each does to a stuff is worked out in `matter`; these are its numbers.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Process {
    pub key: String,
    pub kind: ProcessKind,
    /// The hottest it reaches.
    pub reaches_c: f64,
    /// Share of the heat put in that does the work.
    pub uses: f64,
    /// Share of the wanted stuff that comes out.
    pub yields: f64,
    pub hours: Work,
    pub power_kwh: f64,
    pub fuels: Vec<String>,
    pub plant: Option<String>,
    /// Tonnes of what it makes that a plant of size 1 gives in a year. Nought: as much as
    /// those give that somebody has written for the same plant.
    pub a_year_t: f64,
    /// Helpers and goods, and `condenser` for a furnace that catches what boils off.
    pub helped_by: Vec<String>,
    pub knows: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessKind {
    #[default]
    Digging,
    Sorting,
    Roasting,
    Smelting,
    Refining,
    Electrolysis,
    Distilling,
    Firing,
    Growing,
}

// ---------------------------------------------------------------- food that goes bad, and what keeps it
//
// How long a food keeps follows from what it is, what was done to it and what it lies in (design page 6, *Food that keeps*). The sums are
// `matter::keeping`'s; here stands what they are done with.

/// A kind of life that lives on food. How fast it grows goes by the square of how much wetter and of how much warmer it has it than the least it can
/// do with, and by how sour the food is.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rot {
    pub key: String,
    /// How often it doubles in a day where everything is as it likes it best.
    pub doubles_a_day: f64,
    /// The driest food on which it still grows, by the damp of the air that such a food neither wets nor dries: 1 is water, 0.75 a brine that takes no more salt.
    pub damp: f64,
    /// How sour a food may be, how it is liked best, and how little sour it may be, by the chemist's scale (pH: lemons 2, meat 6).
    pub sour: [f64; 3],
    /// Degrees at which it stands still, and at which it grows best.
    pub warm_c: [f64; 2],
    /// It wants air.
    pub air: bool,
    /// It lives on sugar.
    pub sugar: bool,
    pub mark: Mark,
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// What a food is as it is reaped, killed or landed, as far as it says how long that keeps. A good with such an entry has its days from the rule, whatever
/// stands in its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Food {
    /// The key of the good.
    pub key: String,
    /// Shares of its weight. `salt` counts all that is dissolved in it and is no sugar, as so much salt.
    pub water: f64,
    pub sugar: f64,
    pub salt: f64,
    /// Of what else is dry in it, what holds water as flour does: starch, fibre, lean meat, and no fat and no bone.
    pub dry: f64,
    pub sour: f64,
    /// While it is whole it lives, and what lives does not rot: days until half of it is gone where it has it as cool as it bears it, and how cool that is. An apple, a turnip,
    /// an egg. Nought: it is dead.
    pub lives_days: f64,
    pub lives_c: f64,
    /// How warm it is where such a thing is kept. Nought: a cellar.
    pub lies_c: f64,
    /// What is cut away before it goes into a pot, as a share: cores, pods, heads and guts.
    pub trims: f64,
    /// Hours of hands until a tonne of it is ready for the pot.
    pub ready_hours: f64,
    /// It comes all at once, and whoever works it up is at it for so many months ([`Recipe::campaign_months`]).
    pub campaign_months: f64,
    pub mark: Mark,
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// What food is kept in. Amounts are for a tonne of what is in it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Vessel {
    pub key: String,
    /// What goes away with the food, and what is only worn.
    pub takes: Bill,
    pub wears: Bill,
    /// Hours of hands: filling, tying down, corking, soldering.
    pub hours: f64,
    /// Air comes to what is in it, and the damp of the loft with it.
    pub open: bool,
    /// Days until half of them have let in air, and what lives on food with it. Nought: they never kept it out.
    pub shut_days: f64,
    /// It can be boiled when it is shut.
    pub boils: bool,
    /// What mice, mites and moths have of it in a year, as a share.
    pub mice: f64,
    pub knows: Vec<String>,
    pub mark: Mark,
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// Where food is made to keep, and how many hands that saves.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bench {
    pub key: String,
    /// Whose work it is.
    pub craft: Option<String>,
    /// The plant it is done in, and how many hours are worked in one of size 1 in a year. Left out: at home.
    pub plant: Option<String>,
    pub plant_hours: f64,
    /// Of the hours that hands need, those that are left.
    pub hands: f64,
    /// Hours of whoever sees to it, beside each of those.
    pub judging: f64,
    /// Megajoules to boil off a tonne of water, hours of stirring meanwhile, and megajoules to heat a tonne of closed vessels through.
    pub boils_mj: f64,
    pub stirs_hours: f64,
    pub bath_mj: f64,
    /// Kilowatt hours for a tonne.
    pub power_kwh: f64,
    /// It gets closed vessels hotter than water boils.
    pub hotter: bool,
    /// The vessels that can be filled and closed there.
    pub fills: Vec<String>,
    /// Days from the first step to the last, where it does not wait for what salt and smoke take by themselves.
    pub days: f64,
    pub wears: Bill,
    pub knows: Vec<String>,
    pub mark: Mark,
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// Something that is made so that it keeps: what of, and in which ways. `matter` tries each of them in each vessel on each bench, finds how far it has to be dried, boiled down or salted
/// there to keep for as long as its good asks (`half_spoiled_days`), and writes a recipe for each that can do it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Keeping {
    /// The key of the good that comes of it.
    pub key: String,
    /// What goes in, each a mixture by weight. How much of it makes one measure follows from what people like in both (`bought_for`).
    pub of: Vec<Bill>,
    /// What is done to it, and what it is put into then.
    pub ways: Vec<KeptWay>,
    pub benches: Vec<String>,
    /// How well what was fresh is liked when it has been kept, beside what it was. Sugar and fat stay what they are.
    pub liked: f64,
    pub knows: Vec<String>,
    pub mark: Mark,
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// Some steps, one after another, and the vessels that do for what comes of them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeptWay {
    pub by: Vec<KeptBy>,
    pub vessels: Vec<String>,
}

/// What can be done to a food so that it keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeptBy {
    /// The sun, the wind and the oven after the bread take water from it.
    Dry,
    /// So does the smoke over a fire, and what wants air does not grow on it for a while.
    Smoke,
    /// Boiled down in an open pan.
    Boil,
    /// A pound of sugar to a pound of fruit.
    Sugar,
    Salt,
    /// A little salt, and it sours by itself.
    Sour,
    /// Shut into its vessel and boiled in it.
    Shut,
}

// ---------------------------------------------------------------- made things

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Good {
    pub key: String,
    /// One of the families of design page 7: "food", "cloth", "wood", "stone", "fuel",
    /// "metal", "chemical", "machine", "vehicle", "house", "message", "service", "ore".
    pub family: String,
    pub measure: Measure,
    /// Kilograms in one measure. 1000 for what is counted in tonnes.
    pub weight_kg: f64,
    /// Cubic metres one measure fills on a cart or a shelf.
    pub bulk_m3: f64,
    /// Days until half of it is spoiled; nought means it keeps for ever.
    pub half_spoiled_days: f64,
    pub travels: Travels,
    /// Which wants it serves, and how much of a want one measure gives.
    pub serves: Bill,
    /// The most of a want that can come of this one good, as a share, for each that it serves: a man
    /// needs shoes, and they are no coat. Left out: all of it.
    pub at_most: Option<f64>,
    /// Of what is only spread, fried or stirred in, as what: "fat", "sweet". How much of all that somebody eats
    /// can come of everything of that kind stands with the want for food (`stirs_in`).
    pub stirred_in: Option<String>,
    /// Of several wants that it serves, the one for whose sake anybody buys it, whatever the others cost.
    /// Bacon fills, and is bought because it is liked. Left out: whichever would cost more to have
    /// another way.
    pub bought_for: Option<String>,
    /// Another good that serves the same want, and that whoever has this one has had as well: an hour of a doctor
    /// at home is also an hour of somebody who comes to the sick. For what ideas say of that other one.
    pub counts_as: Option<String>,
    /// Of what carries people: kilometres in an hour, from door to door. What serves the want for
    /// getting about says by this how many hours its kilometres take. Nought for a seat that is
    /// bought: how fast it goes, whoever sells it says.
    pub km_an_hour: f64,
    /// Something a home keeps and uses for years: how many. Nought for what is used up.
    pub lasts_years: f64,
    /// What has to be in the home first: a stove, a pipe, a wire.
    pub needs_at_home: Vec<String>,
    /// What using one measure takes: petrol for a car, power for a lamp.
    pub uses: Bill,
    /// What one of it uses up by its work until it is worn out itself, beside its feed: a horse its shoes. Whatever takes so much of the one by the hour takes
    /// so much of the other, and nobody has to write it a second time.
    pub uses_up: Bill,
    /// What has to lie under or over the street before it comes to a house there: the build of
    /// one metre of it. Left out for whatever is carried to the door.
    pub laid_as: Option<String>,
    /// Finished, and a pleasure to own because it is new (design page 9).
    pub novelty: bool,
    /// How it burns, if it is a fuel.
    pub burns: Option<Burns>,
    /// How it turns a wheel, if it does.
    pub turns: Option<Turns>,
    /// For hay, straw and cake: what a beast has of it. What people eat too needs no word here (`cost::feed`).
    pub fodder: Option<Fodder>,
    /// For what is spread on a field so that something grows: what is in it.
    pub plant_food: Option<PlantFood>,
    /// For what is picked up when other things are worn out: of what, and how much of it.
    pub left_of: Option<LeftOf>,
    /// For what heals, or keeps somebody from falling ill, and is no hour of anybody's.
    pub cure: Option<Cure>,
    /// For what brings word of others: a letter, a paper, a set.
    pub tells: Option<Tells>,
    /// Leaf that is smoked. It goes to the lungs, and is felt there a generation later
    /// (`people::dying`).
    pub smoked: bool,
    /// About when history had it common. A guide for the picture and the encyclopedia.
    /// No rule reads it.
    pub common: Option<i32>,
    pub wikipedia: Option<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest of the entry, by name, as in a recipe. One number of
    /// several goes by the way to it: `"takes.charcoal"`, `"formed.0.grade.1"`.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// A sack for a field. What a farmer pays for it goes by what his ground lacks, so a sack of phosphate is of no use
/// to whoever is short of nitrogen. One more fertiliser is one more good with this line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlantFood {
    /// Kilograms in one measure that roots can reach, as the element itself: of a hundred kilograms of phosphoric acid
    /// 44 are phosphorus, of a hundred of potash 83 are potassium.
    pub nitrogen: f64,
    pub phosphorus: f64,
    pub potassium: f64,
}

/// Scrap, rags, old paper. Whatever is made of these stuffs, however many steps ago, leaves so
/// much of this good behind when it is worn out. How much of them is in a thing follows from
/// its recipes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LeftOf {
    /// Keys of goods.
    pub of: Vec<String>,
    /// Share by weight that is picked up. The rest rusts, rots, or lies where it fell.
    pub saved: f64,
}

/// A letter, a newspaper, a telephone. How many hours of others' voices one measure brings is what it serves the want for
/// news with; this says of whom they tell, and how old it is when it comes (design page 22). One more
/// way of hearing is one more good with this line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tells {
    /// Of those hours, the share that tells of other towns than one's own.
    pub afar: f64,
    /// It speaks to everybody at once, of all the region as many live there. Otherwise it goes from one
    /// to another who know each other.
    pub to_all: bool,
    /// Days until the next letter goes, or the next paper is out.
    pub waits_days: f64,
    /// It goes there by itself, by a wire or through the air. Otherwise somebody has to carry it.
    pub by_wire: bool,
    /// It is of no use unless the other has it as well.
    pub both: bool,
}

/// A powder, a needle, a pair of spectacles. Nobody has a use for more of it than he needs, so
/// it does not stand in for a nurse, nor for another cure. What it does to deaths is said by the
/// ideas, whose effect names the good it needs (`of`, in `facts/README.md`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cure {
    /// Measures a year for each person at which everybody who needs it has it; of what lasts,
    /// measures that are in use.
    pub a_head: f64,
    /// The service of whoever gives it, and how many measures of that it takes a year for each
    /// person. Left out where anybody can take it for himself.
    pub by: Option<String>,
    pub by_a_head: f64,
    /// Years for which somebody who has had it is the better for it.
    pub keeps_years: f64,
}

/// What a fuel gives. The last four are for one that is laid in a furnace among the ore,
/// where it takes the oxygen as well; they are left out for all others.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Burns {
    /// Megajoules in one measure as bought, by the lower value.
    pub mj: f64,
    /// The heat of an ordinary furnace fed with it and given a good draught. The flame itself
    /// is hotter; what counts is how much air and steam it has to warm beside. A recipe that
    /// names its fuels knows its own furnace better, and is believed.
    pub reaches_c: f64,
    /// Soot and sulphur left in whatever the fire touches: 0 clean, 1 raw coal.
    pub smoke: f64,
    /// Carbon that is still there when it reaches the ore, as a share by weight. What flies
    /// off before that as gas and tar takes no oxygen from anything.
    pub carbon: f64,
    pub ash: f64,
    pub sulphur: f64,
    /// The hottest that a good blast of cold air brings a charge with it.
    pub blown_c: f64,
}

/// What turns a wheel, a mill or a windlass. Whoever needs power takes whatever gives it
/// cheapest there. (Bare hands do it too, and are no good: [`crate::HAND_KW`].)
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Turns {
    pub by: TurnsBy,
    /// At the shaft.
    pub kw: f64,
    /// Hours of turning until it is worn out.
    pub life_hours: f64,
    /// Hours in a year that it can turn at all: a horse rests, and the wind drops.
    pub year_hours: f64,
    /// Share of what it is fed that reaches the shaft. Nought: wind, water, or a beast that
    /// lives on what stands under `uses` of its good.
    pub uses: f64,
    /// Goods it can be fed with. None named, and `uses` above nought: anything that burns
    /// under a boiler.
    pub feed: Vec<String>,
    /// Hours of hands for each hour it turns.
    pub minding: f64,
    /// Repairs over its life, as a share of its price.
    pub upkeep_share: f64,
    /// A beam that goes up and down and turns no wheel: it lifts water out of the ground (`pumps_kwh` of a recipe) and does nothing else.
    pub only_pumps: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnsBy {
    Beast,
    /// Needs a stream.
    Water,
    Wind,
    /// Anything that burns, under a boiler.
    Steam,
    /// Burns what it is fed inside itself.
    #[default]
    Engine,
    /// Only where a wire brings current.
    Wire,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    #[default]
    Tonne,
    /// Its own count: a car, a clock, a pair of shoes.
    Piece,
    CubicMetre,
    /// A thousand kilowatt hours.
    Mwh,
    /// A service: hours, journeys, months of care, tonne-kilometres.
    Hour,
    Journey,
    Month,
    TonneKm,
    /// A day and a night under another roof.
    Night,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Travels {
    #[default]
    Loose,
    Sacks,
    /// Wants care: glass, clocks, fruit.
    Boxed,
    Tank,
    Pipe,
    Wire,
    /// Heard or answered from afar, by waves or by lines that whoever takes it has already: a
    /// broadcast, an hour of somebody's computer. The whole region is one market for it, and
    /// the way there costs nothing.
    Signal,
    OnFoot,
    /// A service, molten iron: used where it is made.
    Never,
}

/// Hours by the five kinds of design page 6.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Work {
    /// Only what weight and distance do not already give. Prefer `moves`.
    pub hauling: f64,
    pub tending: f64,
    pub clerking: f64,
    pub judging: f64,
    pub being_there: f64,
}

impl Work {
    pub fn add(&mut self, other: &Work) {
        self.hauling += other.hauling;
        self.tending += other.tending;
        self.clerking += other.clerking;
        self.judging += other.judging;
        self.being_there += other.being_there;
    }
}

/// What is done where one of the things taken is not to be had, or left out to spare it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Instead {
    /// What goes in in its place.
    pub takes: Bill,
    /// Hours beside those that are asked anyway.
    pub hours: Work,
    /// Of a part of something built: years until it is worn out when it is made so. Left out: as long as made the
    /// usual way. An iron rail does what a steel one does, and is gone in a third of the time.
    pub years: f64,
}

/// A load shifted inside a recipe. Carrying it along is hauling, and the hours follow from
/// weight, distance and gravity. Raising it is power (`TREATIES.md`, 34), which hands, a
/// horse, a wheel or an engine give, whichever is cheapest there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shift {
    pub tonnes: f64,
    pub along_m: f64,
    pub up_m: f64,
}

/// One way to make things, written by hand (level three). Amounts are for one run.
/// Write a run as one measure of the main product wherever that reads naturally.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Recipe {
    /// "bread.oven", "pig_iron.coke": the main product, a dot, the way.
    pub key: String,
    pub makes: Bill,
    /// Tonnes of `air` and `water` may stand here too, so that the weights come out. Both are
    /// taken freely.
    pub takes: Bill,
    /// Parts asked for by what they must do: a key of a [`PropertyRecipe`], and how many.
    pub asks: Bill,
    pub hours: Work,
    pub moves: Vec<Shift>,
    /// Which trade does the tending and the judging, where it is not the usual one.
    pub craft: Option<String>,
    pub heat_mj: f64,
    pub heat_c: f64,
    /// Which goods may give the heat. Empty: any fuel that gets hot enough.
    pub fuels: Vec<String>,
    /// Turning, lifting, crushing. Any power will do that the place has.
    pub power_kwh: f64,
    /// Of that, what lifts water out of the ground. Nobody writes it: `matter` works it out from the depth of what is dug.
    pub pumps_kwh: f64,
    /// What only a wire can give: electrolysis, light, chips.
    pub electric_kwh: f64,
    /// The plant it is done in, a key of a [`Build`]. Empty for what is done at home.
    pub plant: Option<String>,
    /// Runs in a year that a plant of size 1 can do.
    pub runs_a_year: f64,
    /// Of whoever works up what is reaped once a year and goes bad: for how many months he is at it. All of `runs_a_year` falls into them.
    /// Nought: he works all the year, and takes what comes.
    pub campaign_months: f64,
    /// Tools and linings a run uses up beside the plant, in measures of each good.
    pub wears: Bill,
    pub water_m3: f64,
    /// Days from the first step to the last: tanning, malting, seasoning.
    pub days: f64,
    pub knows: Vec<String>,
    /// Done at a kitchen table or in the yard, with hands and hand tools.
    pub at_home: bool,
    /// Can stand under the roof of another works that uses or makes the same thing.
    pub joins: bool,
    /// What the sky gives, and how much of it the runs in a year were written for. Another place has
    /// more sun or wind, and there the same plant does more runs.
    pub sky: Option<BySky>,
    /// Trades whose work goes on here without them: a car that drives itself, a model that
    /// teaches. Where a law keeps such work for people, nobody may do it this way.
    pub spares: Vec<String>,
    /// What it can do without, by the key of the thing it takes or wears, and what is done
    /// instead. Both ways are open to whoever has it to buy.
    pub instead: BTreeMap<String, Instead>,
    /// For digging: the depth and richness that the amounts were reckoned for.
    pub dug: Option<Dug>,
    /// Where what is made this way brings word of others otherwise than the good says: a letter that goes
    /// by wire.
    pub tells: Option<Tells>,
    pub mark: Mark,
    /// Fields that are surer than the rest of the entry, by name: `{ hours = "read_before" }`.
    /// The source says where they were read.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// Where the ore lay that a digging recipe was written for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dug {
    /// Metres. Nought: as deep as its plant is written for.
    pub deep_m: f64,
    /// Share of clean ore in the rock. Nought: the ordinary richness of the ore.
    pub grade: f64,
}

/// A plant that runs when the sun shines or the wind blows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BySky {
    pub by: SkyGives,
    /// Hours in a year at full strength, all of them together, where the recipe was written.
    pub hours: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkyGives { #[default] Sun, Wind }

impl Recipe {
    /// The same made without one of the things it takes, if it says how.
    pub fn without(&self, what: &str) -> Option<Recipe> {
        let mut other = self.clone();
        let instead = other.instead.remove(what)?;
        other.takes.remove(what);
        other.wears.remove(what);
        for (good, amount) in instead.takes {
            *other.takes.entry(good).or_default() += amount;
        }
        other.hours.add(&instead.hours);
        Some(other)
    }
}

/// A thing asked for by what it has to do (level two). `matter` finds every material
/// that serves and writes a recipe for each.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PropertyRecipe {
    pub key: String,
    pub does: Does,
    /// What it carries, spans, keeps in or conducts, by name; which names a `does`
    /// reads is written beside it in `matter`.
    pub size: Bill,
    /// The good or the build that comes out.
    pub gives: String,
    pub hours: Work,
    /// By the key of a material, or of the good it is bought as, or `any`: ideas that this
    /// use of it waits for.
    pub knows: BTreeMap<String, Vec<String>>,
    /// Materials that will not do here, whatever their numbers say.
    pub never: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    #[default]
    Wall,
    Beam,
    Arch,
    Pier,
    Roof,
    Vessel,
    Boiler,
    Wire,
    Rope,
    Shaft,
    Spring,
    CuttingEdge,
    Lining,
    Insulation,
    Magnet,
    Window,
}

/// Something built where it stands: the walls of a mill, a blast furnace, a metre of
/// single track, a school. It is paid for, takes ground and wears out.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Build {
    pub key: String,
    pub kind: BuildKind,
    /// What size 1 is, in words: "one furnace, 5,000 t a year", "one metre".
    pub size_is: String,
    pub parts: Vec<Part>,
    pub hours: Work,
    pub craft: Option<String>,
    /// Ground at size 1, and how level it has to be: the steepest slope across it.
    pub floor_m2: f64,
    pub yard_m2: f64,
    pub steepest: f64,
    /// Tonnes a square metre on its foundation.
    pub weighs_t_m2: f64,
    /// Months from the first spade to the last nail at size 1.
    pub months: f64,
    /// The least and the largest size that anybody makes at once.
    pub sizes: [f64; 2],
    /// Hands to mind it at size 1 for a year, whatever it makes.
    pub crew: Work,
    pub knows: Vec<String>,
    /// For kind `mine`: how it gets at what lies in the ground. Left out for one that takes
    /// nothing out of the ground, such as salt pans.
    pub mine: Option<Mine>,
    /// For what carries a way: how high it stands, or how far a lock lifts, in metres.
    pub high_m: f64,
    /// For a bridge: metres from one pier to the next.
    pub span_m: f64,
    /// For homes and public buildings: rooms, beds, desks.
    pub rooms: f64,
    pub storeys: [u32; 2],
    /// How much warmth a room of it loses, beside a brick cottage at 1.
    pub leaks_warmth: f64,
    /// It is put into walls that stand, and has none of its own.
    pub within: bool,
    /// Room for whatever hands make at home with what stands in every house: hours a year that are worked in it at size 1. Nought: it was built for something else.
    pub bench_hours: f64,
    /// How hot the fire is that burns in it, for whoever works at those benches.
    pub fire_c: f64,
    /// A family can put it up by itself, out of what lies on its ground. What of it is made in a shop
    /// (a pane, some nails) it buys, or does without.
    pub own_hands: bool,
    /// Nobody builds it for others to live in: whoever wants one makes it himself.
    pub for_oneself: bool,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildKind {
    /// Walls and machines of a works.
    #[default]
    Plant,
    Mine,
    Home,
    Shop,
    Office,
    Public,
    Farm,
    /// A piece of a way, by the metre or by the one: track, viaduct, lock, quay.
    WayPiece,
    Water,
    /// Pipes and wires.
    Net,
}

/// How a mine gets at its ore, and how deep it goes at size 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mine {
    pub worked: Worked,
    /// Metres. Nought: no more than its kind usually has.
    pub deep_m: f64,
    /// For one that is hands and little else: hours of work in it in a year at size 1.
    /// Whatever a family digs for itself can be dug here by hired hands too, and how much of
    /// it in a year follows from these hours.
    pub hand_hours: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Worked {
    /// Diggings, a quarry, an open pit, a sluice.
    #[default]
    FromAbove,
    Shaft,
    /// A well.
    Bore,
}

/// One part of a build, and how its amount grows with size. A furnace twice as wide,
/// high and deep holds eight times as much and has four times the wall.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Part {
    /// "walls", "lining", "engine", "roof".
    pub key: String,
    pub goods: Bill,
    /// Parts asked for by property, as in a recipe.
    pub asks: Bill,
    /// Other builds that go into it.
    pub builds: Bill,
    /// Hours of its own, beside those of the whole build.
    pub hours: Work,
    /// What it can do without, as in a recipe.
    pub instead: BTreeMap<String, Instead>,
    pub grows: Grows,
    /// Years until it has worn out in full use. What stands in the weather and is asked for by
    /// what it does lasts no longer than whatever it is made of.
    pub years: f64,
}

impl Part {
    /// The same made without one of the things it takes, if it says how. What stands in for it may
    /// itself be done without: steel rails, else iron ones, else cast ones.
    pub fn without(&self, what: &str) -> Option<Part> {
        let mut other = self.clone();
        let instead = other.instead.remove(what)?;
        other.goods.remove(what)?;
        for (good, amount) in instead.takes {
            *other.goods.entry(good).or_default() += amount;
        }
        other.hours.add(&instead.hours);
        if instead.years > 0.0 { other.years = instead.years; }
        Some(other)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grows {
    /// In step with what it holds or makes.
    #[default]
    Volume,
    /// With its walls: size to the two thirds.
    Skin,
    /// With its length: size to the one third.
    Edge,
    /// Not at all.
    Once,
}

/// A machine that takes some of the work from hands (design page 6, "Hours"). What only
/// raises loads or turns wheels is no helper: that is power, and [`Turns`] says who gives it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Helper {
    pub key: String,
    /// The machine, a good.
    pub good: String,
    pub task: Task,
    /// Which work it can take: keys of trades, recipes or families of goods. Empty: any
    /// work of the task.
    pub at: Vec<String>,
    /// Of what the trades in `at` make, only this: keys of goods, recipes, plants or families of goods. A spinner also twists
    /// rope, and no spinning machine helps her with that. Empty: all that they do.
    pub of: Vec<String>,
    /// On a farm: which parts of the year's work it takes. Everything else about field work
    /// is one trade and one task, and would not tell a reaper from a plough.
    pub does: Vec<FarmWork>,
    /// Of that work, the share it can take. The easiest goes first.
    pub share: f64,
    /// Hours of hand work one hour of the machine does, and the hours of minding it asks.
    pub does_hours: f64,
    pub minding: Work,
    pub life_hours: f64,
    pub power_kwh: f64,
    /// Fuel it burns itself, by the hour, for what moves about.
    pub burns: Bill,
    pub upkeep_share: f64,
    pub knows: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

// ---------------------------------------------------------------- people

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Task { #[default] Hauling, Tending, Clerking, Judging, BeingThere }

impl Task {
    /// As the files write it.
    pub fn name(self) -> &'static str {
        match self {
            Task::Hauling => "hauling",
            Task::Tending => "tending",
            Task::Clerking => "clerking",
            Task::Judging => "judging",
            Task::BeingThere => "being_there",
        }
    }
}

/// A kind of work with a wage of its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Trade {
    pub key: String,
    /// Which tasks it can do, and how well beside its best, 0 to 1.
    pub does: BTreeMap<Task, f64>,
    /// It is who does this task when a recipe names nobody.
    pub usual_for: Vec<Task>,
    /// Years to learn it at school, and at work.
    pub school_years: f64,
    pub work_years: f64,
    /// Of the years at school, the last so many are spent at a university. Where there is none in
    /// reach they are learnt beside somebody who knows them, and that takes longer.
    pub study_years: f64,
    /// How much of the work asks for strength, 0 to 1.
    pub strength: f64,
    /// Learnt at home from one's parents.
    pub at_home: bool,
    /// Killed at it in a year, of a thousand who do nothing else. Left out: as many as in most work.
    pub killed: Option<f64>,
    /// Grams of hand tools ([`crate::load::KIT`]) that its hands use up in an hour of its work.
    pub kit_g_h: f64,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Want {
    pub key: String,
    /// 1 first. Food, warmth, room and clothes come before the rest.
    pub order: u32,
    /// What one unit of it is, in words.
    pub unit: String,
    /// What a body cannot do without, for a grown person in a year. Often nought.
    pub least: f64,
    /// As much as anybody has a use for in a year. Every want has an end.
    pub enough: f64,
    /// How much more of it is enough for whoever does a year of the heaviest work, as a share.
    pub by_work: f64,
    /// How soon it is worth less as one has more: 1 is even, 3 is quickly.
    pub sates: f64,
    /// Its weight in what is left of a purse after the least is bought.
    pub weight: f64,
    /// Rises with cold months: warmth, some clothes.
    pub by_cold: f64,
    /// For children and the old, beside a grown person.
    pub young: f64,
    pub old: f64,
    /// How readily one good stands in for another within it: 1 is little, 8 is freely.
    pub swaps: f64,
    /// Of the want for food: the most of all that somebody eats, in kilocalories, that can come of everything that is spread on it,
    /// fried in or stirred into it, by kind (`stirred_in` of a good). Dripping goes on bread, and is no bread.
    pub stirs_in: BTreeMap<String, f64>,
    /// Is it time that is given to it? So many hours in a year then, and what they are filled with
    /// decides how much comes of them; `enough` is what comes at the pace that the entry names.
    pub hours: f64,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// Something that goes about from town to town now and then (design page 9). One more is one
/// more entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sickness {
    pub key: String,
    /// Which part of all fevers that begin are this one.
    pub often: f64,
    /// How far it goes by foul water and not from mouth to mouth, 0 to 1.
    pub by_water: f64,
    /// How far it is a sickness of the hungry, 0 to 1: at 1 it begins and goes round only where
    /// people starve.
    pub by_hunger: f64,
    /// How hard it hits the young, the grown and the old, beside a fever on the middle.
    pub young: f64,
    pub grown: f64,
    pub old: f64,
    /// Years for which somebody who lived through it is safe.
    pub safe_years: f64,
    /// The cure that keeps people from it, once this idea is known.
    pub held_by: Option<String>,
    pub held_from: Option<String>,
    /// The cure that saves most of those who have it.
    pub cured_by: Option<String>,
    pub wikipedia: Option<String>,
    pub mark: Mark,
    pub source: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Idea {
    pub key: String,
    /// "power", "metal", "cloth", "fields", "health" and so on, for the tree's folds.
    pub branch: String,
    /// The earliest year: first practical use anywhere. At or before 1750: known.
    pub year: i32,
    /// Every one of these must be known.
    pub after: Vec<String>,
    /// Of each inner list at least one good must be made or used in the region. This is
    /// how an idea can wait for one thing or another.
    pub in_use: Vec<Vec<String>>,
    /// The craft it belongs to: skill in it carries over to the next of the same craft.
    pub craft: String,
    /// For ideas that are not a recipe, a build or a machine: what they change.
    pub effects: Vec<Effect>,
    pub wikipedia: Option<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// What an idea or a law changes that is not a way of making something. Parts look
/// these up by `what`; the names in use are listed in `facts/README.md`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Effect {
    /// "deaths.young", "crop.yield", "find.depth_m", "law.learning.open".
    pub what: String,
    /// Narrows it: a crop, a group of ages, a trade.
    pub of: Option<String>,
    /// Multiplies.
    pub times: Option<f64>,
    /// Or sets.
    pub to: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Law {
    pub key: String,
    /// In the order of history, the first being in force on the first day.
    pub answers: Vec<Answer>,
    /// Who has to be there for it to be heeded. Left out where it orders only what the government pays or
    /// takes itself.
    pub upheld_by: Option<Upholds>,
    /// How things are where nobody upholds any answer: what people do when nobody minds them. It stands
    /// beside `upheld_by`.
    pub without: Vec<Effect>,
    pub wikipedia: Option<String>,
}

/// Those by whom a law is upheld, each of them paid by somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Upholds {
    /// The clerks of a town, who give leave and keep the lists.
    Clerks,
    /// Its constables.
    Watch,
    /// The judges at the seat of the government.
    Court,
}

/// One answer to a question of law. Laws are dated for now (Stella, 22 Dec 2026).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Answer {
    pub key: String,
    /// The year it comes into force by itself. None: only when the player sets it.
    pub year: Option<i32>,
    pub effects: Vec<Effect>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

// ---------------------------------------------------------------- ways and land

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WayKind {
    pub key: String,
    pub medium: Medium,
    /// Metres from edge to edge.
    pub wide_m: f64,
    /// The steepest it is laid, and the tightest curve, in metres.
    pub steepest: f64,
    pub tightest_m: f64,
    /// What a metre costs to build beyond the ground: keys of builds and how much.
    pub metre: Bill,
    /// Which builds carry it over and through, and up what is too steep: bridge, viaduct, tunnel, lock, ferry, rope.
    pub crossings: BTreeMap<String, String>,
    /// Metres of bank or cut beyond which a viaduct or a tunnel is asked for.
    pub deepest_cut_m: f64,
    /// Who moves on it, in the order they were known: keys of carriers.
    pub carriers: Vec<Carrier>,
    /// Worn by use alone, with no builder: a path.
    pub worn: bool,
    /// Years of no use after which it is gone.
    pub fades_years: f64,
    /// May take the line of these when it is laid.
    pub betters: Vec<String>,
    pub knows: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Medium { #[default] Road, Rail, Canal, River, Sea, Pipe, Wire, Air }

/// Whatever pulls a load along a way: a horse and cart, a barge, a lorry.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Carrier {
    pub key: String,
    /// The vehicle, a good, and how many kilometres it lasts.
    pub vehicle: String,
    pub life_km: f64,
    pub carries_t: f64,
    pub seats: f64,
    pub km_an_hour: f64,
    pub hours_a_day: f64,
    /// Hands with each vehicle.
    pub crew: f64,
    pub craft: Option<String>,
    /// Trades whose work it does without, as in a recipe: it drives itself.
    pub spares: Vec<String>,
    /// Fuel or feed for a kilometre on the level, full.
    pub burns: Bill,
    /// Metres along that cost as much as one metre up.
    pub climb: f64,
    /// Hours of hands to load or unload a tonne.
    pub load_hours_t: f64,
    /// Tonnes a day one metre-wide lane of it can pass before it is full.
    pub fills_t_day: f64,
    pub knows: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Crop {
    pub key: String,
    /// The good it gives, and what comes with it: straw.
    pub gives: Bill,
    pub limits: Limits,
    /// Tonnes a hectare of the main good on good ground in 1750.
    pub yields_t_ha: f64,
    /// Tonnes that are sown on a hectare, by the good, whatever the field bears.
    pub seed_t_ha: Bill,
    /// What a season can do to it.
    pub fears: Vec<Fear>,
    /// Hours for a hectare in each part of the year's work.
    pub hours: BTreeMap<FieldWork, f64>,
    /// It is heavy and wet, and lifted out of the field and not picked.
    pub lifts: bool,
    /// Months north of the equator (1 to 12); turned round in the south.
    pub sown: u8,
    pub reaped: u8,
    /// Kilograms of nitrogen, phosphorus and potassium taken by a tonne.
    pub takes_npk: [f64; 3],
    /// Years it can stand on the same ground; a tree crop's first years give nothing.
    pub waits_years: f64,
    pub knows: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// A way in which a season harms a crop: the side to which it strays, in which months, and the
/// share of the crop that this takes when it strays by a half of the usual rain, or two degrees.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fear {
    pub side: Strays,
    /// Months north of the equator, one after another.
    pub months: Vec<u8>,
    pub costs: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strays { #[default] Dry, Wet, Cold, Warm }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldWork { #[default] Plough, Sow, Weed, Reap, Thresh, Hay, Water }

/// The parts of a farm's work as machines and teams share them out. [`FieldWork`] says what a
/// crop asks; this says which of it one kind of machine can take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FarmWork {
    Plough,
    Sow,
    Weed,
    Water,
    /// Corn, by sickle, scythe or reaper.
    Reap,
    /// Roots, cane and cabbages: what is heavy and wet.
    Lift,
    /// What is gathered piece by piece.
    Pick,
    Hay,
    Thresh,
    /// Feeding, milking, mucking out.
    Beasts,
    Fell,
    Cart,
    /// Clearing, hedging, spreading, hunting.
    #[default]
    Other,
}

/// What a living thing bears. A pair of two noughts says nothing and is no limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub coldest_month_c: [f64; 2],
    pub warmest_month_c: [f64; 2],
    pub warm_months: f64,
    pub rain_mm: [f64; 2],
    pub driest_months: f64,
    /// 0 dry, 1 wet.
    pub wetness: [f64; 2],
    pub steepest: f64,
    pub bears_salt: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Herd {
    pub key: String,
    /// The living animals, a good that travels on foot.
    pub good: String,
    /// What one grown animal gives in a year: milk, wool, manure, pull.
    pub gives: Bill,
    /// And when it is killed.
    pub killed: Bill,
    /// What one of its young gives that is not brought up but goes to the butcher in its first
    /// weeks: veal, lamb, kid, and the skin.
    pub calf: Bill,
    /// Share of the young that is brought up where such beasts are kept as they always were.
    /// Nought says all of them.
    pub reared: f64,
    /// Tonnes of dry feed in a year; the share that grass can be.
    pub eats_t: f64,
    pub grass: f64,
    pub young_a_year: f64,
    pub grown_years: f64,
    pub hours_a_year: f64,
    pub limits: Limits,
    /// Kilometres a day on its own feet to market.
    pub walks_km: f64,
    /// How it draws, for a beast that is put before a cart.
    pub draught: Option<Draught>,
    /// Another living good whose beasts can be broken to the same work in a winter: any steer makes an ox.
    pub broken_from: String,
    pub knows: Vec<String>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

/// A beast before a cart. The figures are read beside one another, and those of a horse are 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Draught {
    /// What it pulls, how fast it goes, and how many hours a day it can.
    pub pull: f64,
    pub pace: f64,
    pub hours: f64,
    /// The share of its feed that pasture and hay can be while it works, where that is less than for those that are kept to breed.
    pub grass: f64,
}

/// What a good that is nothing but feed counts for in a manger, tonne for tonne of dry feed: in place of grass and hay, or
/// in place of corn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fodder { pub rough: f64, pub corn: f64 }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Plant {
    pub key: String,
    pub shape: PlantShape,
    pub limits: Limits,
    /// Rocks and soils it favours. Empty: any.
    pub likes: Vec<String>,
    /// Metres tall when grown, and years to get there.
    pub tall_m: f64,
    pub grown_years: f64,
    /// Cubic metres of timber on a hectare when grown; nought for what is not felled.
    pub timber_m3_ha: f64,
    pub hard: bool,
    pub sheds: bool,
    pub flowers: Option<u8>,
    /// Which of the old lands it began on, 0 to 7, for lands that drifted apart.
    pub home: Vec<u8>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlantShape { #[default] Conifer, Broadleaf, Palm, Umbrella, Shrub, Grass, Reed, Cactus, Fern, Flower, Heath, Mangrove }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Animal {
    pub key: String,
    pub limits: Limits,
    /// "woods", "open", "water", "shore", "marsh".
    pub lives: Vec<String>,
    pub weight_kg: f64,
    /// Square kilometres one herd or family needs.
    pub room_km2: f64,
    pub together: u32,
    /// How near to people it stays, 0 not at all, 1 in the garden.
    pub bears_people: f64,
    pub home: Vec<u8>,
    pub mark: Mark,
    /// Fields that are surer than the rest, by name. See `marks` of a good.
    pub marks: BTreeMap<String, Mark>,
    pub source: String,
}
