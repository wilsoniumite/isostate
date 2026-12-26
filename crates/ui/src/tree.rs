//! Boxes that hang from what they need, flowing from top to bottom, with the years down the
//! side (design page 18: "so that you can see clearly sort of precursors").
//!
//! The tree is dragged about by its ground or by its boxes. A box from which others hang
//! can be folded, which hides whatever hangs from it alone; what can be reached by another
//! way stays. Where everything stands is worked out only when the boxes, their joins or the
//! folds have changed, so a number that moves never moves a box.

use crate::flows::bend;
use crate::hand::Does;
use crate::inside::Show;
use crate::look::{Look, blend, rect, with_alpha};
use crate::make::named;
use crate::marks::{gist, mix};
use crate::pen::Side;
use crate::spread::spread;
use crate::{TextLook, Tree, TreeBox};
use draw::Rect;

/// One box, and the room between boxes, in points.
const BOX: [f32; 2] = [173.0, 46.0];
const BESIDE: f32 = 9.0;
const BELOW: f32 = 28.0;
/// More room where one row of years ends and the next begins.
const BETWEEN_YEARS: f32 = 12.0;
/// The column with the years.
const YEARS: f32 = 50.0;

/// A tree as it is remembered: how far it has been pushed, and where its boxes stand.
#[derive(Debug, Default)]
pub(crate) struct Grown {
    /// How far the view lies from the top left of the tree.
    pub pushed: [f32; 2],
    most: [f32; 2],
    plan: Plan,
    mark: u64,
}

#[derive(Debug, Default)]
struct Plan {
    /// The top left corner of each box; None if it is folded away.
    at: Vec<Option<[f32; 2]>>,
    /// Where each row begins, from the top.
    rows: Vec<f32>,
    size: [f32; 2],
    /// How many boxes are hidden by the fold of this one.
    hides: Vec<usize>,
}

impl Grown {
    pub(crate) fn push(&mut self, to: [f32; 2]) { self.pushed = std::array::from_fn(|i| to[i].clamp(0.0, self.most[i])); }
}

impl<Act: Clone> Show<'_, Act> {
    pub(crate) fn tree(&mut self, t: &Tree<Act>, at: Rect) {
        let z = self.z;
        let id = named(t.id);
        let years = if t.rows.iter().all(String::is_empty) { 0.0 } else { YEARS * z };
        let view = rect(at.x + years, at.y, (at.w - years).max(1.0), at.h);
        let marks: Vec<u64> = t.boxes.iter().enumerate().map(|(n, b)| gist(mix(id, n as u64), &b.text)).collect();
        let folded: Vec<bool> = marks.iter().map(|m| self.memory.folds.get(&mix(*m, 1)) == Some(&false)).collect();

        // How many boxes stand side by side: as many as can be seen at once, and never so few
        // that the tree becomes a ladder.
        let abreast = ((view.w / ((BOX[0] + BESIDE) * z)).floor() as usize).max(4);
        let joins: Vec<(usize, usize)> = t.joins.iter().copied().filter(|(a, b)| a != b && *a < t.boxes.len() && *b < t.boxes.len()).collect();
        let mut mark = mix(abreast as u64, (z * 64.0) as u64);
        for (m, (b, f)) in marks.iter().zip(t.boxes.iter().zip(&folded)) {
            mark = mix(mark, mix(*m, b.row as u64 * 2 + *f as u64));
        }
        for (a, b) in &joins {
            mark = mix(mark, (*a as u64) << 32 | *b as u64);
        }

        let near = t.boxes.iter().position(|b| b.near);
        let grown = self.memory.trees.entry(id).or_default();
        if grown.mark != mark {
            let first = grown.plan.at.is_empty();
            let rows: Vec<usize> = t.boxes.iter().map(|b| b.row).collect();
            grown.plan = plan(&rows, t.rows.len(), &joins, &folded, abreast, z);
            grown.mark = mark;
            grown.most = most(grown.plan.size, view);
            // It opens where something is within reach, and not at 1750 for ever.
            let start = near.filter(|_| first).and_then(|n| grown.plan.at[n]).map(|p| [p[0] - view.w * 0.5 + BOX[0] * z * 0.5, p[1] - view.h * 0.4]);
            let to = start.unwrap_or(grown.pushed);
            grown.push(to);
        }
        grown.most = most(grown.plan.size, view);
        let to = grown.pushed;
        grown.push(to);
        let pushed = grown.pushed;
        let plan = std::mem::take(&mut grown.plan);

        self.pen.clip(at);
        self.zone(id, at, Does::Carpet { id }, None);
        // A tree narrower than its place stands in the middle of it.
        let aside = ((view.w - plan.size[0]) / 2.0).max(0.0);
        let corner = [view.x + aside - pushed[0], view.y - pushed[1]];
        self.year_rows(&t.rows, &plan.rows, corner[1], at, years);

        self.pen.clip(view);
        let size = [BOX[0] * z, BOX[1] * z];
        let place = |n: usize| plan.at[n].map(|p| rect(corner[0] + p[0], corner[1] + p[1], size[0], size[1]));
        let on = (0..t.boxes.len()).find(|n| place(*n).is_some_and(|r| self.pointed_at(r)));
        let kin = on.map(|n| kin(n, t.boxes.len(), &joins));
        for lit in [false, true] {
            for (a, b) in &joins {
                let is_lit = kin.as_ref().is_some_and(|k| k[*a] && k[*b]);
                let (Some(from), Some(to)) = (place(*a), place(*b)) else { continue };
                if is_lit == lit {
                    self.join(from, to, lit, kin.is_some());
                }
            }
        }
        for (n, b) in t.boxes.iter().enumerate() {
            let Some(r) = place(n).filter(|r| self.pen.sees(*r)) else { continue };
            self.tree_box(b, r, marks[n], on == Some(n), kin.as_ref().is_some_and(|k| !k[n]));
            let followers = joins.iter().filter(|j| j.0 == n).count();
            if followers > 0 {
                self.tree_fold(mix(marks[n], 1), folded[n], plan.hides[n], r);
            }
        }
        self.pen.unclip();
        self.pen.unclip();
        if let Some(g) = self.memory.trees.get_mut(&id) {
            g.plan = plan;
        }
    }

    /// The years down the side stay in sight while the boxes are pushed about.
    fn year_rows(&mut self, names: &[String], starts: &[f32], top: f32, at: Rect, years: f32) {
        if years <= 0.0 {
            return;
        }
        let z = self.z;
        for (n, name) in names.iter().enumerate() {
            let (Some(start), end) = (starts.get(n), starts.get(n + 1).copied().unwrap_or(f32::INFINITY)) else { continue };
            // A row without a box in it takes no room and is not named.
            if end - start < 1.0 {
                continue;
            }
            let y = top + start;
            self.pen.across(at.x, y - BETWEEN_YEARS * 0.5 * z, at.w, self.pen.hair(), Look::hair());
            // The name of the row one is in the middle of stands at the top.
            let line = TextLook::Faint.line() * z;
            let y = y.max(at.y + 2.0 * z).min(top + end - line - BETWEEN_YEARS * z);
            self.pen.label(name, TextLook::Faint, Look::faint(), rect(at.x + 4.0 * z, y, years - 8.0 * z, line), Side::Left);
        }
    }

    fn join(&mut self, from: Rect, to: Rect, lit: bool, others: bool) {
        let z = self.z;
        let (a, d) = ([from.x + from.w / 2.0, from.y + from.h], [to.x + to.w / 2.0, to.y]);
        let bounds = crate::look::around(rect(a[0], a[1], 1.0, 1.0), rect(d[0], d[1], 1.0, 1.0));
        if !self.pen.sees(bounds) {
            return;
        }
        // Even where one stands beside or above what it needs, the line leaves downwards and
        // arrives from above.
        let reach = ((d[1] - a[1]) * 0.5).max(16.0 * z);
        let steps = if (a[0] - d[0]).abs() < 1.0 && d[1] > a[1] { 1 } else { 14 };
        let points = (0..=steps).map(|i| bend(a, [a[0], a[1] + reach], [d[0], d[1] - reach], d, i as f32 / steps as f32)).collect();
        let ink = if lit { Look::navy() } else if others { with_alpha(Look::edge(), 0.45) } else { Look::edge() };
        self.pen.line(points, if lit { 1.8 * z } else { 1.2 * z }, ink);
    }

    fn tree_box(&mut self, b: &TreeBox<Act>, r: Rect, id: u64, on: bool, aside: bool) {
        let z = self.z;
        self.press(id, &b.act);
        let pale = self.pen.pale;
        let round = 6.0 * z;
        // The paper of a pale box is as solid as that of any other, or the lines behind it would
        // run through its name.
        self.pen.fill(r, Look::cream(), round);
        self.pen.pale = pale * if b.faint { 0.6 } else { 1.0 } * if aside { 0.45 } else { 1.0 };
        // What is known fills the box from the left, by the share of towns that know it.
        let share = if b.fill.is_finite() { b.fill.clamp(0.0, 1.0) } else { 0.0 };
        if share > 0.01 {
            self.pen.clip(rect(r.x, r.y, r.w * share, r.h));
            self.pen.fill(r, blend(Look::tan(), Look::tan_warm(), 0.6), round);
            self.pen.unclip();
        }
        let (wide, edge) = if on { (1.6 * z, Look::navy()) } else if b.near { (1.6 * z, Look::orange()) } else { (self.pen.hair().max(z), Look::edge()) };
        self.pen.frame(r, with_alpha(Look::cream(), 0.0), round, wide, edge);
        let mut x = r.x + 8.0 * z;
        if let Some(icon) = b.icon {
            let s = 20.0 * z;
            self.icon(icon, rect(x, r.y + (r.h - s) / 2.0, s, s), Look::brown());
            x += s + 6.0 * z;
        }
        let w = r.x + r.w - 3.0 * z - x;
        let look = if self.pen.wide(&b.text, TextLook::Body) > w { TextLook::Small } else { TextLook::Body };
        if b.under.is_empty() {
            self.pen.label(&b.text, look, Look::brown(), rect(x, r.y, w, r.h), Side::Left);
        } else {
            self.pen.label(&b.text, look, Look::brown(), rect(x, r.y + 4.0 * z, w, 19.0 * z), Side::Left);
            self.pen.label(&b.under, TextLook::Small, if b.near { Look::place() } else { Look::faint() }, rect(x, r.y + 23.0 * z, w, 16.0 * z), Side::Left);
        }
        self.pen.pale = pale;
        self.reached(id, r);
        self.zone(id, r, Does::Press, b.tip.as_ref());
        if let Some((act, tip)) = &b.change { self.changeable(Some(act), tip, r, id); }
    }

    /// The small round handle under a box: a minus, or how many hang hidden behind it.
    fn tree_fold(&mut self, id: u64, folded: bool, hides: usize, r: Rect) {
        let z = self.z;
        let hot = self.is_hot(id);
        let text = if folded { format!("+{hides}") } else { "−".to_string() };
        let wide = if folded { self.pen.wide(&text, TextLook::Small) + 9.0 * z } else { 14.0 * z };
        let high = 14.0 * z;
        let on = rect(r.x + r.w - wide - 6.0 * z, r.y + r.h - high * 0.5, wide, high);
        self.pen.frame(on, if hot { Look::tan_warm() } else { Look::cream() }, high / 2.0, self.pen.hair(), Look::edge());
        self.pen.label(&text, TextLook::Small, if folded { Look::place() } else { Look::faint() }, on, Side::Middle);
        self.zone(id, on, Does::Fold { id, open: !folded }, None);
    }
}

fn most(size: [f32; 2], view: Rect) -> [f32; 2] { [(size[0] - view.w).max(0.0), (size[1] - view.h).max(0.0)] }

/// A box, all it rests on and all that rests on it.
fn kin(n: usize, many: usize, joins: &[(usize, usize)]) -> Vec<bool> {
    let mut out = vec![false; many];
    out[n] = true;
    for up in [true, false] {
        let mut seen = vec![false; many];
        seen[n] = true;
        let mut todo = vec![n];
        while let Some(at) = todo.pop() {
            for (a, b) in joins {
                let (here, there) = if up { (*b, *a) } else { (*a, *b) };
                if here == at && !seen[there] {
                    seen[there] = true;
                    out[there] = true;
                    todo.push(there);
                }
            }
        }
    }
    out
}

/// Works out where every box stands. Boxes of one row that hang from each other stand below
/// one another within the row. Then each row is ordered by where its boxes' neighbours
/// stand, down and up again some times over, which takes out most of the crossings.
fn plan(rows: &[usize], many_rows: usize, joins: &[(usize, usize)], folded: &[bool], abreast: usize, z: f32) -> Plan {
    let n = rows.len();
    let mut above: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (a, b) in joins {
        above[*b].push(*a);
        below[*a].push(*b);
    }
    let hidden = hidden_by(folded, &above, n);

    // The step within the row. The number of rounds is bounded, for a ring of ideas that wait
    // for one another would otherwise never come to rest.
    let mut step = vec![0usize; n];
    for _ in 0..8 {
        let mut moved = false;
        for (a, b) in joins {
            if rows[*a] == rows[*b] && !hidden[*a] && step[*b] < step[*a] + 1 && step[*a] < 8 {
                step[*b] = step[*a] + 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    let mut levels: std::collections::BTreeMap<(usize, usize), Vec<usize>> = Default::default();
    for i in (0..n).filter(|i| !hidden[*i]) {
        levels.entry((rows[i], step[i])).or_default().push(i);
    }

    let pitch = (BOX[0] + BESIDE) * z;
    let mut x = vec![0.0f32; n];
    let mut line_of = vec![0usize; n];
    for level in levels.values() {
        let lines = level.len().div_ceil(abreast);
        for (i, b) in level.iter().enumerate() {
            x[*b] = (i as f32 - (level.len() - 1) as f32 / 2.0) * pitch / lines as f32;
        }
    }
    // No row is wider than the widest that can be seen at once.
    let far = (abreast.max(1) - 1) as f32 / 2.0 * pitch;
    let mut arrange = |level: &mut Vec<usize>, x: &mut Vec<f32>, kin: &[Vec<usize>]| {
        let wanted: Vec<f32> = level
            .iter()
            .map(|b| {
                let near: Vec<f32> = kin[*b].iter().filter(|k| !hidden[**k]).map(|k| x[*k]).collect();
                if near.is_empty() { x[*b] } else { near.iter().sum::<f32>() / near.len() as f32 }
            })
            .collect();
        let mut order: Vec<usize> = (0..level.len()).collect();
        order.sort_by(|a, b| wanted[*a].total_cmp(&wanted[*b]).then(level[*a].cmp(&level[*b])));
        // A row with more boxes than can stand abreast takes several lines, laid like bricks: a
        // box keeps its place from left to right, and stands a little lower than its neighbour.
        let lines = level.len().div_ceil(abreast);
        for line in 0..lines {
            let mine: Vec<usize> = order.iter().copied().skip(line).step_by(lines).collect();
            let wish: Vec<f32> = mine.iter().map(|i| wanted[*i]).collect();
            for (i, at) in mine.iter().zip(spread(&wish, pitch, -far, far)) {
                x[level[*i]] = at;
                line_of[level[*i]] = line;
            }
        }
        *level = order.iter().map(|i| level[*i]).collect();
    };
    let mut lists: Vec<Vec<usize>> = levels.values().cloned().collect();
    for _ in 0..6 {
        for level in lists.iter_mut() {
            arrange(level, &mut x, &above);
        }
        for level in lists.iter_mut().rev() {
            arrange(level, &mut x, &below);
        }
    }
    for level in lists.iter_mut() {
        arrange(level, &mut x, &above);
    }

    // From the top down: rows, steps in rows, lines in steps.
    let mut at = vec![None; n];
    let mut starts = Vec::with_capacity(many_rows + 1);
    let mut y = BETWEEN_YEARS * z;
    let down = (BOX[1] + BELOW) * z;
    let left = (0..n).filter(|i| !hidden[*i]).map(|i| x[i]).fold(f32::INFINITY, f32::min);
    let right = (0..n).filter(|i| !hidden[*i]).map(|i| x[i]).fold(f32::NEG_INFINITY, f32::max);
    let side = 8.0 * z;
    let last_row = rows.iter().copied().max().map_or(0, |r| r + 1).max(many_rows);
    let mut each = levels.keys().zip(&lists).peekable();
    for row in 0..last_row {
        starts.push(y);
        let mut any = false;
        while let Some((_, level)) = each.next_if(|((r, _), _)| *r == row) {
            any = true;
            let lines = level.len().div_ceil(abreast);
            for b in level {
                at[*b] = Some([x[*b] - left + side, y + line_of[*b] as f32 * down]);
            }
            y += lines as f32 * down;
        }
        if any {
            y += BETWEEN_YEARS * z;
        }
    }
    starts.push(y);
    let hides = (0..n)
        .map(|i| {
            if !folded[i] || hidden[i] {
                return 0;
            }
            // What would come into sight if this one alone were opened.
            let mut open = folded.to_vec();
            open[i] = false;
            let then = hidden_by(&open, &above, n);
            (0..n).filter(|b| hidden[*b] && !then[*b]).count()
        })
        .collect();
    let wide = if left <= right { right - left + BOX[0] * z + 2.0 * side } else { 0.0 };
    Plan { at, rows: starts, size: [wide, y], hides }
}

/// A box is hidden when everything it hangs from is folded or hidden itself.
fn hidden_by(folded: &[bool], above: &[Vec<usize>], n: usize) -> Vec<bool> {
    let mut hidden = vec![false; n];
    loop {
        let mut moved = false;
        for i in 0..n {
            if !hidden[i] && !above[i].is_empty() && above[i].iter().all(|a| folded[*a] || hidden[*a]) {
                hidden[i] = true;
                moved = true;
            }
        }
        if !moved {
            return hidden;
        }
    }
}
