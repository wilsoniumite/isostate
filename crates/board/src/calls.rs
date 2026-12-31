//! What one part asks of another. Heard the next morning by whoever it concerns.

use base::*;
use books::Pledge;
use facts::LoanKind;
use land::{Plot, StreetPlan};
use serde::{Deserialize, Serialize};
use ways::LinePlan;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Call {
    // To `building`
    /// Somebody wants something built, has reckoned that it pays, and says with what
    /// coin of their own.
    Build(Box<Plan>),
    /// Stop, or go on, or give up a project.
    Halt { project: ProjectId, how: Halt, why: Said },
    /// A plant or a way needs mending beyond its owner's usual upkeep.
    Mend { site: SiteId, bill: Coin },
    /// A landlord wants houses of his in one street mended, and pays for it.
    MendHouses(Box<HousesToMend>),

    /// Somebody who means to begin something asks people to put coin into it, against a
    /// share of what will be left over. Each group decides for itself, on what it has to
    /// spare and how patient it is. Whoever joins pays (`Why::Founded`) and agrees a
    /// `Terms::Owned` for its part of `parts`, both on the same day.
    ///
    /// Of a line `gains` says what it would save. Whoever holds ground along it or trades there may join
    /// for that, though it earns too little for anybody else: each by his own sum (`cost::along`).
    ///
    /// `whose` names the group of whoever means to have a small shop and to sit in it himself. Nobody else is asked.
    Stake { by: Party, purse: PurseId, town: TownId, coin: Coin, earns: f64, parts: u32, until: Day, why: Said, gains: Option<Gains>, whose: Option<GroupId> },

    /// Farmland is for sale: so much of what is worked round a town, for so much coin, and whoever
    /// has it is paid so much rent a year by the farms there. Each group of the town decides for
    /// itself. Whoever buys pays into `purse` and says so with [`Call::GroundSold`] on the same day;
    /// what nobody wants stays with `by`.
    GroundForSale { by: Party, purse: PurseId, town: TownId, m2: i64, coin: Coin, a_year: ByYear<Coin>, until: Day, why: Said },
    /// So much of it has been bought and paid for. `fields` writes the rent in the new owner's name.
    GroundSold { by: Party, to: Party, to_purse: PurseId, town: TownId, m2: i64, coin: Coin },
    /// A lender whose loan stood on farmland and was not paid has the land for so much of the debt.
    GroundTaken { by: Party, purse: PurseId, from: Party, town: TownId, coin: Coin },

    // From `building`
    /// Finished. Whoever it was for takes it over tomorrow.
    Built { project: ProjectId, for_whom: Party, what: ProjectWhat, town: TownId, site: Option<SiteId>, link: Option<LinkId>, cost: Coin },
    /// It will not be built. `what` is what was asked for, as in `Built`, so whoever had
    /// several things rising knows which one it was.
    GivenUp { project: ProjectId, for_whom: Party, what: ProjectWhat, town: TownId, why: Said },

    // From `works`
    WorksClosed { works: WorksId, firm: FirmId, town: TownId, hands: f32, why: Said },
    /// It has lacked so many hands for some weeks (`lacks`) beside the others it has (`all` together), and
    /// lies out in the country. `towns` weighs a row of cottages by its gate against the wages for which people
    /// would come from further away; the firm pays for them.
    NeedsRooms { works: WorksId, firm: FirmId, town: TownId, lacks: f32, all: f32 },

    // From `towns`
    /// Somebody has paid for an old works that stood for sale ([`crate::WorksNow::asks`]), to make homes of it. It keeps its
    /// walls and makes nothing any more; the rooms are let in the street beside it. `coin` went out of `from` into `to`, the purse of the firm that had it on the board that morning, if that has one.
    TakeWalls { works: WorksId, by: Party, from: PurseId, to: Option<PurseId>, coin: Coin },
    /// Somebody is having a market hall built in a village that sells in `town`, and so many people would
    /// have that market nearer. Merchants who would keep a stall there say so.
    MarketMeant { village: VillageId, town: TownId, people: u32 },
    TownFounded { town: TownId },
    TownGone { town: TownId, into: Option<TownId> },
    /// A tract sells somewhere else now. Everything in it that belongs to a town goes
    /// along: farms, people, stores. `fields` decides it for whole villages and for every farm that lies by itself; `towns` sends what nobody farms after
    /// the village in whose fields it lies, and says it for all the land of a town
    /// that begins or ends.
    District { tract: TractId, from: Option<TownId>, to: TownId },

    // From `trade`
    /// A merchant means to keep a stall in the market that is being got ready in a village.
    WouldDeal { village: VillageId, by: MerchantId },

    // From `knowing`
    Learnt { town: TownId, idea: IdeaId, from: Option<TownId> },
    Found { bed: BedId, by: Option<TownId> },

    // From `banks`
    /// Cannot pay, and owes more than they have. The new owner takes over what they held.
    Failed { who: Party, to: Party, pledge: Option<Pledge> },
    /// So much of what `who` owes `to` will never be paid, because `who` has failed: on a loan of the kind that
    /// `lent` says, or, where it says nothing, for goods had on trust.
    NotPaid { who: Party, to: Party, lost: Coin, lent: Option<LoanKind> },
    BankStopped { bank: BankId, savers_lose: f32 },

    // From `people`
    /// So many people came to a town, bringing a trade and what they knew.
    Came { from: Option<TownId>, to: TownId, trade: Option<TradeId>, people: u32 },

    /// A family has dug for itself where the villages of this town dig ([`crate::CommonLine`]):
    /// so many tonnes of clean ore, and the barren rock that lay in the way.
    Dug { town: TownId, bed: BedId, tonnes: f64, barren_t: f64 },

    /// So large a part of what one group holds of its town's fields goes to another: to those who
    /// come after, or to a household that takes the last of them in.
    Ground { from: GroupId, to: GroupId, share: f32 },
    /// So large a part of a group has come under another town with the land it lives on, and is this
    /// group there from now on: the same people in the same houses. Called on the evening on which
    /// they hear of their new market. Whoever keeps something by group gives them their part of it:
    /// `fields` the ground they hold, and their places on the farms, which have come along as well.
    Along { from: GroupId, to: GroupId, town: TownId, share: f32 },
    /// Families have put up so many houses for themselves on the ground they hold, with their own hands
    /// ([`crate::CabinLine`]). `towns` enters them where houses are lacking.
    Cabins { by: GroupId, town: TownId, build: BuildId, material: Option<MaterialId>, count: u32 },
    /// In so many rooms of the houses on a town's farms somebody lives. Said once a week, by all of them
    /// together; `towns` knows by it which stand empty.
    FarmsLivedIn { town: TownId, rooms: f32 },
    /// A family that lives in a town has bought houses there to live in, and has paid for them
    /// ([`crate::HouseLine`]).
    HouseBought { by: GroupId, street: StreetId, row: land::Row, count: u32 },
    /// Families with idle hands mean to clear free ground and live from it: as much as so many
    /// hours can keep. `fields` finds the place, in the country round this town.
    Claim { by: GroupId, town: TownId, hours: ByYear<f32> },

    /// Those of a group who have a small shop of their own will be in it for so many hours of each working day until they say something
    /// else, hours of somebody who knows the trade; and for less than so many pounds they would sooner do something else in an hour.
    Sits { by: GroupId, works: WorksId, hours: f32, worth: f32 },
    /// So many of the shops in a row that belonged to families of a group are theirs no more: others of the town have them now, who
    /// are named, or nobody wanted them and they are shut.
    ShopsPass { from: GroupId, to: Option<GroupId>, works: WorksId, shops: u32, why: Word },

    // From `state`
    LawChanged { law: LawId, answer: u8 },
    /// A council has laid by so much for something of its list ([`crate::TownWork`]): whoever builds draws it up afresh and
    /// begins it, if it is still worth it. The rest is lent on the rates.
    GoAhead { town: TownId, what: crate::TownWorkWhat, own: Coin },
    /// A court lets somebody buy ground against its owner's will.
    MayForce { who: Party, site: SiteId },

    // From the world
    /// A tract was cut in two or more, because its halves had become unlike. Whoever keeps
    /// something by tract gives each child its part, by area.
    Split { tract: TractId, into: Vec<TractId> },
    /// A purse or a store asked for is open.
    Opened { owner: Party, purse: PurseId, store: StoreId },
}

/// What a line between two towns would save whoever sends something by it: pounds that a tonne and a
/// traveller cost less than now when the toll is paid, and what a tonne costs now.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gains { pub towns: [TownId; 2], pub tonne: f64, pub person: f64, pub was: f64 }

/// Houses of one owner in one street, with what a year or more of rain has done to them.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HousesToMend { pub street: StreetId, pub owner: Party, pub town: TownId, pub rows: Vec<RowToMend> }

/// `work` is how many houses of the usual height, each for so many years of wear: three houses
/// that nobody has touched for five years are fifteen. When it is done those that are lived in and
/// those that stand empty are so many thousandths less far gone (`land::Houses::worn`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RowToMend { pub row: land::Row, pub work: f64, pub by: [i32; 2] }

/// What is to become of a project. The words that go with it are for people only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Halt {
    Stop,
    GoOn,
    GiveUp,
    /// A law wants it. It goes on, and nobody asks whether it is worth what it costs: whoever pays for it
    /// finds more, or it is drawn up again of what is cheaper. Said again each month for as long as the law
    /// stands; when nobody has said it for two months it is weighed like anything else.
    Must,
}

/// Something somebody has decided to have built.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub for_whom: Party,
    pub purse: PurseId,
    pub town: TownId,
    pub what: ProjectWhat,
    pub plot: Option<Plot>,
    /// What it was reckoned to cost, all of it, and what it should bring in a year when
    /// it runs. Both by the asker's own lights; the lender reads them.
    pub cost: Coin,
    pub a_year: ByYear<Coin>,
    /// What the asker puts up. The rest is to be borrowed.
    pub own: Coin,
    pub why: Said,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ProjectWhat {
    /// A plant with its walls and machines. Of a mine `deep_m` says how far down the first ore lies
    /// that it is after: its shaft has to get there before it brings up a tonne. With `rooms` it is put into rooms that are hired, and needs no walls of its own.
    Plant { build: BuildId, size: f32, recipes: Vec<RecipeId>, lode: Option<BedId>, deep_m: f32, onto: Option<WorksId>, rooms: bool },
    Homes { build: BuildId, street: Option<StreetId>, plan: StreetPlan, count: u32, storeys: u8 },
    /// Houses among the fields of a tract, for those who farm there ([`land::Tract::homes`]). They stand on
    /// ground that is theirs already.
    Farmhouse { build: BuildId, tract: TractId, count: u32, storeys: u8 },
    Way { line: Box<LinePlan>, lanes: u8, ends: [Spot; 2] },
    Public { build: BuildId, size: f32 },
    /// Drains, ditches, terraces, walls along a river.
    Ground { build: BuildId, tract: TractId, m2: i64 },
    /// Across a river, so many metres along its line as it is written.
    Dam { build: BuildId, reach: ReachId, along_m: f32, high_m: f32, main_m: f32 },
    /// Pipes or wires along a town's streets. Whoever only knows how much of it is wanted leaves the
    /// streets out, and `building` looks for them: those next to where it lies already, and first
    /// where most people live.
    Net { build: BuildId, km: f32, streets: Vec<StreetId> },
    /// A hole bored to see what is below.
    Bore { at: Spot, deep_m: f32 },
}
