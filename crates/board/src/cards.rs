//! What can be pointed at, and what it says for itself.

use base::*;
use serde::{Deserialize, Serialize};

/// Anything a player can choose, ask about, or find by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Thing {
    Region,
    Town(TownId), Village(VillageId), Tract(TractId), Site(SiteId), Street(StreetId), Link(LinkId), Bed(BedId), Reach(ReachId), Lake(LakeId),
    Works(WorksId), Firm(FirmId), Group(GroupId), Bank(BankId), Project(ProjectId),
    Good(GoodId), Recipe(RecipeId), Idea(IdeaId), Law(LawId), Trade(TradeId), Want(WantId), WayKind(WayKindId),
    Plant(PlantId), Animal(AnimalId),
    /// What people left lying: a town's rubbish, the tip of a works, the bank of a mine, a ruin.
    Heap(HeapId),
    /// The government: whoever borrows, buys or taxes in its name.
    State,
}

impl Thing {
    /// The name that the land itself gave it: of a river, a lake, the region, and for a tract that of the
    /// summit or headland that stands on it, or else of the hills, the wood or the island it lies in.
    pub fn name_in(self, land: &land::Land) -> Option<&str> {
        let names = land.names();
        let lie = match self {
            Thing::Region => return Some(&names.region),
            Thing::Reach(r) => names.river(r),
            Thing::Lake(l) => names.lake(l),
            Thing::Tract(t) => names.point(land, t).or(names.country(land, t)).or(names.island(land, t)),
            _ => None,
        };
        lie.map(|l| l.name.as_str())
    }
}

/// One thing told by the part it belongs to. Terms and numbers only; sentences are in
/// the tooltips behind the terms.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub of: Thing,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Block {
    Heading(Word),
    /// A term, its value and what the value is made of.
    Fact(Fact),
    /// Parts of one whole, as a bar.
    Shares { term: Word, parts: Vec<(Said, f64)> },
    /// A sum shown as a sum: price, less this, less that, leaves so much. A second
    /// column holds the next best place.
    Sum { term: Word, lines: Vec<(Word, f64)>, beside: Option<(Said, Vec<f64>)>, unit: Unit },
    Links { term: Word, to: Vec<(Thing, Option<Said>)> },
    /// The happenings that name it, newest first.
    Story,
    /// Figures that stand beside one another and are no parts of a whole: a bar for each, full at 1.
    Bars { term: Word, parts: Vec<(Said, f64)> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fact {
    pub term: Word,
    pub value: Value,
    /// What the value is made of, or stands beside: counted in the unit of the value, and bare where that is no number.
    pub parts: Vec<(Word, f64)>,
    /// How it has moved can be read from the record under this name.
    pub measure: Option<Word>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Value { Number(f64, Unit), Said(Said), Thing(Thing), Unknown }
impl Value {
    /// So much of something, or so much of it a year if that is what it is ([`Counted`]).
    pub fn number(n: impl Counted, of: Unit) -> Value { let (n, unit) = n.counted(of); Value::Number(n, unit) }
}
