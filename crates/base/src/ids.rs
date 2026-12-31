//! Names for things. An id is a place in a [`crate::Table`], given once and never
//! used again, so a works that closed in 1812 can still be asked about in 2050. The one
//! exception is a [`DealId`]: some time after a promise has ended its place goes to another,
//! so whoever keeps one for long has to look whether it is still the promise they meant.

use serde::{Deserialize, Serialize};

pub trait Id: Copy + Ord + Send + Sync + 'static {
    /// What a table of such rows says of itself while it is written ([`crate::leaves::names`]).
    const ROWS: &'static str;
    fn new(index: usize) -> Self;
    fn index(self) -> usize;
}

// Kept as the bare number, and it says its name while it is written: by that [`crate::leaves::names`] finds everybody whom a list holds. Not `transparent`, which would keep the name back.
macro_rules! ids {
    ($($(#[$m:meta])* $name:ident),* $(,)?) => { $(
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub struct $name(pub u32);
        impl Id for $name {
            const ROWS: &'static str = concat!("rows by ", stringify!($name));
            #[inline] fn new(index: usize) -> Self { Self(index as u32) }
            #[inline] fn index(self) -> usize { self.0 as usize }
        }
    )* };
}

ids! {
    // What the catalogue holds. Given when physics and planet are worked out.
    /// Something that changes hands.
    GoodId,
    /// One way to make one thing.
    RecipeId,
    /// Something built where it stands: a house, a furnace, a metre of viaduct.
    BuildId,
    /// A stuff with properties: oak, brick, wrought iron.
    MaterialId,
    /// A kind of work that has a wage of its own.
    TradeId,
    /// Something a household wants: warmth, light, company.
    WantId,
    IdeaId,
    LawId,
    CropId,
    HerdId,
    PlantId,
    AnimalId,
    /// A kind of rock.
    RockId,
    /// A mineral that is dug: magnetite, hematite, black coal.
    OreId,
    /// What things are made of, for counting: wood, iron, glass, brick.
    StuffId,
    /// A kind of way: path, dirt road, railway.
    WayKindId,
    /// Anything a market can trade: goods, hours of a trade, rooms, ground, loans.
    WareId,

    // What a region holds.
    TownId,
    /// A place on a town's land where people live together. It trades at the town's prices.
    VillageId,
    /// A piece of land cut along streams, ridges and changes of soil.
    TractId,
    /// Ground with walls, rails or a hole on it: one owner, one outline.
    SiteId,
    StreetId,
    /// A body of ore in the ground.
    BedId,
    /// What was left by people: a ruin, a tip, the bank of a mine.
    HeapId,
    /// A stretch of river between two meetings.
    ReachId,
    LakeId,
    NodeId,
    LinkId,

    // Who acts.
    GroupId,
    WorksId,
    FirmId,
    MerchantId,
    BankId,
    ProjectId,

    // The books.
    PurseId,
    StoreId,
    DealId,
}

/// Whoever can hold ground, coin, goods or a promise. Everybody who acts is one of these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Party {
    /// Nobody: wild land, a thing just made or used up.
    #[default]
    Nobody,
    Group(GroupId),
    /// All the farms that sell in a town: one purse and one set of barns, as small shops
    /// are counted together. What is left over goes to the groups that own them. It
    /// outlives every generation of farmers.
    Farms(TownId),
    Works(WorksId),
    Firm(FirmId),
    Merchant(MerchantId),
    Bank(BankId),
    /// The council of a town.
    Council(TownId),
    /// The government of the region.
    State,
    /// Something being built has its own purse and yard until it is finished.
    Project(ProjectId),
    /// The player. What a player makes from nothing is entered against this name.
    Hand,
}

/// Whoever or whatever can come to an end while its number goes on standing in somebody's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Name {
    Party(Party),
    Town(TownId),
    Village(VillageId),
    /// Cut in two it is no more, and its pieces are.
    Tract(TractId),
    Site(SiteId),
    Street(StreetId),
    Link(LinkId),
}

impl Name {
    /// By what the id says of itself while it is written, and the kind of party that stands round it, if one does.
    pub(crate) fn of(id: &str, party: Option<&str>, n: u32) -> Option<Name> {
        Some(match id {
            "TownId" => match party {
                Some("Farms") => Name::Party(Party::Farms(TownId(n))),
                Some(_) => Name::Party(Party::Council(TownId(n))),
                None => Name::Town(TownId(n)),
            },
            "GroupId" => Name::Party(Party::Group(GroupId(n))),
            "WorksId" => Name::Party(Party::Works(WorksId(n))),
            "FirmId" => Name::Party(Party::Firm(FirmId(n))),
            "MerchantId" => Name::Party(Party::Merchant(MerchantId(n))),
            "BankId" => Name::Party(Party::Bank(BankId(n))),
            "ProjectId" => Name::Party(Party::Project(ProjectId(n))),
            "VillageId" => Name::Village(VillageId(n)),
            "TractId" => Name::Tract(TractId(n)),
            "SiteId" => Name::Site(SiteId(n)),
            "StreetId" => Name::Street(StreetId(n)),
            "LinkId" => Name::Link(LinkId(n)),
            _ => return None,
        })
    }
}
