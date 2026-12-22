//! A map view is a stack of layers (docs/designs/map-views.md, "A view is a
//! stack"): a base, and rows that each hold one measure or none, drawn from
//! the bottom: Colour, Contours, Borders, Flows, Symbols at towns, Labels.
//! The column opens on stacks ready made, today's ten views and the new ones
//! below them.

use super::*;

/// A row of the stack, from the bottom.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Row {
    /// one quantity of squares or market areas, washed over the ground
    Colour,
    /// a second quantity, as lines at the legend's round figures
    Contours,
    /// lines round areas
    Borders,
    /// widths along the ways, or arcs from town to town
    Flows,
    /// symbols at the works and pits, sized by what they can make
    Works,
    /// discs at towns, sized by a quantity
    Towns,
    /// the towns' names, with a figure under each
    Labels,
}

/// How many rows a stack has.
pub const NROWS: usize = 7;

impl Row {
    /// From the bottom, as they are drawn.
    pub const ALL: [Row; NROWS] = [Row::Colour, Row::Contours, Row::Borders, Row::Flows, Row::Works, Row::Towns, Row::Labels];
    /// The rows of a stack kept before the Works row (18 December 2026), as its line names them.
    pub const BEFORE_WORKS: [Row; 6] = [Row::Colour, Row::Contours, Row::Borders, Row::Flows, Row::Towns, Row::Labels];
}

/// The base under the rows: the diorama as it is, faded, or paper (the
/// ground's relief with water and ways, and no houses or trees).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[allow(dead_code)]
pub enum Base {
    #[default]
    Diorama,
    Faded,
    Paper,
}

/// A view: its base, and the measure each row holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Stack {
    pub base: Base,
    pub rows: [Option<M>; NROWS],
}

#[allow(dead_code)]
impl Stack {
    pub const PLAIN: Stack = Stack { base: Base::Diorama, rows: [None; NROWS] };

    pub fn get(&self, row: Row) -> Option<M> {
        self.rows[row as usize]
    }

    pub fn set(&mut self, row: Row, m: Option<M>) {
        self.rows[row as usize] = m;
    }

    /// The stack with one row set.
    pub const fn with(mut self, row: Row, m: M) -> Stack {
        self.rows[row as usize] = Some(m);
        self
    }

    pub const fn on(mut self, base: Base) -> Stack {
        self.base = base;
        self
    }

    /// Whether it draws anything over the plain map.
    pub fn is_plain(&self) -> bool {
        *self == Stack::PLAIN
    }

    /// Whether any row holds this measure.
    pub fn shows(&self, m: M) -> bool {
        self.rows.contains(&Some(m))
    }

    /// Its first measure: the Colour row's, or else the lowest row's. The
    /// command line's range, trend and scale are this one's.
    pub fn main(&self) -> Option<M> {
        self.layers().map(|l| l.1).next()
    }

    /// The measures its rows hold, from the bottom, each with its row.
    pub fn layers(&self) -> impl Iterator<Item = (Row, M)> + '_ {
        Row::ALL.into_iter().filter_map(|row| self.get(row).map(|m| (row, m)))
    }
}

/// A stack ready made, as the column lists it.
pub struct Ready {
    /// its word on the command line, in scripts and in a note
    pub word: &'static str,
    /// its name on the column
    pub name: &'static str,
    pub stack: Stack,
    /// the range its Colour row's tints are spread over, until the player chooses one; None for
    /// the measure's own
    pub range: Option<Range>,
}

const fn colour(m: M) -> Stack {
    Stack::PLAIN.with(Row::Colour, m)
}

/// A quantity of market areas, with the areas ruled round.
const fn by_market(m: M) -> Stack {
    Stack::PLAIN.with(Row::Colour, m).with(Row::Borders, M::AREAS)
}

/// A good's market, all at once: its price in colour, the reach of the roads as contours, the
/// market areas ruled round, the traffic as flows, the towns as discs sized by their people and
/// the price written under each name, over the faded diorama.
const MARKET: Stack = Stack::PLAIN
    .on(Base::Faded)
    .with(Row::Colour, M::PRICE)
    .with(Row::Contours, M::REACH)
    .with(Row::Borders, M::AREAS)
    .with(Row::Flows, M::TRAFFIC)
    .with(Row::Towns, M::PEOPLE)
    .with(Row::Labels, M::PRICE);

/// A good's three questions as forms on the map (map-read, 21 December 2026): who makes it, as a
/// disc at each town as large in area as its output; where it goes, as lines from seller to buyer
/// as wide as what went, with a ring at each town as large as what it used; what it costs, as the
/// price painted over each market area. Each is a part of one stack, and any of them may be on:
/// paint beneath, lines over it, discs on top.
pub const GOOD_PARTS: usize = 3;

/// The stack of a good's parts that are on: who makes it, where it goes, what it costs.
pub const fn good_stack(parts: [bool; GOOD_PARTS]) -> Stack {
    let mut s = Stack::PLAIN.on(Base::Faded);
    if parts[2] {
        s = s.with(Row::Colour, M::PRICE).with(Row::Borders, M::AREAS).with(Row::Labels, M::PRICE);
    }
    if parts[1] {
        s = s.with(Row::Flows, M::TRADE);
    }
    if parts[0] {
        s = s.with(Row::Towns, M::MADE);
        if !parts[2] {
            s = s.with(Row::Labels, M::MADE);
        }
    }
    s
}

/// Which of a good's parts a stack is made of, where it is made of them and nothing else.
pub fn good_parts(s: &Stack) -> Option<[bool; GOOD_PARTS]> {
    (1..8u8).map(|b| [b & 1 != 0, b & 2 != 0, b & 4 != 0]).find(|&p| good_stack(p) == *s)
}

/// The stacks ready made: today's ten views, in the order of their old chips, then the new.
pub static READY: [Ready; 26] = [
    Ready { word: "rent", name: "Rent", stack: colour(M::RENT), range: None },
    Ready { word: "areas", name: "Market areas", stack: by_market(M::AREAS), range: None },
    Ready { word: "reach", name: "Reach", stack: colour(M::REACH), range: None },
    Ready { word: "price", name: "Prices", stack: by_market(M::PRICE), range: None },
    Ready { word: "made", name: "Output", stack: by_market(M::MADE), range: None },
    Ready { word: "wages", name: "Wages", stack: by_market(M::WAGES), range: None },
    Ready { word: "growth", name: "Town growth", stack: colour(M::GROWTH), range: None },
    Ready { word: "residents", name: "Residents", stack: colour(M::RESIDENTS), range: None },
    Ready { word: "deposits", name: "Deposits", stack: colour(M::DEPOSITS), range: None },
    Ready { word: "traffic", name: "Traffic", stack: Stack::PLAIN.on(Base::Paper).with(Row::Flows, M::TRAFFIC), range: None },
    Ready { word: "workers", name: "Workers on the land", stack: colour(M::WORKERS), range: None },
    // (this year's spread: where the good is dear now, whatever the years before it did)
    Ready { word: "market", name: "A good's market", stack: MARKET, range: Some(Range::Year) },
    // the numbers of a town's page, and totals as a rate of ground and of people (18 December)
    Ready { word: "methods", name: "Methods known", stack: by_market(M::METHODS), range: None },
    Ready { word: "density", name: "People per km\u{00b2}", stack: by_market(M::DENSITY), range: None },
    Ready { word: "made_km2", name: "Output per km\u{00b2}", stack: by_market(M::MADE_KM2), range: None },
    Ready { word: "made_head", name: "Output per head", stack: by_market(M::MADE_HEAD), range: None },
    // where a good goes: lines from seller to buyer, and a ring at each town by what it used
    Ready { word: "trade", name: "Where it goes", stack: good_stack([false, true, false]), range: Some(Range::Year) },
    Ready { word: "works", name: "Works and pits", stack: Stack::PLAIN.on(Base::Faded).with(Row::Works, M::WORKS), range: None },
    // the paths a good took, over its prices, with the towns that trade it
    Ready { word: "routes", name: "A good's routes", stack: Stack::PLAIN.on(Base::Faded).with(Row::Colour, M::PRICE).with(Row::Flows, M::ROUTES).with(Row::Towns, M::PEOPLE), range: Some(Range::Year) },
    // who moved from town to town, and who came by sea, with the towns by their people
    Ready { word: "migration", name: "Migration", stack: Stack::PLAIN.on(Base::Faded).with(Row::Flows, M::MIGRATION).with(Row::Towns, M::PEOPLE), range: None },
    // the reckoning: what a good costs each town to make or bring in, and its price over that
    Ready { word: "cost", name: "Cost floor", stack: by_market(M::COST), range: None },
    Ready { word: "gap", name: "Price over floor", stack: by_market(M::GAP), range: Some(Range::Year) },
    // the column's first questions of a good (20 December): who makes it, the towns as discs by
    // their output with the figure under each name; what it costs, the price written under each
    Ready { word: "makers", name: "Who makes it", stack: good_stack([true, false, false]), range: Some(Range::Year) },
    Ready { word: "costs", name: "What it costs", stack: good_stack([false, false, true]), range: Some(Range::Year) },
    // what draws people from town to town, to be read beside Migration
    Ready { word: "income", name: "Real income", stack: by_market(M::LIVING), range: None },
    // all three at once, as a good chosen on the map's search opens (map-read, 21 December)
    Ready { word: "good", name: "Its whole map", stack: good_stack([true, true, true]), range: Some(Range::Year) },
];

/// The ready stack a word names.
pub fn ready(word: &str) -> Option<usize> {
    READY.iter().position(|s| s.word.eq_ignore_ascii_case(word))
}

/// The ready stack a stack is, if it is one.
pub fn ready_of(s: &Stack) -> Option<usize> {
    READY.iter().position(|r| r.stack == *s)
}
