//! Flows that the window cuts off. People and goods go on beyond its edge, and where one of the wide
//! flows is cut stands an arrow with the name of the town that it goes to or comes from.

use crate::pages::State;
use crate::running::Running;
use base::*;
use board::Thing;
use draw::Rect;
use record::Sight;
use scene::{FlowLine, Layer};

/// One flow at the edge of the window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leaving {
    /// Where it is cut, and which way it goes on there: outward, or inward where it comes in.
    pub at: [f32; 2],
    pub way: [f32; 2],
    pub out: bool,
    pub town: TownId,
    pub colour: [f32; 4],
}

/// So many are marked, the widest: more would be a hedge of names round the window.
const MOST: usize = 8;
const PARTS: usize = 40;

impl State {
    /// The window that the panels leave free, for whatever is written over the land.
    pub fn free_window(&self, run: &Running) -> Rect {
        let [w, h] = self.size;
        if run.hidden { return Rect { x: 4.0, y: 4.0, w: w - 8.0, h: h - 8.0 }; }
        let room = self.room(run.graph_out);
        let left = if run.side.is_some() { room.panel } else { room.rail };
        let x = left.x + left.w + 6.0;
        let foot = if run.graph_out { room.graph.y } else { room.foot.y };
        Rect { x, y: 6.0, w: (room.maps.x - 6.0 - x).max(1.0), h: (foot - 12.0).max(1.0) }
    }

    pub fn leaving(&self, run: &Running) -> Vec<Leaving> {
        // Between two maps side by side there is no room for it.
        let Some(sight) = run.sight.as_ref().filter(|_| run.beside.is_none()) else { return Vec::new() };
        // The arrow stands wholly in the window that the panels leave.
        const IN: f32 = 16.0;
        let all = self.free_window(run);
        let free = Rect { x: all.x + IN, y: all.y + IN, w: (all.w - 2.0 * IN).max(1.0), h: (all.h - 2.0 * IN).max(1.0) };
        let mut flows: Vec<&FlowLine> = run.layers.iter().filter_map(|l| if let Layer::Flows { lines } = l { Some(lines) } else { None }).flatten().filter(|l| l.moving && l.wide[0] >= 1.5).collect();
        flows.sort_by(|a, b| b.wide[0].total_cmp(&a.wide[0]));
        let mut out: Vec<Leaving> = Vec::new();
        for f in flows {
            if out.len() >= MOST { break; }
            let Some(l) = self.cut_off(run, sight, f, free) else { continue };
            // Of several that go to one town by one side the widest speaks for all.
            if out.iter().any(|o| (o.town == l.town && o.out == l.out) || (o.at[0] - l.at[0]).abs() + (o.at[1] - l.at[1]).abs() < 46.0) { continue; }
            out.push(l);
        }
        out
    }

    fn cut_off(&self, run: &Running, sight: &Sight, f: &FlowLine, free: Rect) -> Option<Leaving> {
        let (first, last) = (*f.line.first()?, *f.line.last()?);
        let hills = f64::from(self.settings.hills).max(0.01);
        // As the drawing lays it: an arc leaves the ground and bends a little to its right.
        let points: Vec<[f32; 2]> = if f.arc {
            let ((ax, ay), (bx, by)) = (first.m(), last.m());
            let (dx, dy, long) = (bx - ax, by - ay, first.far(last));
            (0..=PARTS)
                .filter_map(|k| {
                    let t = k as f64 / PARTS as f64;
                    let swell = 4.0 * t * (1.0 - t);
                    self.seen(run, Spot::from_m(ax + dx * t + dy * 0.09 * swell, ay + dy * t - dx * 0.09 * swell), swell * long * 0.2 / hills)
                })
                .collect()
        } else {
            f.line.iter().filter_map(|s| self.seen(run, *s, 0.0)).collect()
        };
        let inside = |p: &[f32; 2]| free.holds(*p);
        let (Some(a), Some(b)) = (points.first(), points.last()) else { return None };
        // One that is cut at both ends only passes by.
        let goes_out = match (inside(a), inside(b)) { (true, false) => true, (false, true) => false, _ => return None };
        let pair = if goes_out { points.windows(2).find(|w| inside(&w[0]) && !inside(&w[1])).map(|w| (w[0], w[1])) } else { points.windows(2).rev().find(|w| !inside(&w[0]) && inside(&w[1])).map(|w| (w[1], w[0])) };
        let (mut within, mut beyond) = pair?;
        let way = [beyond[0] - within[0], beyond[1] - within[1]];
        for _ in 0..8 {
            let middle = [(within[0] + beyond[0]) / 2.0, (within[1] + beyond[1]) / 2.0];
            if inside(&middle) { within = middle } else { beyond = middle }
        }
        let long = way[0].hypot(way[1]).max(1e-3);
        let sign = if goes_out { 1.0 } else { -1.0 };
        let town = match f.of {
            // A stretch of road: of the two towns that it joins the one on the far side.
            Some(Thing::Link(id)) => {
                let t = crate::through::through(sight, id)?.towns;
                let ahead = |t: TownId| sight.board.towns.get(t).and_then(|l| self.seen(run, l.middle, 0.0)).map_or(f32::NEG_INFINITY, |p| (p[0] - within[0]) * way[0] + (p[1] - within[1]) * way[1]);
                if ahead(t[0]) > ahead(t[1]) { t[0] } else { t[1] }
            }
            _ => {
                let end = if goes_out { last } else { first };
                // One that comes in over the sea comes from no town.
                let t = crate::naming::nearest_town(sight, end)?;
                if sight.board.towns.get(t)?.middle.far(end) > 100.0 { return None; }
                t
            }
        };
        Some(Leaving { at: within, way: [way[0] / long * sign, way[1] / long * sign], out: goes_out, town, colour: f.colour })
    }
}
