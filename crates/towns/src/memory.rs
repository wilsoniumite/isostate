//! What this part remembers of each town and each street.

use crate::homes::Home;
use crate::worth::Curve;
use base::*;
use land::StreetPlan;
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
    pub harbour: bool,
    /// Streets and tracts that belong to it, in the order of their ids.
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
    /// Ground near by that could be let: tract, and pounds a room a year saved there.
    pub offers: Vec<(TractId, f32)>,
    pub looked: Option<Day>,

    // Rooms
    pub lets: Vec<Let>,
    pub rooms: f32,
    pub empty: f32,
    pub built_m2: i64,

    pub people: u32,
    pub on_land: u32,
    /// The most who ever lived here, and when.
    pub most: (u32, Day),
    /// Since when the market has not been worth its keep.
    pub poor_since: Option<Day>,
}

impl Town {
    pub fn new(key: Key, name: String, at: Spot, day: Day, why: Said, harbour: bool) -> Town {
        Town {
            key, name, at, node: None, founded: day, gone: None, into: None, why, harbour,
            streets: Vec::new(), tracts: Vec::new(), area_m2: 0,
            poles: vec![Pole { at, share: 1.0 }], pace: [1.0; SECTORS], a_km: 0.0, homes: Vec::new(), curve: Curve::default(),
            usual_warm: 0.0, usual_saves: 0.0,
            offers: Vec::new(), looked: None,
            lets: Vec::new(), rooms: 0.0, empty: 0.0, built_m2: 0,
            people: 0, on_land: 0, most: (0, day), poor_since: None,
        }
    }
    pub fn stands(&self) -> bool { self.gone.is_none() }
}

/// A place people go to every day, and which share of them.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Pole { pub at: Spot, pub share: f32 }

/// Rooms let to somebody.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Let { pub deal: DealId, pub street: StreetId, pub rooms: f32, pub shop: bool }

/// Houses the builders were told of, which are not on their page yet.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Called { pub since: Day, pub town: TownId, pub street: StreetId, pub rooms: f32, pub m2: f32 }

/// What is remembered of a street beside what the land holds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Along {
    pub town: TownId,
    /// How far its plots reach back on each side.
    pub deep_m: f32,
    /// A lane out among the fields.
    pub country: bool,
    /// Pounds a year that a room here saves its people in journeys, beside one at the edge.
    pub saves: f32,
    pub rooms: f32,
    pub let_out: f32,
    /// What was asked for a room a month at the last market, and when.
    pub ask: Price,
    pub asked: Option<Day>,
    pub empty_since: Option<Day>,
    pub clearing: Option<Clearing>,
}

/// Houses that are let no more, because something better is to stand there.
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

/// A street that was asked for and has no number yet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct NewStreet {
    pub town: TownId,
    pub plan: StreetPlan,
    pub deep_m: f32,
    pub country: bool,
    pub saves: f32,
    /// Houses of the first day, and the ground they stand on.
    pub first: Vec<First>,
    pub ground: Vec<(TractId, i64)>,
    /// Pounds for a square metre of it.
    pub price_m2: f64,
    pub wish: Option<Wish>,
}

/// Houses that stood before the first day, waiting for an owner.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct First { pub build: BuildId, pub wall: Option<MaterialId>, pub storeys: u8, pub built: i32, pub count: u32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum Asked { Node(TownId), Street(Box<NewStreet>) }

/// Houses and ground of the first day whose street has its number.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Waiting { pub street: StreetId, pub town: TownId, pub first: Vec<First>, pub ground: Vec<(TractId, i64)>, pub since: Day }

/// A lease agreed yesterday, to be entered today.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Fresh { pub town: TownId, pub deal: DealId, pub rooms: f32, pub shop: bool }

/// Tags of this part. A council asks for things of its own too, and its counters start low.
pub(crate) const TAGS: u32 = 0x4000_0000;
/// The tag of what needs no answer.
pub(crate) const NO_ANSWER: u32 = TAGS - 1;
