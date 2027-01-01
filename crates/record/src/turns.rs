//! Where a line turns: the few points at which a town began to grow, stopped, or fell.
//!
//! The line is taken by ratio, so that going from a thousand to two is as much as from ten
//! thousand to twenty, and evened over three years (or months, where the past is short). Then it is drawn with one straight
//! stroke from end to end, bent where it is furthest from the truth, and again, until every
//! stroke is as near as a reader with a ruler would want it.

use base::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way { Peak, Trough, TakesOff, Slows, Falls, FallsFaster, Eases, Settles }

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bend {
    /// The last day of the year in which it turned, or of the month.
    pub day: Day,
    pub value: f32,
    pub way: Way,
    /// Did it go better after this than before?
    pub up: bool,
    /// From the bend before to this one, and from this one to the next.
    pub since: Day,
    pub until: Day,
    pub by: Step,
}

/// By what a line is read: a long past by its years, the first years of a game by their months.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step { Year, Month }

impl Step {
    /// How far a stroke may lie from the line, as a share of the figure; and as many bends as a page
    /// can tell of. Month by month a town is restless, and only what everybody would notice is told.
    fn near(self) -> f64 { match self { Step::Year => 0.08, Step::Month => 0.15 } }
    fn most(self) -> usize { match self { Step::Year => 7, Step::Month => 3 } }
    pub fn days(self) -> i32 { match self { Step::Year => calendar::DAYS_IN_YEAR, Step::Month => 30 } }
    /// "1812", or "April 1750".
    pub fn arg(self, day: Day) -> Arg { match self { Step::Year => Arg::Year(day.year()), Step::Month => Arg::Day(day) } }
}

/// Years between two bends, at the least: what is shorter is a bad harvest and no turn. Of a past of
/// a few years so many months, for a town can empty within one of them.
const APART: usize = 5;
/// What changes by less than this in a year stands still, and two strokes whose pace is
/// nearer to each other than this are one.
const STILL: f64 = 0.004;
/// `by_ratio` for what is never below nought.
pub(crate) fn bends(line: &[(Day, f32)], by_ratio: bool, by: Step) -> Vec<Bend> {
    let n = line.len();
    if n < 2 * APART + 1 { return Vec::new(); }
    let largest = line.iter().map(|p| p.1.abs()).fold(0.0, f32::max) as f64;
    if largest <= 0.0 { return Vec::new(); }
    // A village of nine people that loses three has not turned, so small counts are damped.
    let of = |v: f32| if by_ratio { maths::ln(v.max(0.0) as f64 + largest * 0.01) } else { v as f64 / largest };
    let bare: Vec<f64> = line.iter().map(|p| of(p.1)).collect();
    let v: Vec<f64> = (0..n)
        .map(|i| {
            let near = &bare[i.saturating_sub(1)..(i + 2).min(n)];
            near.iter().sum::<f64>() / near.len() as f64
        })
        .collect();

    let mut corners = vec![0, n - 1];
    while corners.len() < by.most() + 2 {
        let mut worst: Option<(f64, usize)> = None;
        for w in corners.windows(2) {
            let (a, b) = (w[0], w[1]);
            for i in a + APART..(b + 1).saturating_sub(APART) {
                let straight = maths::lerp(v[a], v[b], (i - a) as f64 / (b - a) as f64);
                let off = (v[i] - straight).abs();
                if off > by.near() && worst.is_none_or(|w| off > w.0) { worst = Some((off, i)); }
            }
        }
        let Some((_, i)) = worst else { break };
        corners.insert(corners.partition_point(|c| *c < i), i);
    }

    let pace = |a: usize, b: usize| (v[b] - v[a]) / (f64::from(line[b].0 - line[a].0) / f64::from(by.days())).max(1.0);
    let mut out = Vec::new();
    let mut last = 0;
    for w in corners.windows(3) {
        let (before, after) = (pace(w[0], w[1]), pace(w[1], w[2]));
        if (after - before).abs() < STILL { continue; }
        let sign = |p: f64| if p > STILL { 1 } else if p < -STILL { -1 } else { 0 };
        let up = after > before;
        let way = match (sign(before), sign(after)) {
            (1, -1) => Way::Peak,
            (-1, 1) => Way::Trough,
            (0 | 1, 1) if up => Way::TakesOff,
            (1, 0 | 1) => Way::Slows,
            (0, -1) => Way::Falls,
            (-1, -1) if !up => Way::FallsFaster,
            (-1, -1) => Way::Eases,
            (-1, 0) => Way::Settles,
            _ => continue,
        };
        // The corner is where the strokes meet best. What is called the lowest or the highest is the lowest or the highest: after "rises from November on" the line once fell for two months more.
        let here = last.max(w[0]) + 1..w[2];
        let at = match way {
            Way::Peak => here.max_by(|a, b| line[*a].1.total_cmp(&line[*b].1).then(b.cmp(a))),
            Way::Trough => here.min_by(|a, b| line[*a].1.total_cmp(&line[*b].1).then(a.cmp(b))),
            _ => None,
        };
        last = at.unwrap_or(w[1]);
        out.push(Bend { day: line[last].0, value: line[last].1, way, up, since: line[w[0]].0, until: line[w[2]].0, by });
    }
    out
}

impl Way {
    pub fn word(self) -> &'static str {
        match self {
            Way::Peak => "story.turn.peak",
            Way::Trough => "story.turn.trough",
            Way::TakesOff => "story.turn.takes_off",
            Way::Slows => "story.turn.slows",
            Way::Falls => "story.turn.falls",
            Way::FallsFaster => "story.turn.falls_faster",
            Way::Eases => "story.turn.eases",
            Way::Settles => "story.turn.settles",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten years of a steep fall, ten in which it hardly falls any more, and ten in which it rises a little.
    #[test]
    fn a_town_is_at_its_lowest_where_it_is_lowest() {
        let at = |y: i32| match y { 0..=10 => 100.0 - 5.0 * y as f32, 11..=20 => 50.0 - 0.1 * (y - 10) as f32, _ => 49.0 + 0.6 * (y - 20) as f32 };
        let line: Vec<(Day, f32)> = (0..=30).map(|y| (Day(y * calendar::DAYS_IN_YEAR), at(y))).collect();
        let bends = bends(&line, true, Step::Year);
        let lowest = bends.iter().find(|b| b.way == Way::Trough).unwrap();
        assert_eq!((lowest.value, lowest.day), (49.0, line[20].0));
    }
}
