//! How a region stands on its first day (design page 15).
//!
//! `towns` says where the towns stand. Then a usual year of that country is worked out once, with
//! its prices ([`TownYear`]), and the parts open to it: whoever has trades, benches, plants, crops
//! or carts reads there how many. After that `world` lets the region live for some years before
//! 1750, if it is asked to, until what the plan has wrong has been put right by the region's own
//! rules.

use base::*;
use crate::LivesOn;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start { #[default] HalfSettled, Settled, NewLand }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beginning {
    pub start: Start,
    /// How full the old country is beside England in 1750, at 1.
    pub full: f64,
    /// People may come by sea.
    pub settlers: bool,
    pub seed: u64,
    /// Years lived before the first day, unseen. Usually none: the plan of the first day is a country
    /// that has fed and clothed itself for centuries, so there is nothing left for them to put right,
    /// and whoever begins a game wants to see it. `iso-run ... --before YEARS` asks for some.
    pub years_before: i32,
}

impl Default for Beginning {
    fn default() -> Self {
        Self { start: Start::HalfSettled, full: 1.0, settlers: false, seed: 1, years_before: 0 }
    }
}

/// What the parts are told when the old country is laid out.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Opening {
    pub beginning: Beginning,
    /// Tracts of the old country. Everything else is empty.
    pub old_country: Vec<TractId>,
    pub towns: Vec<FirstTown>,
    /// What a usual year of the old country takes and gives, in the order of the towns. Worked
    /// out once, before anybody opens.
    pub year: Vec<TownYear>,
    /// How the ground lies for that.
    pub laid_out: LaidOut,
}

/// How far the plough has gone in the old country, how much of its grass is mown and how much of it is
/// orchards, beside what one farmer by himself would do at the first prices: as much as there were
/// buyers for. Found with the plan, and `fields` lays the ground out by it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LaidOut {
    pub ploughed: f64,
    pub mown: f64,
    /// Of ground that is settled as closely as can be and is not under the plough, so large a part
    /// bears trees, vines or cane, where any that are asked for grow.
    pub planted: f64,
}

impl Default for LaidOut { fn default() -> Self { LaidOut { ploughed: 1.0, mown: 1.0, planted: 0.02 } } }

/// So much of each good and so many hours of each trade, in a year.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Takes { pub goods: Vec<(GoodId, f64)>, pub hours: Vec<(TradeId, f64)> }

/// What the land that sells in a town gives and takes in a usual year.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LandYear {
    /// Seed and what its own beasts eat of it taken off.
    pub gives: Vec<(GoodId, f64)>,
    pub takes: Takes,
    /// Pounds that it leaves whoever holds it.
    pub rent: f64,
    /// Which part of its fields, and so of their work and of what they bear, is in the hands of
    /// families.
    pub own: f64,
    /// Hours that felling a measure of each good of the woods takes. They grow whether or not
    /// anybody fells them, so what is felled is what is wanted.
    pub felled: Vec<(GoodId, f64)>,
    /// How it lies, and when it asks for hands.
    pub lies: LiesYear,
    /// What can be made in a yard of its farms, and for how many runs a year nature gives enough: no
    /// more fish is landed than grows again, and none where there is no water near.
    pub yards: Vec<(RecipeId, f64)>,
}

/// How the land that sells in a town lies in a usual year, and when it asks for hands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LiesYear {
    /// Hectares under the plough and of those really sown, of meadow, of pasture and common, of trees.
    pub plough: f64,
    pub sown: f64,
    pub meadow: f64,
    pub grass: f64,
    pub trees: f64,
    /// Hours of hands in each month, on the fields and with the beasts.
    pub months: [f64; 12],
    /// Which part of them is with the beasts, on any day alike.
    pub beasts: f64,
}

impl LiesYear {
    /// So many times another tract like this one.
    pub fn add(&mut self, one: &LiesYear, times: f64) {
        for (a, x) in [(&mut self.plough, one.plough), (&mut self.sown, one.sown), (&mut self.meadow, one.meadow), (&mut self.grass, one.grass), (&mut self.trees, one.trees), (&mut self.beasts, one.beasts)] { *a += x * times; }
        for (a, x) in self.months.iter_mut().zip(one.months) { *a += x * times; }
    }
}

/// Hours a year of each head of people who live in one way, children and the old counted in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HandHours {
    /// For hire in their own trade, as hours of somebody who knows it well; for hire in work that
    /// anybody can do; and at home, between children and meals.
    pub own: f64,
    pub other: f64,
    pub kitchen: f64,
    /// And what the house itself takes: cooking, washing, small children.
    pub house: f64,
}

/// Where the hours of a head go in a usual year: on the land, own or another's; for hire elsewhere;
/// at a bench at home; in the house. What is left nobody has work for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpentHours { pub land: f64, pub hire: f64, pub bench: f64, pub house: f64, pub left: f64 }

/// What a head of people who live in one way buys in a year, and has.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Basket {
    /// Measures that are used up in a year.
    pub uses: Vec<(GoodId, f64)>,
    /// What has to stand in the house for that.
    pub stands: Vec<(GoodId, f64)>,
    pub rooms: f64,
    /// Pounds a year for all of it, and what of that is rent.
    pub costs: f64,
    pub rent: f64,
}

/// The households of a country that nobody has moved into yet, for whoever plans it. `people`
/// answers by the rules its groups will live by.
pub trait Households: Sync {
    fn hours(&self, look: &crate::Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, school: f64) -> HandHours;
    /// With so many pounds a year, at the prices on the board.
    fn basket(&self, look: &crate::Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, school: f64, pounds: f64) -> Basket;
    /// Of those who live from the land, the part that has ground enough to live from. The others hire
    /// themselves out on the land.
    fn farmers(&self, look: &crate::Look) -> f64;
    /// How somebody lives who works at a trade, and how long they went to school.
    fn lives(&self, trade: TradeId) -> (LivesOn, f64);
    /// Hours a year of servants for each head of people who have so many pounds a year and live in so
    /// many rooms: who does this, and how much. The rest of the pounds buys what is in the basket.
    fn servants(&self, look: &crate::Look, town: TownId, lives: LivesOn, pounds: f64, rooms: f64) -> Option<(TradeId, f64)>;
    /// Work that anybody can take up.
    fn quick(&self, trade: TradeId) -> bool;
    /// Hours that hands from another trade need for an hour of practised ones at their own bench.
    /// None where they could not do it at all.
    fn slowness(&self, trade: TradeId) -> Option<f64>;
    /// Can this be made with what stands in every house?
    fn at_a_bench(&self, recipe: RecipeId) -> bool;
    /// What lies in a larder on the first day, a head.
    fn larder(&self, look: &crate::Look, town: TownId) -> Vec<(GoodId, f64)>;
    /// And what else a household that uses so much of each thing in a year has laid in by then.
    fn laid_in(&self, look: &crate::Look, uses: &[(GoodId, f64)]) -> Vec<(GoodId, f64)>;
    /// What an hour between meals is reckoned at, beside a labourer's hour for hire.
    fn home_hour(&self, look: &crate::Look) -> f64;
    /// Landlords, and masters, as a share of the people of a town of which so large a part lives
    /// on the land.
    fn owners(&self, look: &crate::Look, country: f64) -> [f64; 2];
}

/// What the plan of the first day is told by those who will live by it, in the order of the towns.
pub struct YearAsks<'a> {
    pub folk: &'a dyn Households,
    pub land: &'a [LandYear],
    /// What halls, houses and roads take to stay as they are, and those who are paid by all.
    pub upkeep: &'a [Takes],
    /// Of that, what the menders of houses and halls do.
    pub mended: &'a [Takes],
    /// What a tonne takes for each kilometre from town to town.
    pub carts: &'a Takes,
}

/// **The one plan for the first day.** A usual year of one town and its villages, as a country
/// lives it that has fed and clothed itself in these ways for centuries: what its people buy
/// with what they earn, who makes that, by which way and in how many hours, and who has those
/// hours. The hours that are wanted and those that people have are the same sum seen from its
/// two sides, so trades, benches, plants, pits, stores and purses that are all read from here
/// fit one another.
///
/// It is a beginning and no law. From the first morning on everybody goes by what they see.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TownYear {
    /// Who lives how, and on what.
    pub folk: Vec<FolkYear>,
    /// Nobody has lived here before: everybody has brought what a first year takes.
    pub new_land: bool,
    /// What is made by whom.
    pub work: Vec<WorkYear>,
    /// By [`TradeId`]: hours that are wanted here in a year, hours for hire of those who live by
    /// the trade, and hours of it that are done at home.
    pub wanted: Vec<f64>,
    pub had: Vec<f64>,
    pub at_home: Vec<f64>,
    /// Measures that are asked of the land in a year, for this town.
    pub land: Vec<(GoodId, f64)>,
    /// Measures that all who live and work here use in a year, and what comes about here.
    pub uses: Vec<(GoodId, f64)>,
    pub makes: Vec<(GoodId, f64)>,
    /// Measures for each head that lie in the larders and on the woodpiles on the first day. The rest
    /// of the harvest and of the winter's wood is in the barns and yards.
    pub larder: Vec<(GoodId, f64)>,
    /// How its land lies, when that asks for hands, and pounds a year that it leaves its holders.
    pub lies: LiesYear,
    pub rent: f64,
    /// What the menders of its houses and halls take.
    pub mended: Takes,
    /// What is brought from other towns.
    pub comes: Vec<(GoodId, TownId, f64)>,
    /// Tonnes and kilometres that the carriers of this town go for others.
    pub hauls: f64,
}

/// Some of a town's people who live in the same way, the children with their parents.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FolkYear {
    pub lives: LivesOn,
    pub trade: Option<TradeId>,
    /// All of them, as a share of everybody in the town and round it.
    pub share: f64,
    /// Years at school of the grown.
    pub school: f64,
    /// Where a head's hours go. Those of a farmer on the land are on his own.
    pub hours: SpentHours,
    /// Pounds a head and year: from wages, from what they make at home, from what they own.
    pub income: [f64; 3],
    /// Measures a head that they use up in a year, and things that stand in their houses.
    pub uses: Vec<(GoodId, f64)>,
    pub stands: Vec<(GoodId, f64)>,
    /// Rooms a head, and hours a year a head of servants who live in the house.
    pub rooms: f64,
    pub servants: f64,
}

/// Something made in a town in a usual year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkYear {
    pub recipe: RecipeId,
    pub place: WorkPlace,
    /// Runs in a year; and what each takes, with the wear of its tools, and the hours of each
    /// trade.
    pub runs: f64,
    pub takes: Vec<(GoodId, f64)>,
    pub hours: Vec<(TradeId, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorkPlace {
    /// At somebody's own bench or hearth.
    Home,
    /// In plants of this size, all of them together.
    Plant { build: BuildId, size: f64 },
    /// In a yard of the farms: boats, hives.
    Yard { build: BuildId, size: f64 },
    /// A mine or a quarry over a bed of ore, at this spot.
    Pit { build: BuildId, size: f64, bed: BedId, at: Spot },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FirstTown {
    pub at: Spot,
    pub name: String,
    pub why: Said,
    pub what: crate::Market,
    /// In the town itself, and on the land that sells there.
    pub people: u32,
    pub country_people: u32,
    pub tracts: Vec<TractId>,
    /// Its own streets with the houses along them, as they have come about by the first day.
    /// They are drawn before any part opens, so that nobody stakes out a yard across one.
    pub streets: Vec<FirstStreet>,
    /// Ground among them that has long been taken for what a town has in common.
    pub kept: Vec<OldYard>,
    /// How far from the market place nineteen rooms in twenty lie.
    pub reach_m: f64,
    /// From bank to bank, where its streets go on over a river. They have stood for as long as the
    /// streets beyond, and `building` puts them there with the roads of the old country.
    pub bridges: Vec<Line>,
}

/// One street of an old town. Its houses have no owner yet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FirstStreet {
    pub line: Line,
    pub plan: land::StreetPlan,
    pub half_m: f32,
    pub deep_m: f32,
    /// What a room there saves its people in journeys, in hours a year.
    pub saves: f32,
    pub laid: i32,
    pub houses: Vec<land::Houses>,
}

/// A yard for a church, a market hall or the like.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OldYard { pub what: BuildId, pub built: i32, pub edge: Ring, pub gate: Spot }

impl FirstTown {
    /// Would a yard lie on one of its streets, their plots or another yard?
    pub fn stands_on(&self, edge: &Ring) -> bool {
        let around = edge.bounds();
        self.kept.iter().any(|k| k.edge.overlaps(edge))
            || self.streets.iter().any(|s| {
                let wide = (s.half_m + s.deep_m) as f64;
                s.line.bounds().grown(wide).meets(&around) && s.line.strip(2.0 * wide).overlaps(edge)
            })
    }
}
