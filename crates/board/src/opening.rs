//! How a region stands on its first day (design page 15).
//!
//! `towns` says where the towns stand. Then a usual year of that country is worked out once, with
//! its prices ([`TownYear`], `first_day`), and the parts open to it: whoever has trades, benches, plants, crops
//! or carts reads there how many. After that `world` lets the region live for some years before
//! the first day, if it is asked to, until what the plan has wrong has been put right by the region's
//! own rules.
//!
//! A game can open later than 1750. Then the years between are gone through first, and what came of
//! them stands in [`Past`] (`TREATIES.md`, 128 and 129).

use base::*;
use crate::LivesOn;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start { #[default] HalfSettled, Settled, NewLand }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beginning {
    pub start: Start,
    /// Where a half settled region is told which land is the old one: a spot on it, on the flat sheet of the region. That land is old
    /// country from sea to sea, with the islands off its coast, and every other is empty, however large either is. Without
    /// it `towns` looks for a border that leaves about half of the land on each side.
    pub old_land: Option<Spot>,
    /// How full the old country is beside England in 1750, at 1.
    pub full: f64,
    /// People may come by sea.
    pub settlers: bool,
    pub seed: u64,
    /// Years lived before the first day, unseen. Usually none: the plan of the first day is a country
    /// that has fed and clothed itself for centuries, so there is nothing left for them to put right,
    /// and whoever begins a game wants to see it. `iso-run ... --before YEARS` asks for some.
    pub years_before: i32,
    /// The year in which it opens. A country of a later year than the first of the calendar is a
    /// guess at how it would stand ([`Past`]), and the player is told so; the honest history is the
    /// one that is lived.
    pub year: i32,
}

impl Beginning {
    /// The latest year in which a game can open: after it nobody knows how a country stood.
    pub const LAST_YEAR: i32 = 2020;
    /// The first day that anybody plays.
    pub fn first_day(&self) -> Day { Day::of(self.year, Month(0), 1) }
    /// The day before the first that is lived, seen or unseen: on it the country is laid out.
    pub fn eve(&self) -> Day { self.first_day() - (self.years_before.max(0) * calendar::DAYS_IN_YEAR + 1) }
    /// The year as whose country it is laid out.
    pub fn as_of(&self) -> i32 { self.year - self.years_before.max(0) }
    /// Is that later than the calendar begins, so that what happened until then is a guess?
    pub fn is_later(&self) -> bool { self.as_of() > calendar::FIRST_YEAR }
}

impl Default for Beginning {
    fn default() -> Self {
        Self { start: Start::HalfSettled, old_land: None, full: 1.0, settlers: false, seed: 1, years_before: 0, year: calendar::FIRST_YEAR }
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
    /// How each tract lies in it and what its fields hold for that year to come back every year.
    pub holds: Vec<(TractId, OldField)>,
    /// What came about in the years before it, for a game that opens later than the calendar begins.
    pub past: Past,
    /// Where people had dug in the centuries before the first day what somebody always pays for, and what is gone there.
    /// The land no longer has it.
    pub dug: Vec<OldDigging>,
}

/// A tract as centuries of the same farming have left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OldField {
    /// Which parts of it are ploughed, mown, grazed, planted with trees that bear and kept as coppice.
    pub lies: [f64; 5],
    /// Kilograms a hectare of the three foods of plants and of slow dung in its fields, and how sweet they are.
    pub food: [f32; 3],
    pub mould: f32,
    pub sweet: f32,
    /// The part of them that families work.
    pub own: f32,
}

/// An old working: ore that was dug at one place before anybody kept a book, of each of the three parts of its bed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OldDigging {
    pub bed: BedId,
    pub at: Spot,
    /// The nearest town, by its place in the list.
    pub town: u32,
    pub tonnes: [Amount; 3],
    pub barren_t: f64,
    /// How far down it had got when they stopped.
    pub deep_m: f32,
}

/// What had come about in a country by the year in which a game opens there, as far as it can be
/// reckoned without living it: the years are gone through one after another by the rates that the
/// ideas, births and deaths of the game itself go by, for the country as one place (`first_day`,
/// between). A game that opens in the first year of the calendar has the same page, with nothing on
/// it but what was old by then.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Past {
    /// By idea: the year in which it was first had here. None for what nobody has yet.
    pub ideas: Table<IdeaId, Option<i32>>,
    /// People in the country, by year from the first of the calendar to the one in which it opens;
    /// and as many as its land would have fed in each.
    pub people: Vec<f64>,
    pub fed: Vec<f64>,
    /// By age in years: how many there are beside the others on the first day.
    pub ages: Vec<f64>,
    /// The part of the children that parents expect to live.
    pub lives: f64,
    /// Of the couples, those who plan how many children they have.
    pub plans: f64,
    /// Land beyond the old country that was taken up since, and in which year.
    pub settled: Vec<(TractId, i32)>,
    /// Years at school of the grown, by the laws under which they were children.
    pub schooled: f64,
    /// Beds of ore that show nowhere and were bored into, and the year of it.
    pub found: Vec<(BedId, i32)>,
    /// How far the plan of the first day was from standing still when the search for it ended: of all that is wanted off the land, by worth, how much too much or
    /// too little of each thing its farmers grow. Over a fifth or so its first harvests will not be like one another.
    pub off: f64,
}

impl Past {
    /// Was it known here in a year?
    pub fn knew(&self, idea: IdeaId, year: i32) -> bool { self.ideas.get(idea).copied().flatten().is_some_and(|y| y <= year) }
    /// How many times as many people there are as when the calendar began.
    pub fn grown(&self) -> f64 { match (self.people.first(), self.people.last()) { (Some(a), Some(b)) if *a > 0.0 => b / a, _ => 1.0 } }
}

/// So much of each good and so many hours of each trade: in a year, unless `T` says otherwise.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Takes<T = ByYear<f64>> { pub goods: Vec<(GoodId, T)>, pub hours: Vec<(TradeId, T)> }

/// What a house of the town's sells in a usual year: measures of it that it gives, and pounds that one costs the hall, which asks no more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sold { pub good: GoodId, pub much: ByYear<f64>, pub each: f64 }

/// What the land that sells in a town gives and takes in a usual year.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LandYear {
    /// Seed and what its own beasts eat of it taken off.
    pub gives: Vec<(GoodId, ByYear<f64>)>,
    pub takes: Takes,
    /// Pounds that it leaves whoever holds it, and those of them that stay with families who own the
    /// ground that they work.
    pub rent: ByYear<f64>,
    pub owned: ByYear<f64>,
    /// Which part of its fields, and so of their work and of what they bear, is in the hands of
    /// families.
    pub own: f64,
    /// Hours that felling a measure of each good of the woods takes. They grow whether or not
    /// anybody fells them, so what is felled is what is wanted.
    pub felled: Vec<(GoodId, f64)>,
    /// Cubic metres of wood in a measure of each of those, and cubic metres that grow in a year on its waste and in
    /// its woods.
    pub wood_m3: Vec<(GoodId, f64)>,
    pub grows_m3: ByYear<f64>,
    /// How it lies, and when it asks for hands.
    pub lies: LiesYear,
    /// What can be made in a yard of its farms, and for how many runs a year nature gives enough: no
    /// more fish is landed than grows again, and none where there is no water near.
    pub yards: Vec<(RecipeId, ByYear<f64>)>,
}

/// What is done on the land, as `fields` tells it apart.
pub const LAND_JOBS: [&str; 13] = ["plough", "sow", "weed", "water", "reap", "lift", "pick", "hay", "thresh", "beasts", "fell", "cart", "other"];

/// How the land that sells in a town lies in a usual year, and when it asks for hands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LiesYear {
    /// Hectares under the plough and of those really sown, of meadow, of pasture and common, of trees.
    pub plough: f64,
    pub sown: f64,
    pub meadow: f64,
    pub grass: f64,
    pub trees: f64,
    /// Of the fields those that families work for themselves, and pounds that a hectare of all of them leaves.
    pub own: f64,
    pub leaves: f64,
    /// Of the hay that its farmers are short of, the part that their neighbours have over.
    pub lent: f64,
    /// Hours of hands in each month, on the fields and with the beasts; those that all hoeing would take; and those of it that are done.
    pub months: [f64; 12],
    pub hoes: [f64; 12],
    pub hoed: [f64; 12],
    /// Which part of them is with the beasts, on any day alike.
    pub beasts: f64,
    /// Hours of hands and teams in the year by what is done, in the order of [`LAND_JOBS`].
    pub jobs: [f64; LAND_JOBS.len()],
}

impl LiesYear {
    /// Hectares under the plough, the scythe, the beasts and the trees.
    pub fn farmed(&self) -> f64 { self.plough + self.meadow + self.grass + self.trees }
    /// The part of all hoeing that is done, by month.
    pub fn clean(&self) -> [f64; 12] { std::array::from_fn(|m| if self.hoes[m] > 0.0 { self.hoed[m] / self.hoes[m] } else { 1.0 }) }
    /// So many times another tract like this one.
    pub fn add(&mut self, one: &LiesYear, times: f64) {
        for (a, x) in [(&mut self.plough, one.plough), (&mut self.sown, one.sown), (&mut self.meadow, one.meadow), (&mut self.grass, one.grass), (&mut self.trees, one.trees), (&mut self.own, one.own), (&mut self.beasts, one.beasts)] { *a += x * times; }
        for (a, x) in self.months.iter_mut().zip(one.months).chain(self.hoes.iter_mut().zip(one.hoes)).chain(self.hoed.iter_mut().zip(one.hoed)) { *a += x * times; }
        for (a, x) in self.jobs.iter_mut().zip(one.jobs) { *a += x * times; }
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
    /// Measures that are used up.
    pub uses: Vec<(GoodId, ByYear<f64>)>,
    /// What has to stand in the house for that.
    pub stands: Vec<(GoodId, f64)>,
    pub rooms: f64,
    /// Pipes and wires that lead into such homes, by what comes through them, and into which part of
    /// them.
    pub joined: Vec<(GoodId, f64)>,
    /// Pounds for all of it, and what of that is rent.
    pub costs: ByYear<f64>,
    pub rent: ByYear<f64>,
    /// Pounds that an hour of rest is worth to somebody who has so much, if he is at work all the year.
    pub rest: f64,
    /// What a pound more is worth to him, in the units of `facts/people/wants.toml`.
    pub worth: f64,
    /// How much likelier than in the best conditions of 1750 the small, the grown and the old die who live so.
    pub dangers: [f64; 3],
}

/// The households of a country that nobody has moved into yet, for whoever plans it. `people`
/// answers by the rules its groups will live by.
pub trait Households: Sync {
    fn hours(&self, look: &crate::Look, town: TownId, lives: LivesOn, trade: Option<TradeId>, school: f64) -> HandHours;
    /// Of those hours, the ones that they give for so much an hour in their own trade, in work that anybody can
    /// do and at home, when an hour of rest is worth so much to them ([`Basket::rest`]).
    fn offers(&self, look: &crate::Look, hours: HandHours, pays: [f64; 3], rest: f64) -> HandHours;
    /// The year of work, before the law, to which the custom of a town has come by the year in which it opens: `hands` are the people who work
    /// there, by how many they are, what an hour is paid and what an hour of rest is worth to them ([`Basket::rest`]).
    fn year_by_now(&self, look: &crate::Look, town: TownId, hands: &[(f64, f64, f64)]) -> crate::YearOfWork;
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
    /// Pounds that an hour of somebody who knows a trade is worth at a bench at home, where one for hire is paid
    /// `wage` and a labourer's `common`. Work that anybody can do between meals brings no more than those
    /// hours are worth, and he who lives by it sells beside them.
    fn at_home(&self, look: &crate::Look, trade: TradeId, wage: f64, common: f64) -> f64 { self.slowness(trade).map_or(wage, |s| (s * common * self.home_hour(look)).min(wage)) }
    /// The hours of one run of something made at home, as whoever makes it does all of it himself.
    fn by_one(&self, hours: &[(TradeId, f64)]) -> Vec<(TradeId, f64)>;
    /// Can this be made with what stands in every house?
    fn at_a_bench(&self, recipe: RecipeId) -> bool;
    /// What lies in a larder on the first day, a head.
    fn larder(&self, look: &crate::Look, town: TownId) -> Vec<(GoodId, f64)>;
    /// And what else a household that uses so much of each thing in a year has laid in by then: until it goes to market again, and against a bad year.
    fn laid_in(&self, look: &crate::Look, town: TownId, uses: &[(GoodId, ByYear<f64>)]) -> Vec<(GoodId, [f64; 2])>;
    /// What an hour between meals is reckoned at, beside a labourer's hour for hire.
    fn home_hour(&self, look: &crate::Look) -> f64;
    /// Those who have stopped working, as a share of all people of a town who do not live on what they own; and pounds a year that a head of them
    /// lives on, which those who work there give up: the pension that the law promises, and what children do for their parents.
    fn at_rest(&self, look: &crate::Look, town: TownId) -> [f64; 2];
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
    /// What halls sell to whoever wants it, and who does it is among those: water, drains, care.
    pub sold: &'a [Vec<Sold>],
    /// Of that, what the menders of houses and halls do.
    pub mended: &'a [Takes],
    /// What a tonne takes for each kilometre from town to town.
    pub carts: &'a Takes<f64>,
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
    /// What of that nobody can make there, because it asks for a works or a mine, and which part of a year's use of it they have brought:
    /// salt, iron, a bolt of cloth. What comes off a field nobody ships.
    pub brought: Vec<(GoodId, f64)>,
    /// The year of work by the custom of those who live there, with which all of it was reckoned. Nought in the first year of the calendar,
    /// when it is as it always was.
    pub custom: crate::YearOfWork,
    /// What is made by whom.
    pub work: Vec<WorkYear>,
    /// By [`TradeId`]: hours that are wanted here in a year, hours for hire of those who live by
    /// the trade, and hours of it that are done at home.
    pub wanted: Vec<ByYear<f64>>,
    pub had: Vec<ByYear<f64>>,
    pub at_home: Vec<ByYear<f64>>,
    /// Measures that are asked of the land in a year, for this town.
    pub land: Vec<(GoodId, ByYear<f64>)>,
    /// Measures that all who live and work here use in a year, and what comes about here.
    pub uses: Vec<(GoodId, ByYear<f64>)>,
    pub makes: Vec<(GoodId, ByYear<f64>)>,
    /// Measures for each head that lie in the larders and on the woodpiles on the first day. The rest
    /// of the harvest and of the winter's wood is in the barns and yards.
    pub larder: Vec<(GoodId, f64)>,
    /// What of that they keep against a bad year. It was laid in long ago, and no barn has less of the last harvest for it.
    pub kept: Vec<(GoodId, f64)>,
    /// How its land lies, when that asks for hands, and pounds a year that it leaves its holders.
    pub lies: LiesYear,
    pub rent: ByYear<f64>,
    /// Which part that is of what its farmers reckon, each by the best that he could grow himself. No more is
    /// paid than is left over in the country.
    pub pays_rent: f64,
    /// What the menders of its houses and halls take.
    pub mended: Takes,
    /// What is brought from other towns.
    pub comes: Vec<(GoodId, TownId, ByYear<f64>)>,
    /// Tonnes and kilometres that the carriers of this town go for others.
    pub hauls: ByYear<f64>,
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
    pub income: [ByYear<f64>; 3],
    /// Measures a head that they use up in a year, and things that stand in their houses.
    pub uses: Vec<(GoodId, ByYear<f64>)>,
    pub stands: Vec<(GoodId, f64)>,
    /// The part of their homes into which a pipe or a wire leads, by what comes through it.
    pub joined: Vec<(GoodId, f64)>,
    /// Rooms a head, and hours a year a head of servants who live in the house.
    pub rooms: f64,
    pub servants: ByYear<f64>,
}

/// Something made in a town in a usual year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkYear {
    pub recipe: RecipeId,
    pub place: WorkPlace,
    /// Runs in a year; and what each takes, with the wear of its tools, and the hours of each
    /// trade.
    pub runs: ByYear<f64>,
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
    /// Turbines in a wall across a valley: on which stretch of river, how many metres along its line, and how high.
    Dam { build: BuildId, size: f64, reach: ReachId, along_m: f32, high_m: f32 },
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
    /// What it keeps for everybody beside the churches and halls of old, in a later year than the first
    /// of the calendar: said by `state`, which chose it by the sum of its councils, and given ground
    /// with the streets. And pipes under those, in metres.
    pub public: Vec<PublicHouse>,
    pub nets: Vec<(BuildId, f64)>,
    /// How far from the market place nineteen rooms in twenty lie.
    pub reach_m: f64,
    /// From bank to bank, where its streets go on over a river. They have stood for as long as the
    /// streets beyond, and `building` puts them there with the roads of the old country.
    pub bridges: Vec<Line>,
}

/// A house that a town keeps for everybody.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PublicHouse {
    pub what: BuildId,
    pub size: f64,
    /// The year since which somebody here knew how to build it, or since which the law asks for it.
    pub since: i32,
    pub stands: Stands,
}

/// Where people would have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stands {
    /// By the market place.
    Middle,
    /// Among the houses of a quarter that has none yet.
    Quarter,
    /// Where the last houses stood when it was built, and ground was cheap.
    Edge,
    /// The same, by the water.
    Water,
}

/// One street of an old town. Its houses have no owner yet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FirstStreet {
    pub line: Line,
    pub plan: land::StreetPlan,
    pub half_m: f32,
    pub deep_m: f32,
    /// What a room there saves its people in journeys, in hours.
    pub saves: ByYear<f32>,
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
