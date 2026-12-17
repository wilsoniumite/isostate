//! The game's railways: branch lines priced on what they save, at a believable
//! cost (`docs/rules/railways.md`).
//!
//! Under the port the network is built in one rush and stops at about 1,000 km
//! in the 1850s, because its promoters only ever look at pairs of towns and at
//! the 25 busiest cells of the map, and the whole of it costs two to four per
//! cent of a year's output. With `railways.enabled` the promoters of `ways.rs`
//! take over from `rail::plan` and `rail::plan_spurs`:
//!
//! - they also look at every town without track and at the districts that spend
//!   most on carting, and run a branch to each from the nearest point of the
//!   network;
//! - every line is valued on the carting it would save over the whole map;
//! - a cell of line takes `cost_mult` times the port's rails, timber and stone,
//!   and `build_months` to lay;
//! - they read the order book for rails before they price a line, so a crowd of
//!   schemes prices the next one out until the rail mills catch up.
//!
//! This file holds the numbers, the railway's `Way`, and the facts the sweep
//! prints about the network.

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::{Event, State};
use crate::transport as tr;
use crate::ways::{self, BuildCost, SERVES_TOWN, SERVES_TRUNK, Way, Words};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RailwayParams {
    /// The game's promoters replace the port's.
    pub enabled: bool,
    /// Rails, timber and stone per cell of line, as a multiple of the port's
    /// (`rail_rails_per_cell` and its two neighbours).
    pub cost_mult: f64,
    /// Months a line takes if the market fills every order (the port's take
    /// ten). Anything under 1 is taken as 1.
    pub build_months: f64,
    /// Promoters price rails at the year's price times one plus the rails all
    /// lines have on order over a year's make of rails.
    pub order_book: bool,
    /// Districts looked at each year: those with the largest carting bill.
    pub districts: usize,
    /// A district is looked at only this many cells or more from track...
    pub branch_gap: f64,
    /// ...and this far from the other districts looked at that year.
    pub district_spacing: f64,
    /// Years a refused branch is left alone.
    pub cool_years: i64,
}

impl crate::params::Rule for RailwayParams {
    const SWITCH: Option<&'static str> = Some("enabled");
}

/// A main line's ruling grade, 1 in 100. The Settle and Carlisle's
/// engineers kept its grades to 1 in 100 or less, and its climb from Settle
/// to Blea Moor is almost all at 1 in 100 for 16 miles, by 14 tunnels and 22
/// viaducts (Wikipedia, "Settle-Carlisle line", read 10 December 2026).
pub const RULING: f64 = 1.0 / 100.0;
/// The steepest bank of a main line, worked with banking engines, 1 in
/// 37.7: the Lickey Incline, "the steepest sustained main-line railway incline
/// in Great Britain", two miles at 1 in 37.7, where many trains needed banking
/// locomotives (Wikipedia, "Lickey Incline", read 10 December 2026).
pub const BANK: f64 = 1.0 / 37.7;

impl Default for RailwayParams {
    /// Off: what the port runs with. The other numbers are the game's, so that
    /// `--set railways.enabled=true` measures the mechanism as it is played.
    fn default() -> RailwayParams {
        RailwayParams {
            enabled: false,
            cost_mult: 5.0,
            build_months: 24.0,
            order_book: true,
            districts: 8,
            branch_gap: 3.0,
            district_spacing: 6.0,
            cool_years: 5,
        }
    }
}

impl RailwayParams {
    /// The game's railways.
    pub fn game() -> RailwayParams {
        RailwayParams { enabled: true, ..RailwayParams::default() }
    }
}

/// Lines that may be building at once. A backstop, not the pace: at the
/// height of the rush 19 to 37 lines are building, held there by the money
/// their towns can raise and the price of rails (one run of 56 reached 40).
/// A setting until stage 5 of the pass over the rules: it never binds above
/// 30, and at 80 every fact of eight islands is what it was at 40
/// (docs/probes/sens-ways.md).
pub const MAX_PROJECTS: usize = 40;

fn rail_layer(st: &State) -> &[u8] {
    &st.rail
}

fn rail_layer_mut(st: &mut State) -> &mut Vec<u8> {
    &mut st.rail
}

fn rail_book_mut(st: &mut State) -> &mut ways::WayBook {
    &mut st.rw
}

fn rail_knows(st: &State, t: usize) -> f64 {
    st.know[(t, st.t_rail)]
}

/// The railway as the promoters of `ways.rs` see it. The hurdle, the induced
/// traffic, the know-how and the materials per cell are the port's numbers; the
/// rest are `RailwayParams`.
pub fn way(_st: &State, C: &Content, P: &Params) -> Way {
    let R = &P.railways;
    let mut materials = vec![0.0; C.G];
    materials[C.gi("rails")] = R.cost_mult * P.rail_rails_per_cell;
    materials[C.gi("timber")] = R.cost_mult * P.rail_timber_per_cell;
    materials[C.gi("stone")] = R.cost_mult * P.rail_stone_per_cell;
    Way {
        id: ways::RAILWAY,
        words: Words { kind: "railway", plan_kind: "rail_plan", noun: "railway", Noun: "Railway", track: "track", branch: "branch line", line: "line", weight: 0.45, branches_weight: 0.35 },
        run_cost: tr::RAIL_COST,
        materials,
        rise: Vec::new(),
        wages: 0.3,
        wharf: None,
        // a month at the least: `Project::months` of 0 marks a project of the port's
        build_months: R.build_months.max(1.0),
        build: build_cost(),
        knows: rail_knows,
        know: P.rail_know,
        hurdle: P.rail_hurdle,
        induced: P.rail_induced,
        order_book: R.order_book.then(|| C.gi("rails")),
        max_projects: MAX_PROJECTS,
        districts: R.districts,
        branch_gap: R.branch_gap,
        district_spacing: R.district_spacing,
        cool_years: R.cool_years,
        layer: rail_layer,
        layer_mut: rail_layer_mut,
        book_mut: rail_book_mut,
        heads: None,
        opened: None,
        first_any: false,
        local: false,
        // canals (docs/rules/canals.md): a canal being dug will have taken its
        // carting by the time a line opens; nothing while no canal is digging
        rivals: Some(crate::canals::digging),
    }
}

/// What the ground charges a railway's route: `transport::rail_build_graph`'s
/// numbers. Slopes, mountains and bridges are dear, and a unit of height
/// (1,500 m) costs 40 cells of level line. Where `ways.rail_route` acts the
/// route reads none of them: each link is priced on the course's card
/// (`rail_course::route_prices`, docs/rules/rail-course.md, "The route").
pub fn build_cost() -> BuildCost {
    BuildCost { lowland: 1.0, hills: 2.2, mountains: 6.0, other: 50.0, river: 1.5, slope: 40.0, laid: 0.15, fed: 0.0 }
}

/// The yearly step (called from `rail::plan` when the mechanism is on).
pub fn plan(st: &mut State, C: &Content, P: &Params, year: i64, pbar: &Mat, events: &mut Vec<Event>) {
    let way = way(st, C, P);
    ways::plan(st, C, P, &way, year, pbar, events);
}

/// The monthly step (called from `rail::progress`): nothing to do unless one of
/// the game's lines is building.
pub fn progress(st: &mut State, C: &Content, P: &Params, year_float: f64, events: &mut Vec<Event>) {
    if !st.projects.iter().any(|pr| pr.way == ways::RAILWAY) {
        return;
    }
    let way = way(st, C, P);
    ways::progress(st, C, &way, year_float, events);
}

/// The line that carries a town's coal away, as the chronicle's coalfield
/// stories tell it (`line_for_coal`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoalLine {
    /// The moment it opened.
    pub opened: f64,
    /// A branch to the collieries of the town's district, not a line to the town.
    pub colliery: bool,
    /// For a line to the town: the town at its other end, if it has one.
    pub from: Option<usize>,
    /// For a line to the town: how many lines had reached the town once it
    /// opened (1 for its first), and the moment the first of them opened.
    pub nth: usize,
    pub first: f64,
}

/// For the chronicle's coalfield stories: the latest of the game's lines opened
/// since `since` that carries town `t`'s coal. It is a branch to the collieries
/// of the town's district, or the railway reaching the town itself, as a trunk
/// or as its first line; and for the second, which line to the town it was and
/// when the first came, at any time, so that "the railway that reached" a town
/// is said only of its first line. A branch to the district's farms, woods,
/// quarries or works is passed over: it is on the same list of opened lines
/// (`State::rail_opened`, with no second town, where the port has only its
/// mineral spurs), but it is not what brings the coal down.
pub fn line_for_coal(st: &State, C: &Content, t: usize, since: f64) -> Option<CoalLine> {
    let reaches = |l: &ways::Line| match l.serves {
        SERVES_TRUNK => l.a == t || l.b == t,
        SERVES_TOWN => l.a == t,
        _ => false,
    };
    let collieries = |l: &ways::Line| l.a == t && ways::serves_sector(&st.uses, l.serves).is_some_and(|s| ways::colliery(C, s));
    // the book lists lines as they open
    let lines = &st.rw.lines;
    let k = lines.iter().rposition(|l| l.opened >= since && (reaches(l) || collieries(l)))?;
    let l = &lines[k];
    if !reaches(l) {
        return Some(CoalLine { opened: l.opened, colliery: true, from: None, nth: 0, first: l.opened });
    }
    let to_town: Vec<&ways::Line> = lines[..=k].iter().filter(|m| reaches(m)).collect();
    let other = if l.a == t { l.b } else { l.a };
    Some(CoalLine { opened: l.opened, colliery: false, from: (other != t).then_some(other), nth: to_town.len(), first: to_town[0].opened })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{USE_SECTOR0, Uses};
    use crate::ways::Line;

    #[test]
    fn the_chronicle_is_told_what_a_line_was_for() {
        let C = crate::content::default_content();
        let uses = Uses::of(&C);
        let code = |name: &str| uses.names.iter().position(|n| n == name).expect("a land use of that name") as u8;
        assert!(code("coalmine") >= USE_SECTOR0 && ways::serves_word(&uses, code("coalmine")) == "collieries");
        let line = |opened: f64, serves: u8, a: usize, b: usize| Line { opened, serves, a, b, ..Line::default() };
        let mut st = State { uses: uses.clone(), ..State::default() };
        // town 2: its first line in 1831, a branch to its farms in 1836, one to its
        // pits in 1838 and one to its works in 1840; a trunk from 0 to 1 in 1833
        st.rw.lines = vec![
            line(1831.5, SERVES_TOWN, 2, 0),
            line(1833.2, SERVES_TRUNK, 0, 1),
            line(1836.4, code("farm"), 2, 2),
            line(1838.9, code("coalmine"), 2, 0),
            line(1840.1, code("industry"), 2, 2),
        ];
        let opened = |l: Option<CoalLine>| l.map(|l| (l.opened, l.colliery));
        // the latest line that carries coal: the colliery branch, not the works' branch after it
        assert_eq!(opened(line_for_coal(&st, &C, 2, 1835.0)), Some((1838.9, true)));
        // since 1839 only the works' branch has opened, and that is no coal line
        assert_eq!(line_for_coal(&st, &C, 2, 1839.0), None);
        // before the branches, the line that reached the town: its first, from town 0
        st.rw.lines.truncate(3);
        let first = CoalLine { opened: 1831.5, colliery: false, from: Some(0), nth: 1, first: 1831.5 };
        assert_eq!(line_for_coal(&st, &C, 2, 1830.0), Some(first));
        // a trunk is told of both its towns; the junction town of another's first line is not
        assert_eq!(line_for_coal(&st, &C, 1, 1830.0), Some(CoalLine { opened: 1833.2, colliery: false, from: Some(0), nth: 1, first: 1833.2 }));
        assert_eq!(line_for_coal(&st, &C, 0, 1830.0), Some(CoalLine { opened: 1833.2, colliery: false, from: Some(1), nth: 1, first: 1833.2 }));
        assert_eq!(line_for_coal(&st, &C, 0, 1834.0), None);
        // a second line to town 2, a trunk from town 1 in 1837: it is the second,
        // and the first came in 1831 whatever year the story looks back to
        st.rw.lines.push(line(1837.6, SERVES_TRUNK, 1, 2));
        let second = CoalLine { opened: 1837.6, colliery: false, from: Some(1), nth: 2, first: 1831.5 };
        assert_eq!(line_for_coal(&st, &C, 2, 1830.0), Some(second));
        assert_eq!(line_for_coal(&st, &C, 2, 1835.0), Some(second));
        // and with the mechanism off the book is empty
        assert_eq!(line_for_coal(&State::default(), &C, 2, 1700.0), None);
    }
}
