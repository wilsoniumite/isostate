//! Names on the map: plates over the towns, with a figure under the name where a map view
//! gives one, and the names on the face of a cut.
//!
//! The heaviest name comes first, and one that would lie over another stays away. A name that
//! was there a moment ago is held a little heavier than it is, so that two of them do not
//! take turns while the eye moves, and names come and go by degrees.

use crate::eye::View;
use crate::hand;
use crate::marks::Marks;
use crate::sheet::{Rect, Rgba};
use base::TownId;
use board::Thing;
use scene::{Label, SliceFace};
use std::collections::BTreeMap;

const PAPER: Rgba = [0.985, 0.955, 0.895, 0.94];
const PAPER_CHOSEN: Rgba = [0.84, 0.44, 0.16, 0.97];
const INK: Rgba = [0.20, 0.16, 0.13, 1.0];
const INK_FAINT: Rgba = [0.43, 0.36, 0.30, 1.0];
/// A name is there in so many seconds.
const COMES_IN_S: f32 = 0.22;

#[derive(Default)]
pub(crate) struct Names {
    /// How far each name has come, 0 to 1.
    here: BTreeMap<(Thing, u32), f32>,
    last: f64,
    /// For a picture by command, in which nothing can still be on its way.
    pub at_once: bool,
}

struct Plate { key: (Thing, u32), at: Rect, foot: [f32; 2], text: String, under: Option<String>, size: f32, chosen: bool, shown: f32, beyond: Option<f32>, /** For a name of the land itself: is it that of water? */ water: Option<bool> }

impl Names {
    /// Writes them. True while any is still coming or going.
    #[allow(clippy::too_many_arguments)]
    pub fn write(
        &mut self,
        marks: &mut Marks,
        view: &View,
        scale: f32,
        labels: &[Label],
        face: Option<&SliceFace>,
        figures: &[(TownId, String)],
        chosen: Option<Thing>,
        seconds: f64,
    ) -> bool {
        // Whoever hands over no names writes them itself, those of a cut as well.
        if labels.is_empty() { self.here.clear(); return false; }
        let step = ((seconds - self.last).abs().min(0.1) as f32 / COMES_IN_S).max(0.02);
        self.last = seconds;
        let window = [view.dots[0] / scale, view.dots[1] / scale];

        let mut order: Vec<(f32, usize, bool)> = Vec::new();
        for (n, l) in labels.iter().enumerate() {
            let held = if self.here.contains_key(&(l.of, 0)) { 1.25 } else { 1.0 };
            let first = if chosen == Some(l.of) { 1e6 } else { 0.0 };
            order.push((l.weight * held + first, n, false));
        }
        for (n, l) in face.iter().flat_map(|f| f.labels.iter()).enumerate() { order.push((l.weight + 0.5, n, true)); }
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));

        let mut taken: Vec<Rect> = Vec::new();
        let mut plates: Vec<Plate> = Vec::new();
        for (_, n, on_face) in order {
            let l = if on_face { &face.expect("only where there is a face").labels[n] } else { &labels[n] };
            // What lay before the cut has been taken away, and its name with it.
            if !on_face && face.is_some_and(|f| f.is_before([l.at[0], l.at[1]])) { continue; }
            let key = (l.of, if on_face { 1 + n as u32 } else { 0 });
            let is_chosen = !on_face && chosen == Some(l.of);
            let text = if on_face { spoken(&l.text) } else { l.text.clone() };
            let under = l.under.clone().or_else(|| match l.of {
                Thing::Town(t) => figures.iter().find(|f| f.0 == t).map(|f| f.1.clone()),
                _ => None,
            });
            let size = if on_face { 12.0 } else { 12.5 + 5.5 * l.weight.clamp(0.0, 1.0) };
            let place = view.from_eye(l.at[0], l.at[2], l.at[1]);
            let seen = view.on_window(place).map(|(p, _)| [p[0] / scale, p[1] / scale]);
            let wide = hand::wide(&text, size).max(under.as_ref().map_or(0.0, |u| hand::wide(u, size * 0.82))) + 14.0;
            let high = size * 1.55 + if under.is_some() { size * 1.05 } else { 0.0 };
            let mut beyond = None;
            let (foot, mut at) = match seen {
                Some(p) => (p, Rect { x: p[0] - wide / 2.0, y: p[1] - high - 9.0, w: wide, h: high }),
                None if is_chosen => ([window[0] / 2.0, window[1]], Rect { x: window[0] / 2.0 - wide / 2.0, y: window[1], w: wide, h: high }),
                None => continue,
            };
            let inside = at.x > -wide * 0.5 && at.y > -high * 0.5 && at.x + wide * 0.5 < window[0] && at.y + high * 0.5 < window[1];
            if !inside {
                // Only what is chosen keeps its name at the edge, with an arrow toward it.
                if !is_chosen { continue; }
                let middle = [window[0] / 2.0, window[1] / 2.0];
                beyond = Some((foot[1] - middle[1]).atan2(foot[0] - middle[0]));
                at.w += 20.0;
                at.x = at.x.clamp(8.0, (window[0] - at.w - 8.0).max(8.0));
                at.y = at.y.clamp(8.0, (window[1] - high - 8.0).max(8.0));
            }
            let meets = |o: &Rect| at.x < o.x + o.w + 4.0 && o.x < at.x + at.w + 4.0 && at.y < o.y + o.h + 3.0 && o.y < at.y + at.h + 3.0;
            if taken.iter().any(meets) { continue; }
            taken.push(at);
            let shown = self.here.get(&key).copied().unwrap_or(0.0);
            plates.push(Plate { key, at, foot, text, under, size, chosen: is_chosen, shown, beyond, water: l.lie.map(|k| k.is_water()) });
        }

        let mut moves = false;
        let mut here = BTreeMap::new();
        for p in &mut plates {
            p.shown = if self.at_once { 1.0 } else { (p.shown + step).min(1.0) };
            moves |= p.shown < 1.0;
            here.insert(p.key, p.shown);
        }
        self.here = here;
        // The heaviest last, so that it lies on top of a neighbour's shadow.
        for p in plates.iter().rev() { write_plate(marks, p); }
        moves
    }
}

fn write_plate(marks: &mut Marks, p: &Plate) {
    let thin = |c: Rgba| [c[0], c[1], c[2], c[3] * p.shown];
    // The land's own names stand on the land: no paper, and a dark edge round pale letters.
    if let Some(water) = p.water.filter(|_| !p.chosen && p.beyond.is_none()) {
        let (ink, edge) = if water { ([0.86, 0.95, 1.0, 1.0], [0.05, 0.14, 0.26, 0.5]) } else { ([1.0, 0.97, 0.86, 1.0], [0.18, 0.13, 0.07, 0.5]) };
        let at = [p.at.x + 7.0, p.at.y + p.size * 1.12];
        for [x, y] in [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]] { marks.write(&p.text, [at[0] + x, at[1] + y], p.size, thin(edge), true); }
        marks.write(&p.text, at, p.size, thin(ink), true);
        return;
    }
    let paper = if p.chosen { PAPER_CHOSEN } else { PAPER };
    let ink = if p.chosen { PAPER } else { INK };
    if p.beyond.is_none() {
        // A small foot points at the place itself.
        marks.boxed(Rect { x: p.foot[0] - 1.0, y: p.at.y + p.at.h - 1.0, w: 2.0, h: (p.foot[1] - p.at.y - p.at.h).max(0.0) }, thin([paper[0], paper[1], paper[2], 0.8]), 1.0, None, 0.0);
    }
    marks.boxed(p.at, thin(paper), (p.size * 0.42).min(p.at.h / 2.0), None, 5.0);
    let mut x = p.at.x + 7.0;
    if let Some(turn) = p.beyond {
        // Which way it lies, in quarters of a quarter: there are arrows for four.
        let arrow = match (turn / std::f32::consts::FRAC_PI_2).round() as i32 { 0 => "\u{2192}", 1 => "\u{2193}", -1 => "\u{2191}", _ => "\u{2190}" };
        marks.write(arrow, [x, p.at.y + p.size * 1.1], p.size, thin(ink), true);
        x += 20.0;
    }
    let room = p.at.x + p.at.w - 7.0 - x;
    let own = hand::wide(&p.text, p.size);
    marks.write(&p.text, [x + (room - own) / 2.0, p.at.y + p.size * 1.12], p.size, thin(ink), p.chosen);
    if let Some(under) = &p.under {
        let small = p.size * 0.82;
        let own = hand::wide(under, small);
        marks.write(under, [x + (room - own) / 2.0, p.at.y + p.size * 2.12], small, thin(if p.chosen { PAPER } else { INK_FAINT }), false);
    }
}

/// The names on a face are keys of the words files. If nobody has put them into words, the
/// last part of the key is better than nothing: `rock.old_red` is "Old red".
fn spoken(text: &str) -> String {
    if text.contains(' ') || !text.contains('.') { return text.to_owned(); }
    let last = text.rsplit('.').next().unwrap_or(text).replace('_', " ");
    let mut letters = last.chars();
    match letters.next() { Some(first) => first.to_uppercase().chain(letters).collect(), None => last }
}
