//! What this part remembers of each town, each village and each street.

use crate::homes::Home;
use crate::worth::Curve;
use base::*;
use board::{LivesOn, Market};
use land::{Houses, StreetPlan};
use serde::{Deserialize, Serialize};

/// Directions a town is looked at in: a tram along one road makes that side alone longer.
pub(crate) const SECTORS: usize = 16;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Town {
    pub key: Key,
    pub name: String,
    pub at: Spot,
    pub node: Option<NodeId>,
    pub founded: Day,
    pub gone: Option<Day>,
    /// The town its land went to when it ended.
    pub into: Option<TownId>,
    pub why: Said,
    pub what: Market,
    /// The village that was given this market, and is one again when it ends.
    pub village: VillageId,
    pub harbour: bool,
    /// Streets and tracts that belong to it, in the order of their ids. The lanes of its
    /// villages are among them.
    pub streets: Vec<StreetId>,
    pub tracts: Vec<TractId>,
    pub area_m2: i64,

    // As last looked at, four times a year
    pub poles: Vec<Pole>,
    /// What a kilometre costs a traveller in each direction, beside walking it at 1.
    pub pace: [f32; SECTORS],
    /// Pounds a year that a room costs its people for each kilometre they have to walk.
    pub a_km: f32,
    pub homes: Vec<Home>,
    pub curve: Curve,
    /// What the usual room of the town costs to warm, and saves in journeys. The rent of
    /// the day is the rent of that room; a better one is worth more.
    pub usual_warm: f32,
    pub usual_saves: f32,
    /// The same of the usual room in the lanes of its villages, which have a rent of their own: what it costs to warm.
    /// Ways to work it saves nobody. And what a room there costs its people in ways to market beside one in the streets.
    pub lane_warm: f32,
    pub walk: f32,
    /// Of the rooms in the lanes, the part from which one gets to work in the town and home again in a day.
    pub near: f32,
    /// Ground near by that could be let: tract, and pounds a room a year saved there.
    pub offers: Vec<(TractId, f32)>,
    pub looked: Option<Day>,
    /// How many times as far as on foot its people come in an hour, all their ways together.
    pub reach: f32,
    /// Kilometres by road from its villages, and journeys to market a year for each who lives
    /// there.
    pub way_km: f32,
    pub trips: f32,

    // Rooms, those in its villages counted in
    pub lets: Vec<Let>,
    pub rooms: f32,
    pub empty: f32,
    /// Of both, those in the lanes.
    pub lanes: [f32; 2],
    /// Rooms that families have on a lease, and pounds that they pay for all of them ([`board::TownLine::on_lease`]), as of the last market day.
    pub on_lease: (f32, ByMonth<f32>),
    /// Ground built over in the town itself, and metres of its own streets.
    pub built_m2: i64,
    pub streets_m: f32,

    /// Everybody who belongs to it, and how many of them live in its villages.
    pub people: u32,
    pub country: u32,
    /// Of those who live in each way, in the order of `LivesOn`, the share whose rooms are out
    /// in the villages. They are counted on every market day for rooms; until the first there is
    /// only a guess of how many of everybody live in the town.
    pub out: [f32; board::LIVINGS.len()],
    pub counted: bool,
    pub inside: f32,
    /// The most who ever lived in the town itself, and when.
    pub most: (u32, Day),
    /// Since when the market has not been worth its keep, or those who kept it have gone.
    pub poor_since: Option<Day>,
    /// The hall that its founders built, until a council has it.
    pub hall: Option<SiteId>,
    /// Hands that could keep a market here, and merchants who have a store in it, when it last asked itself.
    pub keepers: (f32, u16),
    /// When somebody last looked in vain for a field beside the town through which a street could go.
    pub no_field: Option<Day>,
}

impl Town {
    #[allow(clippy::too_many_arguments)]
    pub fn new(key: Key, name: String, at: Spot, day: Day, why: Said, what: Market, village: VillageId, harbour: bool) -> Town {
        Town {
            key, name, at, node: None, founded: day, gone: None, into: None, why, what, village, harbour,
            streets: Vec::new(), tracts: Vec::new(), area_m2: 0,
            poles: vec![Pole { at, share: 1.0 }], pace: [1.0; SECTORS], a_km: 0.0, homes: Vec::new(), curve: Curve::default(),
            usual_warm: 0.0, usual_saves: 0.0, lane_warm: 0.0, walk: 0.0, near: 0.0,
            offers: Vec::new(), looked: None, reach: 1.0,
            way_km: 0.0, trips: 0.0,
            lets: Vec::new(), rooms: 0.0, empty: 0.0, lanes: [0.0; 2], on_lease: (0.0, ByMonth::NONE), built_m2: 0, streets_m: 0.0,
            people: 0, country: 0, out: [0.0; board::LIVINGS.len()], counted: false, inside: 0.0, most: (0, day), poor_since: None, hall: None, keepers: (0.0, 0), no_field: None,
        }
    }
    pub fn stands(&self) -> bool { self.gone.is_none() }
    /// Rooms, and those in which nobody lives: of the streets of the town, or of the lanes on its land.
    pub fn stock(&self, lane: bool) -> [f32; 2] { if lane { self.lanes } else { [(self.rooms - self.lanes[0]).max(0.0), (self.empty - self.lanes[1]).max(0.0)] } }
    /// Pounds a year that a room is worth more to those who live in it than the usual one that is let at the same rent: what it costs less to
    /// warm, and saves in journeys.
    pub fn better(&self, lane: bool, warm: f64, saves: f64) -> f64 { if lane { self.lane_warm as f64 - warm + saves } else { (self.usual_warm as f64 - warm) + saves - self.usual_saves as f64 } }
    /// The share of each kind of people who live in its villages. While nobody has counted,
    /// farm people do first of all, and of the others as many as make up the number.
    pub fn lives_out(&self, kinds: &[f64; board::LIVINGS.len()]) -> [f32; board::LIVINGS.len()] {
        if self.counted { return self.out; }
        let (all, land) = (kinds.iter().sum::<f64>(), kinds[LivesOn::Land as usize]);
        let country = all * (1.0 - self.inside as f64);
        let others = ((country - land).max(0.0) / (all - land).max(1.0)).min(1.0) as f32;
        let mut out = [others; board::LIVINGS.len()];
        out[LivesOn::Land as usize] = if land > 0.0 { (country / land).min(1.0) as f32 } else { 1.0 };
        out
    }
    /// Those who live in the town itself.
    pub fn own(&self) -> u32 { self.people.saturating_sub(self.country) }
    /// Is a spot so far from the last houses that whoever works there lives there too?
    pub fn is_out(&self, at: Spot) -> bool { at.far(self.at) > board::goes_to_work_m(self.reach as f64) + maths::sqrt(self.built_m2.max(0) as f64) }
}

/// A place on a town's land where people live together. It has a name and lanes and no
/// prices of its own: it trades at the town's. A town only ever comes about by giving a
/// village a market, so every town stands on this list as well.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Village {
    pub key: Key,
    pub name: String,
    pub at: Spot,
    /// The tract it lies in. It sells where that sells.
    pub tract: TractId,
    pub began: Day,
    /// Since when there is nothing left of it.
    pub gone: Option<Day>,
    /// The market that is held here, and how often one was begun.
    pub market: Option<TownId>,
    pub raised: u8,
    /// Its lanes, in the order of their ids. While it holds a market they are the town's.
    pub streets: Vec<StreetId>,
    /// Those who live in its lanes; those in houses on the farms round it; and those out there who have
    /// no roof.
    pub people: u32,
    pub on_farms: u32,
    pub roofless: u32,
    /// What a market here would save and what it would take, in hours a year, as it was found
    /// when the village last asked itself; and whether carts have a place to stop here yet.
    pub saves: f32,
    pub keep: f32,
    pub on_the_ways: bool,
    /// A market is to be held here, and its hall is being built.
    pub ready: Option<crate::founders::Ready>,
}

impl Village {
    /// Is it a village today, neither a market nor a ruin?
    pub fn stands(&self) -> bool { self.gone.is_none() && self.market.is_none() }
    /// All who belong to it: in its lanes, on the farms round it, and those out there without a roof.
    pub fn everybody(&self) -> u32 { self.people + self.on_farms + self.roofless }
}

/// Whose a new street is to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Belongs {
    Town,
    Village(VillageId),
    /// Out among the fields: it joins the village next to it, or begins one.
    Fields,
}

/// A place people go to every day, and which share of them.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Pole { pub at: Spot, pub share: f32 }

/// Rooms let to somebody.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Let { pub deal: DealId, pub street: StreetId, pub rooms: f32, pub shop: bool }

/// Houses the builders were told of, which are not on their page yet.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Called { pub since: Day, pub town: TownId, pub street: StreetId, pub rooms: f32, pub front_m: f32 }

/// Houses that were finished in a town these last years, or given up half built, and how many months it took from
/// the day they were ordered. It is from these, and from those that still stand open, that people know how long
/// a house takes here.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Stood { pub day: Day, pub town: TownId, pub build: BuildId, pub count: u32, pub months: f32, pub done: bool }

/// What is remembered of a street beside what the land holds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Along {
    pub town: TownId,
    /// The village it is a lane of. None: it is one of the town's own streets.
    pub village: Option<VillageId>,
    /// Pounds a year that a room here saves its people in journeys, beside one at the edge.
    pub saves: f32,
    pub rooms: f32,
    pub let_out: f32,
    /// What was asked for a room a month at the last market, and when.
    pub ask: Price,
    pub asked: Option<Day>,
    /// Since when a house in it has stood without a tenant, or since when there has been none in it at all.
    pub empty_since: Option<Day>,
    pub clearing: Option<Clearing>,
    /// When somebody last looked in vain for a way for another street from here.
    pub no_way: Option<Day>,
}

/// Houses that are let no more, because something better is to stand there: so many of those of one kind and year which belong to whoever
/// means to build (`then`). Of his neighbours' none.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Clearing {
    pub build: BuildId,
    pub built: i32,
    pub count: u32,
    pub rooms_each: f32,
    pub since: Day,
    pub then: Wish,
}

/// Houses that somebody has decided to build.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Wish {
    pub who: Party,
    pub purse: PurseId,
    pub build: BuildId,
    pub storeys: u8,
    pub count: u32,
    /// Pounds, for all of them.
    pub cost: f64,
    pub a_year: f64,
    pub own: f64,
    pub why: Said,
}

impl Clearing {
    /// Is it of these houses that some are to be pulled down? Each of them has so many rooms.
    pub fn is_of(&self, h: &Houses, rooms_each: f64) -> bool { h.build == self.build && h.built == self.built && h.owner == self.then.who && rooms_each as f32 == self.rooms_each }
}

impl Wish {
    /// So many fewer of them.
    pub fn without(&mut self, houses: u32) {
        let left = self.count.saturating_sub(houses);
        let part = left as f64 / self.count.max(1) as f64;
        (self.count, self.cost, self.a_year, self.own) = (left, self.cost * part, self.a_year * part, self.own * part);
    }
}

/// A street that was asked for and has no number yet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct NewStreet {
    pub town: TownId,
    pub plan: StreetPlan,
    pub half_m: f32,
    pub deep_m: f32,
    pub belongs: Belongs,
    pub saves: f32,
    /// Houses of the first day, and the ground they stand on.
    pub first: Vec<Houses>,
    pub ground: Vec<(TractId, i64)>,
    /// Pounds for a square metre of it.
    pub price_m2: f64,
    pub wish: Option<Wish>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum Asked { Node(TownId), Street(Box<NewStreet>) }

/// Houses and ground of the first day whose street has its number.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Waiting { pub street: StreetId, pub town: TownId, pub first: Vec<Houses>, pub ground: Vec<(TractId, i64)>, pub since: Day }

/// A lease agreed yesterday, to be entered today.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Fresh { pub town: TownId, pub deal: DealId, pub rooms: f32, pub shop: bool }

/// Tags of this part. A council asks for things of its own too, and its counters start low.
pub(crate) const TAGS: u32 = 0x4000_0000;
/// The tag of what needs no answer.
pub(crate) const NO_ANSWER: u32 = TAGS - 1;
