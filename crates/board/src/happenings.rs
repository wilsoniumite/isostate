//! What has happened. A rule tells it once, when it happens, with its reason. News,
//! stories, ticks on graphs and the lives of towns and works are all made from these.

use base::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Happening {
    pub day: Day,
    pub what: What,
    /// Everything it concerns. A thing's story is all happenings that name it.
    pub of: Vec<crate::Thing>,
    pub at: Option<Spot>,
    pub said: Said,
    /// Why, if the one who tells it knows. Never a guess.
    pub because: Option<Said>,
    /// How large it is of its kind, 1 being ordinary: decides whether it makes the news.
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum What {
    TownFounded, TownGone, TownOvertook,
    /// A post is a market and no town ([`crate::Market`]), so the news of towns is not about it.
    PostFounded, PostGone,
    WorksOpened, WorksGrew, WorksChanged, WorksSlack, WorksClosed, WorksSold, WorksReopened,
    MineSunk, MineSpent, OreFound, HoleDry,
    /// People who have nothing over their heads when the frost comes.
    NoRoof,
    WayOpened, WayBettered, WayClosed, HousesBuilt, HousesFell, PublicOpened, ProjectStopped,
    /// A line, a mine or a large works that is being built will cost more than was thought.
    CostsMore,
    IdeaFirst, IdeaSpread, IdeaForgotten,
    /// The first news has come to a town by a wire.
    NewsQuicker,
    HarvestPoor, HarvestGood, WoodKept, LandSold, LandTaken, Flood, Ice, Hunger, Sickness, Settlers, Graduates,
    /// Hungry people come to a town on foot from others.
    OnTheRoad,
    PriceRan, GoodFirst, GoodGone,
    FirmFounded, FirmFailed,
    /// What ruined whoever built it sells so cheaply that others get rich.
    FollyFed,
    BankFailed, BankShort, BankLost,
    LawChanged, TreasuryShort,
    ByHand,
    /// What only somebody with a memory can say, at the end of a year (`record`): that far more people left a town or the country than came, that
    /// most of what the works could make is not made, and that hardly anybody follows a trade any more that once fed thousands.
    PeopleLeft, WorksIdle, TradeGone,
}
