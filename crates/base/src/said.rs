//! Things said by the world, kept apart from any language. A rule never writes a
//! sentence; it names one and says what goes in it. The words stand in `words/`.

use crate::amount::{Amount, Coin, Price};
use crate::calendar::Day;
use crate::geo::Spot;
use crate::ids::*;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// The key of a phrase in the words files: "works.closed.no_buyers".
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Word(pub Cow<'static, str>);

impl Word {
    pub const fn new(key: &'static str) -> Self { Self(Cow::Borrowed(key)) }
}
impl From<&'static str> for Word {
    fn from(s: &'static str) -> Self { Self::new(s) }
}
impl From<String> for Word {
    fn from(s: String) -> Self { Self(Cow::Owned(s)) }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Said {
    pub word: Word,
    pub args: Vec<Arg>,
}

impl Said {
    pub fn new(word: impl Into<Word>) -> Self { Self { word: word.into(), args: Vec::new() } }
    pub fn with(mut self, arg: Arg) -> Self { self.args.push(arg); self }
}

/// What a number is a number of. Decides how it is written and what stands behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Unit {
    /// A bare count: people, works.
    Count,
    /// Pounds.
    Pounds,
    PoundsAYear,
    /// Pounds for one measure of the good beside it.
    PoundsEach,
    PoundsATonneKm,
    /// Written as so many in a hundred.
    Share,
    ShareAYear,
    /// A number beside another: 1 is the same.
    Ratio,
    Tonnes,
    /// The good's own measure.
    OfGood,
    OfGoodAYear,
    Hours,
    /// Hours of a labourer's work that a thing costs.
    HoursOfWork,
    Metres,
    Kilometres,
    Hectares,
    SquareKm,
    PerSquareKm,
    PerHead,
    PerHectare,
    CubicMetres,
    CubicMetresASecond,
    Degrees,
    Millimetres,
    Days,
    Weeks,
    Years,
    Year,
    Kilowatts,
    /// The good's own measure, where it is known to be a weight or a volume.
    TonnesAYear,
    CubicMetresAYear,
    PoundsATonne,
    PoundsACubicMetre,
    /// A wage. In 1750 it is less than a penny, and is then written in pence.
    PoundsAnHour,
    PoundsAHead,
    PoundsAHectare,
    PoundsASquareKm,
}

impl Unit {
    /// So much of it in a year. What is no more than a count is written like any other count, and rent of land is always by the year.
    pub const fn a_year(self) -> Unit {
        match self {
            Unit::Pounds => Unit::PoundsAYear,
            Unit::Share => Unit::ShareAYear,
            Unit::OfGood => Unit::OfGoodAYear,
            Unit::Tonnes => Unit::TonnesAYear,
            Unit::CubicMetres => Unit::CubicMetresAYear,
            other => other,
        }
    }
}

/// What goes into a phrase. Things are named by id, so that the reader's language
/// and a thing's present name are found when it is read, and it can be clicked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Arg {
    Good(GoodId),
    Recipe(RecipeId),
    Build(BuildId),
    Trade(TradeId),
    Want(WantId),
    Idea(IdeaId),
    Law(LawId),
    Ore(OreId),
    WayKind(WayKindId),
    Ware(WareId),
    Town(TownId),
    Village(VillageId),
    Tract(TractId),
    Site(SiteId),
    Bed(BedId),
    Heap(HeapId),
    Link(LinkId),
    Group(GroupId),
    Works(WorksId),
    Firm(FirmId),
    Bank(BankId),
    Project(ProjectId),
    Coin(Coin),
    Price(Price),
    Amount(GoodId, Amount),
    Number(f64, Unit),
    Day(Day),
    Year(i32),
    Spot(Spot),
    Phrase(Word),
    /// A name somebody was given: a founder, a hill.
    Name(String),
}
