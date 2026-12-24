//! What a player can change. A game is its planet, its settings and the list of these.

use base::*;
use facts::Origin;
use land::{Shape, SiteUse, Use};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    /// The day it takes effect. A stake stands on its ground until then.
    pub day: Day,
    pub what: EditWhat,
    /// Switched off on the page of edits: kept in the list and not done.
    pub off: bool,
}

/// Things that ids name must exist on the day. An edit that finds its thing gone (a
/// works that was never founded in this history) does nothing and says so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EditWhat {
    Rename { thing: crate::Thing, name: String },
    // A town
    GiveCoin { to: Party, coin: Coin },
    GiveGoods { town: TownId, good: GoodId, amount: Amount },
    People { town: TownId, people: i32 },
    Harvest { town: TownId, times: f64 },
    Teach { town: TownId, idea: IdeaId },
    Unteach { town: TownId, idea: IdeaId },
    ForbidTrade { town: TownId, good: GoodId, forbid: bool },
    FoundTown { at: Spot, people: u32 },
    // Ground
    FoundWorks { at: Spot, recipe: RecipeId, size: f32 },
    Close { thing: crate::Thing },
    Public { at: Spot, build: BuildId, size: f32 },
    Shape { edge: Ring, to: Shape },
    LayOre { ore: OreId, origin: Origin, edge: Ring, top_m: f32, thick_m: f32, grade: f32 },
    TakeOre { bed: BedId },
    Cover { edge: Ring, what: Use },
    Soil { edge: Ring, times: f32 },
    Clear { site: SiteId, what: SiteUse },
    // Ways
    /// From one spot to another, by whatever others lie between. Laid by the hand itself, or
    /// `offered`: put before whoever would lay such a way for what it brings.
    Way { kind: WayKindId, from: Spot, via: Vec<Spot>, to: Spot, offered: bool },
    // The whole region
    Forbid { good: Option<GoodId>, recipe: Option<RecipeId>, forbid: bool },
    /// Changes how much of a good a recipe takes, for this game alone.
    Recipe { recipe: RecipeId, takes: GoodId, amount: f64 },
    HoldIdea { idea: IdeaId, hold: bool },
    IdeaYear { idea: IdeaId, year: i32 },
    Law { law: LawId, answer: u8 },
    Given { key: String, value: f64 },
    /// Moves one coin from one purse to another and nothing else: how the comparison
    /// learns how far histories part by themselves.
    OneCoin { luck: u64 },
    /// Coin for everybody in a town, to each group by its heads; or from everybody, as far as
    /// they have it.
    GiveTown { town: TownId, coin: Coin },
}
