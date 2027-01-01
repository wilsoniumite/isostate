//! The graphs, as a list of what to show.
//!
//! A graph is a line in [`graphs`]: its name, its kind, and the measures it is made of.
//! [`plot`] fetches the figures and hands back lines, bars, dots or streams with their
//! names, ready for any drawer. What a graph is *about* (a town, a good, a works) comes in
//! with the figures it is asked for: `Figure::of("price", At::TownWare(town, ware))` names
//! a town and a good.

mod at_once;
mod making;
mod over_time;
mod rings;

pub use making::grown;

use base::*;
use board::Thing;
use record::{At, Figure, Record, Sight, WHOLE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphKind { Line, Lines, FromOneStart, Ranking, SharesOverTime, Parts, Spread, FlowWidths, Ages, OutwardFromTown, Dots }

/// What has to be chosen before a graph can be drawn. The region is always enough where a
/// town may be named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About { Figures, Region, RegionOrTown, Town, Good, Works, Land }

pub struct GraphSpec {
    pub key: &'static str,
    pub kind: GraphKind,
    pub measures: &'static [&'static str],
    pub about: About,
    /// Amounts begin at nought; a price or a wage need not.
    pub from_nought: bool,
    /// Is it drawn by ratio unless the player says otherwise, as long growth is?
    pub by_ratio: bool,
}

impl GraphSpec {
    /// "graph.ages": what it is called.
    pub fn name(&self) -> Word { Word::from(format!("graph.{}", self.key)) }
    /// "graph.ages.asks": the question it answers.
    pub fn question(&self) -> Word { Word::from(format!("graph.{}.asks", self.key)) }
}

const fn graph(key: &'static str, kind: GraphKind, about: About, measures: &'static [&'static str]) -> GraphSpec {
    GraphSpec { key, kind, measures, about, from_nought: true, by_ratio: false }
}
const fn free(g: GraphSpec) -> GraphSpec { GraphSpec { from_nought: false, ..g } }
const fn by_ratio(g: GraphSpec) -> GraphSpec { GraphSpec { from_nought: false, by_ratio: true, ..g } }

use About as A;
use GraphKind as K;

static GRAPHS: &[GraphSpec] = &[
    // Whatever figures are asked for, over time.
    free(graph("line", K::Line, A::Figures, &[])),
    free(graph("lines", K::Lines, A::Figures, &[])),
    by_ratio(graph("prices_from_one", K::FromOneStart, A::Figures, &["price"])),
    // What got cheaper whatever a pound was worth: hours of work in a thing.
    by_ratio(graph("hours_from_one", K::FromOneStart, A::Figures, &["hours_in"])),
    // Rankings: now, and at the beginning of the time shown.
    graph("largest_goods", K::Ranking, A::RegionOrTown, &["made_value"]),
    graph("most_used", K::Ranking, A::RegionOrTown, &["used_value"]),
    graph("most_wanted", K::Ranking, A::RegionOrTown, &["want"]),
    graph("largest_towns", K::Ranking, A::Region, &["people"]),
    graph("best_paid_towns", K::Ranking, A::Region, &["real_wage"]),
    graph("largest_firms", K::Ranking, A::Region, &["works_makes"]),
    // Shares of a whole over time.
    graph("work", K::SharesOverTime, A::RegionOrTown, &["living_people"]),
    graph("trades", K::SharesOverTime, A::RegionOrTown, &["workers"]),
    graph("spending", K::SharesOverTime, A::Region, &["bought_by_people"]),
    graph("fuels", K::SharesOverTime, A::RegionOrTown, &["used"]),
    graph("wheels", K::SharesOverTime, A::RegionOrTown, &["power_hands", "power_horses", "power_water", "power_wind", "power_steam", "power_engine", "power_wire"]),
    graph("ways", K::SharesOverTime, A::Region, &["carried_road", "carried_canal", "carried_river", "carried_sea", "carried_rail"]),
    graph("land", K::SharesOverTime, A::RegionOrTown, &["fields", "grass", "woods", "built", "wild_land"]),
    graph("income_from", K::SharesOverTime, A::RegionOrTown, &["income_wages", "income_business", "income_rent", "income_shares", "income_relief", "income_dividend"]),
    graph("days_of_a_year", K::SharesOverTime, A::RegionOrTown, &["worked_days", "holy_days", "mondays_off", "saturdays_off", "holidays_off"]),
    graph("buyers", K::SharesOverTime, A::Good, &["bought_by_people", "bought_by_works", "bought_by_builders", "bought_by_merchants", "bought_by_public"]),
    // A price and what it is made of.
    graph("price_parts", K::Parts, A::Good, &["cost_goods", "cost_fuel", "cost_wages", "cost_ground", "cost_wear", "cost_waiting", "cost_carriage"]),
    graph("rent_parts", K::Parts, A::Land, &[]),
    graph("works_parts", K::Parts, A::Works, &[]),
    // How unequal.
    graph("incomes", K::Spread, A::RegionOrTown, &["income", "group_people"]),
    graph("works_sizes", K::Spread, A::RegionOrTown, &["hands"]),
    graph("price_in_towns", K::Spread, A::Good, &["price"]),
    // What goes in and what comes out.
    graph("making_of_town", K::FlowWidths, A::Town, &[]),
    graph("making_of_region", K::FlowWidths, A::Region, &[]),
    graph("ages", K::Ages, A::RegionOrTown, &[]),
    // The picture in von Thünen's book.
    graph("outward", K::OutwardFromTown, A::Town, &["rent"]),
    // A dot for each town, as large as the town.
    free(graph("size_and_wage", K::Dots, A::Region, &["people", "real_wage"])),
    free(graph("size_and_rent", K::Dots, A::Region, &["people", "town_rent"])),
    free(graph("size_and_output", K::Dots, A::Region, &["people", "output_head"])),
    free(graph("size_and_ideas", K::Dots, A::Region, &["people", "ideas_known"])),
    free(graph("power_and_wage", K::Dots, A::Region, &["power", "real_wage"])),
    free(graph("making_and_price", K::Dots, A::Good, &["made", "price"])),
];

pub fn graphs() -> &'static [GraphSpec] { GRAPHS }

/// The graph of a name: "outward".
pub fn find(key: &str) -> Option<&'static GraphSpec> { GRAPHS.iter().find(|g| g.key == key) }

/// Round figures between two ends, for the scale of whoever draws a graph.
pub fn ticks(lo: f32, hi: f32, ratio: bool) -> Vec<f32> { crate::key::round_steps((lo, hi), ratio) }

/// Data ready for any drawer: named lines, bars, or dots.
#[derive(Clone, Debug, Default)]
pub struct Plotted {
    pub lines: Vec<(Said, Vec<(Day, Option<f32>)>)>,
    pub bars: Vec<(Said, Vec<f32>)>,
    pub dots: Vec<(Said, f32, f32, f32)>,
    /// For the graph outward from a town: kilometres, rent, and the use of the land.
    pub outward: Vec<(f32, f32, Vec<(land::Use, f32)>)>,
    /// For the making of a town or the region.
    pub flows: Flowing,
    /// What the lines, bars or upright scale count in; and the level scale of dots.
    pub unit: Option<Unit>,
    pub across: Option<Unit>,
    /// What each line, bar and dot is, for its ink and for a click. As long as the lists, or
    /// empty where they are no things of the region.
    pub line_of: Vec<Option<Thing>>,
    pub bar_of: Vec<Option<Thing>>,
    pub dot_of: Vec<Option<Thing>>,
    /// What each number of a bar is: "now", "ten years ago", "women".
    pub columns: Vec<Said>,
}

/// Streams from left through the middle to the right. The ends of a stream are counted
/// through all three lists, the left one first.
#[derive(Clone, Debug, Default)]
pub struct Flowing {
    pub left: Vec<FlowKnot>,
    pub middle: Vec<FlowKnot>,
    pub right: Vec<FlowKnot>,
    /// From which knot to which, and pounds a year.
    pub streams: Vec<(usize, usize, f32)>,
    /// How many flows there are, how many are drawn, and which share of the value they are.
    pub all: usize,
    pub drawn: usize,
    pub value: f32,
}
#[derive(Clone, Debug)]
pub struct FlowKnot { pub name: Said, pub pounds: f32, pub of: Option<Thing> }

/// What one graph is asked with.
pub(crate) struct Asking<'a> {
    pub spec: &'a GraphSpec,
    pub of: &'a [Figure],
    pub sight: &'a Sight,
    pub record: &'a Record,
    pub from: Day,
    pub to: Day,
}

pub fn plot(spec: &GraphSpec, of: &[Figure], sight: &Sight, record: &Record, from: Day, to: Day) -> Plotted {
    let ask = Asking { spec, of, sight, record, from, to };
    match spec.kind {
        K::Line | K::Lines => over_time::lines(&ask),
        K::FromOneStart => over_time::from_one_start(&ask),
        K::SharesOverTime => over_time::shares(&ask),
        K::Ranking => at_once::ranking(&ask),
        K::Parts => at_once::parts(&ask),
        K::Spread => at_once::spread(&ask),
        K::Ages => at_once::ages(&ask),
        K::Dots => at_once::dots(&ask),
        K::FlowWidths => making::flows(&ask),
        K::OutwardFromTown => rings::outward(&ask),
    }
}

impl Asking<'_> {
    /// The town the graph is about, if one is named.
    pub fn town(&self) -> Option<TownId> {
        self.of.iter().find_map(|f| match f.at {
            At::Town(t) | At::TownWare(t, _) | At::TownIdea(t, _) | At::Living(t, _) if t != WHOLE => Some(t),
            _ => None,
        })
    }
    pub fn ware(&self) -> Option<WareId> {
        self.of.iter().find_map(|f| match f.at {
            At::Ware(w) | At::TownWare(_, w) | At::Between(_, _, w) => Some(w),
            _ => None,
        })
    }
    /// The town, or the region where none is named.
    pub fn place(&self) -> At { self.town().map_or(At::Region, At::Town) }
    /// One of the measures at a place, over the time asked for.
    pub fn line(&self, key: &str, at: At) -> Vec<(Day, Option<f32>)> { Figure::of(key, at).map(|f| self.cut(f)).unwrap_or_default() }
    pub fn cut(&self, figure: Figure) -> Vec<(Day, Option<f32>)> {
        let mut all = self.record.drawn(&[figure], Some(self.from));
        all.retain(|p| p.0 <= self.to);
        all
    }
    pub fn everywhere(&self, key: &str, of: At, day: Day) -> Vec<(At, f32)> {
        record::MeasureId::of(key).map(|m| self.record.everywhere(m, of, day)).unwrap_or_default().into_iter().filter(|a| a.1.is_finite()).collect()
    }
}

// ---------------------------------------------------------------- names

/// A name that stands by itself: "{0}".
pub(crate) fn named(arg: Arg) -> Said { Said::new("graph.name").with(arg) }

/// What a place is called, and the thing one can go to.
pub(crate) fn place_name(sight: &Sight, at: At) -> (Said, Option<Thing>) {
    let good = |w: WareId| match sight.facts.wares.get(w) {
        Some(facts::Ware::Good(g)) => Some(Thing::Good(*g)),
        Some(facts::Ware::Hours(t)) => Some(Thing::Trade(*t)),
        _ => None,
    };
    let two = |a: Arg, b: Arg| Said::new("graph.name_two").with(a).with(b);
    let lives = |k: u8| Arg::Phrase(Word::new(crate::graphs::LIVES[(k as usize).min(crate::graphs::LIVES.len() - 1)]));
    let region = || Arg::Phrase(Word::new("graph.region"));
    match at {
        At::Region => (named(region()), Some(Thing::Region)),
        At::Town(t) => (named(Arg::Town(t)), Some(Thing::Town(t))),
        At::Tract(t) => (named(Arg::Tract(t)), Some(Thing::Tract(t))),
        At::Link(l) => (named(Arg::Link(l)), Some(Thing::Link(l))),
        At::Works(w) => (named(Arg::Works(w)), Some(Thing::Works(w))),
        At::Group(g) => (named(Arg::Group(g)), Some(Thing::Group(g))),
        At::Bank(b) => (named(Arg::Bank(b)), Some(Thing::Bank(b))),
        At::Bed(b) => (named(Arg::Bed(b)), Some(Thing::Bed(b))),
        At::Ware(w) => (named(Arg::Ware(w)), good(w)),
        At::TownWare(t, w) => (two(Arg::Town(t), Arg::Ware(w)), Some(Thing::Town(t))),
        At::Idea(i) => (named(Arg::Idea(i)), Some(Thing::Idea(i))),
        At::TownIdea(t, i) => (two(Arg::Town(t), Arg::Idea(i)), Some(Thing::Town(t))),
        At::Between(a, b, _) => (two(Arg::Town(a), Arg::Town(b)), Some(Thing::Town(a))),
        At::Living(WHOLE, k) => (named(lives(k)), None),
        At::Living(t, k) => (two(Arg::Town(t), lives(k)), Some(Thing::Town(t))),
        At::GroupWant(g, w) => (two(Arg::Group(g), Arg::Want(w)), Some(Thing::Group(g))),
    }
}

/// The kinds of living in the order of the board, by the words `people` has for them.
pub(crate) const LIVES: [&str; board::LIVINGS.len()] = ["people.lives.land", "people.lives.shopwork", "people.lives.office", "people.lives.business", "people.lives.property", "people.lives.savings", "people.lives.study"];
