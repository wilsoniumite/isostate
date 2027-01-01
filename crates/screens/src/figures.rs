//! Figures from the record, by the names of their measures, and how a tooltip remembers
//! which of them it shows.
//!
//! The record keeps its months packed. A line is read once and held until the months have
//! moved on, so that a page that is drawn sixty times a second asks for it once.

use base::*;
use record::{At, Figure, MeasureId, Record};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;
use ui::TipFigure;

pub(crate) type Points = Vec<(Day, Option<f32>)>;

// What the pages ask the record for, by the names in `record::measures`. Whatever passes is
// told by the year there, and so it is on every page.
pub(crate) const PRICE: &[&str] = &["price"];
pub(crate) const COST: &[&str] = &["cost"];
pub(crate) const MADE: &[&str] = &["made"];
pub(crate) const USED: &[&str] = &["used"];
pub(crate) const DEMAND: &[&str] = &["demand"];
pub(crate) const BALANCE: &[&str] = &["balance"];
/// The share of what was wanted that was not to be had.
pub(crate) const WANT: &[&str] = &["want"];
/// Weeks of use in store.
pub(crate) const STORES: &[&str] = &["stores"];
pub(crate) const PEOPLE: &[&str] = &["people"];
/// Those on the land of a town with those in it.
pub(crate) const ALL_PEOPLE: &[&str] = &["all_people"];
pub(crate) const WAGE: &[&str] = &["wage"];
pub(crate) const REAL_WAGE: &[&str] = &["real_wage"];
pub(crate) const RENT: &[&str] = &["rent"];
pub(crate) const TOWN_RENT: &[&str] = &["town_rent"];
pub(crate) const OUTPUT: &[&str] = &["output"];
pub(crate) const INCOME: &[&str] = &["income"];
pub(crate) const HUNGRY: &[&str] = &["hungry"];
pub(crate) const SCHOOLED: &[&str] = &["schooled"];
pub(crate) const LIVES_TO: &[&str] = &["lives_to"];
pub(crate) const BIRTHS: &[&str] = &["births"];
pub(crate) const DEATHS: &[&str] = &["deaths"];
pub(crate) const BORN_TO: &[&str] = &["born_to"];
pub(crate) const WED_AT: &[&str] = &["wed_at"];
pub(crate) const TRAFFIC: &[&str] = &["traffic"];
pub(crate) const FULL: &[&str] = &["full"];
pub(crate) const EARNS: &[&str] = &["earns"];
pub(crate) const BUSY: &[&str] = &["busy"];
pub(crate) const HANDS: &[&str] = &["hands"];
pub(crate) const LENT: &[&str] = &["lent"];
pub(crate) const DEPOSITS: &[&str] = &["deposits"];
pub(crate) const SAVINGS_RATE: &[&str] = &["savings_rate"];
pub(crate) const HARVEST: &[&str] = &["harvest"];
pub(crate) const FIELD_SIZE: &[&str] = &["field_size"];
pub(crate) const OWN_GROUND: &[&str] = &["own_ground"];
pub(crate) const SOIL: &[&str] = &["soil"];
pub(crate) const TOWNS_THAT_KNOW: &[&str] = &["towns_that_know"];
pub(crate) const IDEA_COULD: &[&str] = &["idea_could"];
pub(crate) const IDEA_DOES: &[&str] = &["idea_does"];
pub(crate) const TREASURY: &[&str] = &["treasury"];
pub(crate) const TAXES: &[&str] = &["taxes"];
pub(crate) const STATE_SPENDS: &[&str] = &["state_spends"];

/// Is this measure one that is taken at such places?
fn suits(id: MeasureId, at: At) -> bool {
    use record::Over;
    let over = id.measure().over;
    matches!(
        (at, over),
        (At::Region, Over::Region)
            | (At::Town(_), Over::Towns)
            | (At::Tract(_), Over::Tracts)
            | (At::Link(_), Over::Links)
            | (At::Works(_), Over::Works)
            | (At::Group(_), Over::Groups)
            | (At::Bank(_), Over::Banks)
            | (At::Bed(_), Over::Beds)
            | (At::Ware(_), Over::Wares | Over::TownWares)
            | (At::TownWare(..), Over::TownWares)
            | (At::TownIdea(..), Over::TownIdeas)
            | (At::Idea(_), Over::TownIdeas)
            | (At::Between(..), Over::Pairs)
            | (At::Living(..), Over::Livings)
            | (At::GroupWant(..), Over::GroupWants)
            // The sum or the mean of all places stands for the region.
            | (At::Region, Over::Towns | Over::Tracts | Over::Links | Over::Works | Over::Groups | Over::Banks)
    )
}

pub(crate) fn figure(names: &[&str], at: At) -> Option<Figure> {
    names.iter().filter_map(|n| MeasureId::of(n)).find(|m| suits(*m, at)).map(|measure| Figure { measure, at })
}

/// A figure as four numbers, which `ui` hands back unread.
pub(crate) fn pack(f: Figure) -> TipFigure {
    let (kind, a, b, c) = match f.at {
        At::Region => (0, 0, 0, 0),
        At::Town(t) => (1, t.0, 0, 0),
        At::Tract(t) => (2, t.0, 0, 0),
        At::Link(l) => (3, l.0, 0, 0),
        At::Works(w) => (4, w.0, 0, 0),
        At::Group(g) => (5, g.0, 0, 0),
        At::Bank(b) => (6, b.0, 0, 0),
        At::Bed(b) => (7, b.0, 0, 0),
        At::Ware(w) => (8, w.0, 0, 0),
        At::TownWare(t, w) => (9, t.0, w.0, 0),
        At::TownIdea(t, i) => (10, t.0, i.0, 0),
        At::Idea(i) => (11, i.0, 0, 0),
        At::Between(a, b, w) => (12, a.0, b.0, w.0),
        At::Living(t, n) => (13, t.0, u32::from(n), 0),
        At::GroupWant(g, w) => (14, g.0, w.0, 0),
    };
    TipFigure([u32::from(f.measure.0) | (kind << 16), a, b, c])
}

pub(crate) fn unpack(t: TipFigure) -> Option<Figure> {
    let [head, a, b, c] = t.0;
    let at = match head >> 16 {
        0 => At::Region,
        1 => At::Town(TownId(a)),
        2 => At::Tract(TractId(a)),
        3 => At::Link(LinkId(a)),
        4 => At::Works(WorksId(a)),
        5 => At::Group(GroupId(a)),
        6 => At::Bank(BankId(a)),
        7 => At::Bed(BedId(a)),
        8 => At::Ware(WareId(a)),
        9 => At::TownWare(TownId(a), WareId(b)),
        10 => At::TownIdea(TownId(a), IdeaId(b)),
        11 => At::Idea(IdeaId(a)),
        12 => At::Between(TownId(a), TownId(b), WareId(c)),
        13 => At::Living(TownId(a), b as u8),
        14 => At::GroupWant(GroupId(a), WantId(b)),
        _ => return None,
    };
    let measure = MeasureId((head & 0xffff) as u16);
    ((measure.0 as usize) < record::measures().len()).then_some(Figure { measure, at })
}

/// A figure year by year ([`Record::yearly`]).
pub(crate) type Years = Vec<(i32, Option<f32>)>;

/// What was read from the record of one history or another.
#[derive(Default)]
pub(crate) struct Lines {
    /// By history and figure: the last month it went to, when it was read, and the line.
    read: RefCell<BTreeMap<(u32, Figure), (Option<Day>, f64, Arc<Points>)>>,
    /// The same as they are drawn, by how many years of them.
    drawn: RefCell<BTreeMap<(u32, Figure, Option<i32>), (Option<Day>, f64, Arc<Points>)>>,
    /// And by whole years from end to end.
    yearly: RefCell<BTreeMap<(u32, Figure), (Option<Day>, f64, Arc<Years>)>>,
    values: RefCell<BTreeMap<(u32, Figure, Day), Option<f32>>>,
}

/// While the years run, a line is read again no more often than this.
const READ_AGAIN_S: f64 = 0.8;

impl Lines {
    pub fn line(&self, history: u32, record: &Record, figure: Figure, clock: f64) -> Arc<Points> {
        let last = record.last();
        if let Some((to, at, line)) = self.read.borrow().get(&(history, figure))
            && (*to == last || clock - at < READ_AGAIN_S)
        {
            return line.clone();
        }
        let line = Arc::new(record.line(figure));
        let mut read = self.read.borrow_mut();
        if read.len() > 600 { read.clear(); }
        read.insert((history, figure), (last, clock, line.clone()));
        line
    }
    /// A line of so many years up to the last month, or of all of them, with one kind of point from end to end ([`Record::drawn`]).
    pub fn drawn(&self, history: u32, record: &Record, figure: Figure, years: Option<i32>, clock: f64) -> Arc<Points> {
        let last = record.last();
        if let Some((to, at, line)) = self.drawn.borrow().get(&(history, figure, years))
            && (*to == last || clock - at < READ_AGAIN_S)
        {
            return line.clone();
        }
        let from = years.zip(last).map(|(y, to)| to - y * calendar::DAYS_IN_YEAR);
        let line = Arc::new(record.drawn(&[figure], from));
        let mut drawn = self.drawn.borrow_mut();
        if drawn.len() > 600 { drawn.clear(); }
        drawn.insert((history, figure, years), (last, clock, line.clone()));
        line
    }
    /// The same by whole years alone. Of a best year or a worst one is asked here: in the line the months of the last ten stand beside years, and one month may lie far above its own year.
    pub fn yearly(&self, history: u32, record: &Record, figure: Figure, clock: f64) -> Arc<Years> {
        let last = record.last();
        if let Some((to, at, years)) = self.yearly.borrow().get(&(history, figure))
            && (*to == last || clock - at < READ_AGAIN_S)
        {
            return years.clone();
        }
        let years = Arc::new(record.yearly(figure));
        let mut yearly = self.yearly.borrow_mut();
        if yearly.len() > 600 { yearly.clear(); }
        yearly.insert((history, figure), (last, clock, years.clone()));
        years
    }
    /// What a figure was in the month a day lies in: the month whose figures cards and maps show on
    /// that day as well.
    pub fn value(&self, history: u32, record: &Record, figure: Figure, day: Day) -> Option<f32> {
        // Its last day: every day of it asks for the same page. Of the month that is not over it is the last that is written down,
        // or what was read in its first week would stand until the next month.
        let end = Day::of_month_count(day.month_count() + 1) - 1;
        let day = record.last().map_or(end, |last| end.min(last));
        if let Some(v) = self.values.borrow().get(&(history, figure, day)) { return *v; }
        let v = record.value(figure, day);
        let mut values = self.values.borrow_mut();
        if values.len() > 20_000 { values.clear(); }
        values.insert((history, figure, day), v);
        v
    }
    /// The past has become another: an edit was taken back, or somebody lives on from an
    /// earlier year.
    pub fn forget(&self) {
        self.read.borrow_mut().clear();
        self.drawn.borrow_mut().clear();
        self.yearly.borrow_mut().clear();
        self.values.borrow_mut().clear();
    }
}
