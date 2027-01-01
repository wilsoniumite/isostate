//! Every figure that is remembered, in one list. One more figure to keep, to map and to
//! graph is one more line in it.
//!
//! The lines themselves stand in `list/`, by what they tell of. Four things hold for all
//! of them:
//!
//! * **Whatever passes is told by the year,** also in a page of a single month: tonnes
//!   made, births, coin earned. So a line does not jump where the months of the last ten
//!   years take over from the years before them, and one sees the seasons in it.
//! * **Everything can be asked of a larger place.** A tract, a works, a household group or
//!   a bank also adds up to its town, and every place to the region ([`At::Region`],
//!   [`At::Ware`], [`At::Idea`], [`WHOLE`]), by the rule in [`Measure::places`].
//! * **Nothing and nought are two things.** Where a town has no price for coal there is a
//!   gap. Where it makes no coal it makes nought ([`Empty`]).
//! * A figure that is made of two others (what is made less what is used) is not kept but
//!   worked out from them when it is asked for ([`Two`]).

use crate::Sight;
use base::*;
use facts::{Catalogue, Measure as Counted, Ware};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MeasureId(pub u16);

/// Where a figure is, and of what. Region totals are `At::Region` and `At::Ware`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum At {
    Region,
    Town(TownId),
    Tract(TractId),
    Link(LinkId),
    Works(WorksId),
    Group(GroupId),
    Bank(BankId),
    Bed(BedId),
    /// A ware in the whole region, or in one town.
    Ware(WareId),
    TownWare(TownId, WareId),
    TownIdea(TownId, IdeaId),
    Idea(IdeaId),
    /// Who sends how much of a ware to whom.
    Between(TownId, TownId, WareId),
    /// People of a town by what they live on.
    Living(TownId, u8),
    /// A want of a group.
    GroupWant(GroupId, WantId),
}

/// Stands for all towns together where a place has to name one: `At::Living(WHOLE, 0)` are
/// the people of the region who live off the land.
pub const WHOLE: TownId = TownId(u32::MAX);
/// Stands for all wares together, or for none in particular, between two towns: all that
/// is traded between them, and the people who move.
pub const ALL: WareId = WareId(u32::MAX);

/// The kind of place a measure is taken over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Over { Region, Towns, Tracts, Links, Works, Groups, Banks, Beds, Wares, TownWares, TownIdeas, Pairs, Livings, GroupWants }

/// How months make a year, and places a region. `WeighedBy` names another measure over the
/// same kind of place. Over places, `Last` means that they do not add up to anything: the
/// owner of a field, the year an idea was learnt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sum { Add, Mean, Last, WeighedBy(&'static str) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scale { Even, Ratio, /** Two sides of a middle, such as growth. */ Sides }

/// What it means that a place says nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    /// Nobody knows, or there is no such thing there: a gap in the line.
    Gap,
    /// None. A line reads nought for as long as the place exists; maps and ranges leave it
    /// out all the same.
    Nought,
}

/// How finely a figure is kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grain {
    /// As it is: for people and coin, where a screen shows every one of them.
    Fine,
    /// Right to a thousandth part, and small whole numbers exactly.
    Ratio,
    /// In steps of this size from nought, 254 of them. For shares.
    Steps(f32),
    /// A whole number up to 65,000: a kind, a town.
    Whole,
}

/// A figure worked out from two others: at the same place, or the second at the town of the
/// place if it is known for towns alone, such as what is used beside how many live there.
#[derive(Clone, Copy)]
pub struct Two {
    pub a: &'static str,
    pub b: &'static str,
    pub with: fn(Option<f32>, Option<f32>) -> Option<f32>,
}

/// Hands over a figure for each place that has one: as it stands on that day, or what passes, and that by the year. What the board tells by the
/// week or the month does not get in here before somebody has turned it, and the unit that is shown follows from which of the two it is.
#[derive(Clone, Copy)]
pub enum Read {
    Stands(fn(&Sight, &mut dyn FnMut(At, f32))),
    Passes(fn(&Sight, &mut dyn FnMut(At, ByYear<f32>))),
}

#[derive(Clone, Copy)]
pub struct Measure {
    /// "price", "made", "wage", "rent". Its words stand under `measure.` in the words files.
    pub key: &'static str,
    pub unit: Unit,
    pub over: Over,
    pub scale: Scale,
    pub months: Sum,
    pub places: Sum,
    read: Read,
    pub grain: Grain,
    pub empty: Empty,
    pub two: Option<Two>,
}

impl Measure {
    /// Something that is so on the day.
    pub(crate) const fn new(key: &'static str, unit: Unit, over: Over, scale: Scale, months: Sum, places: Sum, read: fn(&Sight, &mut dyn FnMut(At, f32))) -> Measure {
        Measure { key, unit, over, scale, months, places, read: Read::Stands(read), grain: Grain::Ratio, empty: Empty::Gap, two: None }
    }
    /// Something that passes: so many pounds, tonnes or people a year.
    pub(crate) const fn passes(key: &'static str, unit: Unit, over: Over, scale: Scale, months: Sum, places: Sum, read: fn(&Sight, &mut dyn FnMut(At, ByYear<f32>))) -> Measure {
        Measure { key, unit: unit.a_year(), over, scale, months, places, read: Read::Passes(read), grain: Grain::Ratio, empty: Empty::Gap, two: None }
    }
    /// Reads it from a sight, once for every place that has it.
    pub fn read(&self, s: &Sight, put: &mut dyn FnMut(At, f32)) {
        match self.read { Read::Stands(read) => read(s, put), Read::Passes(read) => read(s, &mut |at, v| put(at, v.0)) }
    }
    pub(crate) const fn grain(mut self, grain: Grain) -> Measure { self.grain = grain; self }
    pub(crate) const fn nought(mut self) -> Measure { self.empty = Empty::Nought; self }
    pub(crate) const fn two(mut self, a: &'static str, b: &'static str, with: fn(Option<f32>, Option<f32>) -> Option<f32>) -> Measure {
        self.two = Some(Two { a, b, with });
        self
    }
    /// Its name in the words files. The sentence is under `tip.` and the same.
    pub fn word(&self) -> Word { Word::from(format!("measure.{}", self.key)) }
    /// Does it show a kind of thing and not an amount?
    pub fn is_kind(&self) -> bool { matches!(self.key, "land_use" | "owner" | "market" | "taught_by") }
}

/// The list. A [`MeasureId`] is a place in it.
pub fn measures() -> &'static [Measure] {
    static ALL_OF_THEM: OnceLock<Vec<Measure>> = OnceLock::new();
    ALL_OF_THEM.get_or_init(|| crate::list::PARTS.concat())
}

/// Other names that somebody may look for a figure by.
const ALSO_CALLED: &[(&str, &str)] = &[
    ("cost_to_make", "cost"),
    ("deposits_loans", "bank_moves"),
    ("idea_year", "learnt"),
    ("idle", "without_work_share"),
    ("known", "skill"),
    ("known_in", "towns_that_know"),
    ("looking", "without_work"),
    ("ore_years", "years_left"),
    ("stored_weeks", "stores"),
    ("works_earns", "earns"),
    ("works_size", "hands"),
    ("works_value", "works_makes"),
];

impl MeasureId {
    pub fn of(key: &str) -> Option<MeasureId> {
        static NAMES: OnceLock<Vec<(&'static str, MeasureId)>> = OnceLock::new();
        let names = NAMES.get_or_init(|| {
            let mut names: Vec<_> = measures().iter().enumerate().map(|(i, m)| (m.key, MeasureId(i as u16))).collect();
            let also: Vec<_> = ALSO_CALLED.iter().filter_map(|(other, key)| names.iter().find(|n| n.0 == *key).map(|n| (*other, n.1))).collect();
            names.extend(also);
            names.sort_unstable();
            names
        });
        names.binary_search_by(|n| n.0.cmp(key)).ok().map(|i| names[i].1)
    }
    pub fn measure(self) -> &'static Measure { &measures()[self.0 as usize] }
    /// The unit of a figure at a place. A price is one thing for coal, another for a room
    /// and a third for a loan.
    pub fn unit_at(self, at: At, all: &Catalogue) -> Unit {
        let m = self.measure();
        let (At::Ware(w) | At::TownWare(_, w)) = at else { return m.unit };
        match (m.unit, all.wares.get(w)) {
            // By the good's own measure, so that every screen says tonnes where it means them.
            (unit @ (Unit::OfGood | Unit::OfGoodAYear | Unit::PoundsEach), Some(Ware::Good(g))) if all.goods.get(*g).is_some_and(facts::Good::by_the_thousand) => match unit {
                Unit::OfGood => Unit::ThousandCubicMetres,
                Unit::OfGoodAYear => Unit::ThousandCubicMetresAYear,
                _ => Unit::PoundsAThousandCubicMetres,
            },
            (unit @ (Unit::OfGood | Unit::OfGoodAYear | Unit::PoundsEach), Some(Ware::Good(g))) => match (unit, all.goods.get(*g).map(|g| g.measure)) {
                (Unit::OfGood, Some(Counted::Tonne)) => Unit::Tonnes,
                (Unit::OfGood, Some(Counted::CubicMetre)) => Unit::CubicMetres,
                (Unit::OfGood, Some(Counted::Piece)) => Unit::Count,
                (Unit::OfGoodAYear, Some(Counted::Tonne)) => Unit::TonnesAYear,
                (Unit::OfGoodAYear, Some(Counted::CubicMetre)) => Unit::CubicMetresAYear,
                (Unit::PoundsEach, Some(Counted::Tonne)) => Unit::PoundsATonne,
                (Unit::PoundsEach, Some(Counted::CubicMetre)) => Unit::PoundsACubicMetre,
                (Unit::PoundsEach, Some(Counted::Hour)) => Unit::PoundsAnHour,
                _ => unit,
            },
            (Unit::PoundsEach, Some(Ware::Hours(_))) => Unit::PoundsAnHour,
            (Unit::PoundsEach, Some(Ware::Loan(_))) => Unit::ShareAYear,
            (Unit::PoundsEach, Some(Ware::Ground(_))) => Unit::PoundsAYear,
            (Unit::OfGood | Unit::OfGoodAYear, Some(Ware::Hours(_))) => Unit::Hours,
            (Unit::OfGood | Unit::OfGoodAYear, Some(Ware::Room(_))) => Unit::Count,
            (Unit::OfGood | Unit::OfGoodAYear, Some(Ware::Loan(_))) => Unit::Pounds,
            _ => m.unit,
        }
    }
}

// ---------------------------------------------------------------- kinds as numbers

/// What `land_use` says, read back.
pub fn use_of(figure: f32) -> Option<land::Use> {
    use land::Use::*;
    let all = [Wild, Idle, Plough, Meadow, Pasture, Orchard, Wood, Planted, Common, Town, Site, Way, Water];
    all.into_iter().find(|u| *u as u32 == figure as u32)
}

/// How far apart the kinds of owner stand in the figure `owner`. Every number below it can
/// be told apart in an `f32` for all twelve kinds of party.
const A_KIND: u32 = 1 << 20;

pub(crate) fn number_of(who: Party) -> f32 {
    let (kind, id) = match who {
        Party::Nobody => (0, 0),
        Party::Group(g) => (1, g.0),
        Party::Farms(t) => (2, t.0),
        Party::Works(w) => (3, w.0),
        Party::Firm(f) => (4, f.0),
        Party::Merchant(m) => (5, m.0),
        Party::Bank(b) => (6, b.0),
        Party::Council(t) => (7, t.0),
        Party::State => (8, 0),
        Party::Project(p) => (9, p.0),
        Party::Hand => (10, 0),
    };
    (kind * A_KIND + id.min(A_KIND - 1)) as f32
}

/// Whose it is, from what `owner` says.
pub fn owner_of(figure: f32) -> Party {
    let n = figure as u32;
    let id = n % A_KIND;
    match n / A_KIND {
        1 => Party::Group(GroupId(id)),
        2 => Party::Farms(TownId(id)),
        3 => Party::Works(WorksId(id)),
        4 => Party::Firm(FirmId(id)),
        5 => Party::Merchant(MerchantId(id)),
        6 => Party::Bank(BankId(id)),
        7 => Party::Council(TownId(id)),
        8 => Party::State,
        9 => Party::Project(ProjectId(id)),
        10 => Party::Hand,
        _ => Party::Nobody,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two figures under one name, and a page shows whichever of them the search comes upon.
    #[test]
    fn a_name_is_one_figure() {
        for (n, m) in measures().iter().enumerate() { assert_eq!(MeasureId::of(m.key), Some(MeasureId(n as u16)), "{}", m.key); }
        for (other, key) in ALSO_CALLED { assert_eq!(MeasureId::of(other), MeasureId::of(key), "{other}"); }
    }
}
