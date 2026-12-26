//! Lines over time, with everything design page 19 asks of a graph. What is to be shown
//! stands here; `plot` draws it.

use base::*;

#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub lines: Vec<GraphLine>,
    /// The space round a line in which histories spread by themselves.
    pub shade: Option<Shade>,
    pub from: Option<Day>,
    pub to: Option<Day>,
    /// The year looked at.
    pub now: Option<Day>,
    pub ticks: Vec<Tick>,
    pub by_ratio: bool,
    /// Amounts begin at nought.
    pub from_nought: bool,
    /// Lines laid on one another as shares of a whole.
    pub stacked: bool,
    pub unit: Option<Unit>,
    pub small: bool,
    /// Stretches of time that are shaded grey behind the lines, such as hard times.
    pub bands: Vec<(Day, Day)>,
    /// Scales on the right for lines that count in something else, and for each line on which it stands: 0 is the one
    /// on the left, 1 the first of these. A line that is not named stands on the left. The names at the ends of the
    /// lines give way to these numbers.
    pub right: Vec<RightScale>,
    pub stands_on: Vec<usize>,
}

/// A scale at the right edge. Its numbers have the ink of the first line on it.
#[derive(Clone, Copy, Debug)]
pub struct RightScale { pub unit: Unit, pub from_nought: bool }

/// Named at its end. A gap in what is known is a gap in the line.
#[derive(Clone, Debug)]
pub struct GraphLine { pub name: String, pub points: Vec<(Day, Option<f32>)>, pub colour: [f32; 4], pub dashed: bool, pub faint: bool, pub wide: f32 }
#[derive(Clone, Debug)]
pub struct Shade { pub points: Vec<(Day, f32, f32)>, pub colour: [f32; 4] }
#[derive(Clone, Debug)]
pub struct Tick { pub day: Day, pub what: String, pub edit: bool }
