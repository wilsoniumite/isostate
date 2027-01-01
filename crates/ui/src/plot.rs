//! Drawing a graph over time, after every rule of design page 19.
//!
//! Lines are named at their ends, and the names never lie on one another. Amounts start at
//! nought, and long growth can be drawn by ratio. A gap in what is known is a gap in the
//! line. The ticks of edits and great events stand on every graph. The scale has round ends
//! and glides to new ones, so that nothing jumps while the years run.

use crate::graph::{Graph, GraphLine, Tick};
use crate::hand::{Does, Wish};
use crate::inside::{Glide, Show};
use crate::look::{Look, blend, grown, rect, with_alpha};
use crate::pen::{Point, Side};
use crate::scale::{Marks, Scale, day_marks, scale_for};
use crate::spread::spread;
use crate::stack;
use crate::TextLook;
use base::{Day, Unit};
use draw::{Rect, Rgba};

/// So many lines are read out beside the pointer.
const READ_OUT: usize = 8;

/// Where the lines lie and what a point in it means.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Field { pub at: Rect, pub from: i32, pub to: i32, pub scale: Scale }

impl Field {
    pub(crate) fn x(&self, day: Day) -> f32 { self.at.x + self.at.w * (day.0 - self.from) as f32 / (self.to - self.from).max(1) as f32 }
    pub(crate) fn y(&self, value: f32) -> f32 { self.at.y + self.at.h * (1.0 - self.scale.share(value)) }
    fn day(&self, x: f32) -> Day {
        let share = ((x - self.at.x) / self.at.w.max(1.0)).clamp(0.0, 1.0) as f64;
        Day((self.from as f64 + share * (self.to - self.from) as f64).round() as i32)
    }
    /// The points that lie in the stretch of time shown, and one more on either side, so that
    /// a line runs on to the edge.
    pub(crate) fn within<'p, T>(&self, points: &'p [T], day: impl Fn(&T) -> Day) -> &'p [T] {
        let first = points.partition_point(|p| day(p).0 < self.from).saturating_sub(1);
        let last = (points.partition_point(|p| day(p).0 <= self.to) + 1).min(points.len());
        &points[first.min(last)..last]
    }
}

impl<Act: Clone> Show<'_, Act> {
    pub(crate) fn graph(&mut self, g: &Graph, at: Rect, id: u64, pick: Option<fn(Day) -> Act>) {
        let z = self.z;
        if at.w < 12.0 || at.h < 8.0 {
            return;
        }
        let known = |p: &&(Day, Option<f32>)| p.1.is_some();
        let first = g.from.or_else(|| g.lines.iter().filter_map(|l| l.points.iter().find(known)).map(|p| p.0).min());
        let last = g.to.or_else(|| g.lines.iter().filter_map(|l| l.points.iter().rev().find(known)).map(|p| p.0).max());
        let (Some(first), Some(last)) = (first, last) else {
            self.pen.label(self.words.find("ui.graph.nothing").unwrap_or("–"), TextLook::Small, Look::faint(), at, Side::Middle);
            return;
        };
        let (from, to) = (first.0, last.0.max(first.0 + 30));
        let unit = if g.stacked { Unit::Share } else { g.unit.unwrap_or(Unit::Ratio) };
        let line_high = TextLook::Small.line() * z;
        // A line in the cell of a table has no room for any words at all.
        let bare = at.h < 2.4 * line_high;

        // How high the scale reaches.
        let whole = Field { at, from, to, scale: Scale::UNIT };
        let ends = if g.stacked { Some((0.0, 1.0)) } else { ends_of(g, &whole, 0).or_else(|| if g.right.is_empty() { None } else { Some((0.0, 1.0)) }) };
        let Some((lo, hi)) = ends else {
            self.pen.label(self.words.find("ui.graph.nothing").unwrap_or("–"), TextLook::Small, Look::faint(), at, Side::Middle);
            return;
        };
        let hi = if g.stacked { hi } else { held_down(g, &whole, 0, g.from_nought, hi) };
        let (aim, marks) = scale_for(lo, hi, g.by_ratio && !g.stacked, g.from_nought || g.stacked, g.small, at.h / (30.0 * z));
        let scale = self.glide(id, aim);
        // The scales at the right, each with its numbers in the ink of its first line.
        let right: Vec<(Scale, Vec<(f32, String)>, Rgba, Unit)> = if bare || g.stacked { Vec::new() } else {
            (1..=g.right.len()).map(|n| {
                let of = g.right[n - 1];
                let (lo, hi) = ends_of(g, &whole, n).unwrap_or((0.0, 1.0));
                let hi = held_down(g, &whole, n, of.from_nought, hi);
                let (aim, marks) = scale_for(lo, hi, g.by_ratio, of.from_nought, g.small, at.h / (30.0 * z));
                let ink = g.lines.iter().enumerate().find(|(i, _)| on_scale(g, *i) == n).map_or(Look::faint(), |(_, l)| l.colour);
                (self.glide(id ^ (n as u64) << 56, aim), self.scale_words(&marks, of.unit), ink, of.unit)
            }).collect()
        };

        // Room for the numbers on the left, the names on the right and the years below.
        let mut plot = at;
        let numbers = if bare { Vec::new() } else { self.scale_words(&marks, unit) };
        let left = numbers.iter().map(|n| self.pen.wide(&n.1, TextLook::Faint)).fold(0.0, f32::max);
        if left > 0.0 {
            plot.x += left + 6.0 * z;
            plot.w -= left + 6.0 * z;
        }
        // One line under its own term needs no name.
        let alone = g.small && g.lines.iter().filter(|l| !l.faint).count() < 2;
        let named = !bare && !alone && right.is_empty() && g.lines.iter().any(|l| !l.name.is_empty());
        let names = if named {
            let widest = g.lines.iter().map(|l| self.pen.wide(&l.name, TextLook::Small)).fold(0.0, f32::max);
            (widest + 2.0).min(at.w * 0.34)
        } else {
            0.0
        };
        plot.w -= if named { names + 9.0 * z } else { 3.0 * z };
        let widths: Vec<f32> = right.iter().map(|r| r.1.iter().map(|n| self.pen.wide(&n.1, TextLook::Faint)).fold(0.0, f32::max) + 8.0 * z).collect();
        plot.w -= widths.iter().sum::<f32>();
        if !bare {
            plot.h -= line_high;
            // Half a line above, for the number at the very top, or a strip for the ticks.
            let head = if g.ticks.is_empty() { line_high * 0.4 } else { 10.0 * z };
            plot.y += head;
            plot.h -= head;
        }
        if plot.w < 10.0 || plot.h < 5.0 {
            return;
        }
        let f = Field { at: plot, from, to, scale };
        // On which field each line lies: the same place, by another scale.
        let mut fields = vec![f];
        fields.extend(right.iter().map(|r| Field { scale: r.0, ..f }));
        let of_line = |n: usize| fields[on_scale(g, n).min(fields.len() - 1)];

        for (a, b) in &g.bands {
            let (x0, x1) = (f.x(Day(a.0.clamp(from, to))), f.x(Day(b.0.clamp(from, to))));
            if x1 > x0 { self.pen.fill(rect(x0, plot.y, x1 - x0, plot.h), with_alpha(Look::faint(), 0.16), 0.0); }
        }
        let mut x = plot.x + plot.w;
        for ((_, marks, ink, _), (field, wide)) in right.iter().zip(fields[1..].iter().zip(&widths)) {
            for (value, text) in marks {
                let y = field.y(*value);
                if y < plot.y - 1.0 || y > plot.y + plot.h + 1.0 { continue; }
                self.pen.label(text, TextLook::Faint, blend(*ink, Look::brown(), 0.3), rect(x + 6.0 * z, y - line_high / 2.0, wide - 6.0 * z, line_high), Side::Left);
            }
            x += wide;
        }
        for (value, text) in &numbers {
            let y = f.y(*value);
            if y < plot.y - 1.0 || y > plot.y + plot.h + 1.0 {
                continue;
            }
            if !g.small {
                self.pen.across(plot.x, y, plot.w, self.pen.hair(), Look::hair());
            }
            self.pen.label(text, TextLook::Faint, Look::faint(), rect(at.x, y - line_high / 2.0, left, line_high), Side::Right);
        }
        if !bare {
            self.years_below(&f, g.small, line_high, at.x + at.w);
        }
        self.ticks_above(&g.ticks, &f, at.y);

        self.pen.clip(grown(plot, 1.5 * z));
        if let Some(now) = g.now {
            if now.0 >= from && now.0 <= to {
                self.pen.upright(f.x(now), plot.y, plot.h, z.max(self.pen.hair()), with_alpha(Look::navy(), 0.55));
            }
        }
        if let Some(shade) = &g.shade {
            let some = f.within(&shade.points, |p| p.0);
            let step = (some.len() / (plot.w * 2.0).max(1.0) as usize).max(1);
            let upper = some.iter().step_by(step).map(|p| [f.x(p.0), f.y(p.2)]).collect();
            let lower = some.iter().step_by(step).map(|p| [f.x(p.0), f.y(p.1)]).collect();
            // A full ink is thinned; one that comes thin already is taken as it is.
            let ink = if shade.colour[3] > 0.6 { with_alpha(shade.colour, 0.2) } else { shade.colour };
            self.pen.band(upper, lower, ink);
        }
        let mut ends: Vec<End> = Vec::new();
        if g.stacked {
            ends = self.stacked(g, &f);
        } else {
            // What is faint lies behind what is not.
            for faint in [true, false] {
                for (n, l) in g.lines.iter().enumerate().filter(|(_, l)| l.faint == faint) { self.trace(l, &of_line(n)); }
            }
            for l in &g.lines {
                if let Some((x, y)) = end_of(l, &f) {
                    ends.push(End { name: l.name.clone(), ink: l.colour, faint: l.faint, x, y });
                }
            }
        }
        if let Some(now) = g.now.filter(|_| !g.stacked) {
            for (n, l) in g.lines.iter().enumerate().filter(|(_, l)| !l.faint) {
                if let Some(v) = value_at(l, now) {
                    self.pen.disc([f.x(now), of_line(n).y(v)], 5.0 * z, l.colour);
                }
            }
        }
        if !g.stacked && !bare {
            let units: Vec<Unit> = std::iter::once(unit).chain(right.iter().map(|r| r.3)).collect();
            self.over_the_top(g, &fields, &units, line_high);
        }
        self.pen.unclip();

        if named {
            self.names(ends, &f, names, line_high);
        }
        if let (Some(Wish::To(day)), Some(pick)) = (self.wish(id), pick) {
            self.acts.push(pick(Day(day as i32)));
        }
        // A little beyond the lines, so that the last year is easy to hit.
        let feels = grown(plot, 4.0 * z);
        self.zone(id, feels, if pick.is_some() { Does::Year { from, to, x: plot.x, w: plot.w } } else { Does::Tells }, None);
        if !bare && self.pointed_at(feels) {
            let units: Vec<Unit> = std::iter::once(unit).chain(right.iter().map(|r| r.3)).collect();
            self.read_out(g, &fields, &units, line_high);
        }
    }

    /// Lets the ends of a scale glide to where they should be.
    fn glide(&mut self, id: u64, aim: Scale) -> Scale {
        let picture = self.picture;
        let t = 1.0 - (-9.0 * self.seconds).exp();
        let g = self.memory.glides.entry(id).or_insert(Glide { ends: [aim.lo, aim.hi], seen: picture });
        // A graph that was not there a moment ago begins where it belongs.
        let fresh = g.seen + 1 < picture || (aim.ratio && g.ends[0] <= 0.0);
        g.seen = picture;
        let mut now = Scale { lo: g.ends[0], hi: g.ends[1], ..aim };
        let off = (aim.share(now.lo) - 0.0).abs().max((aim.share(now.hi) - 1.0).abs());
        // A leap of the whole scale, as when another good is chosen, is not a drift.
        if fresh || !off.is_finite() || !(0.002..=4.0).contains(&off) {
            now = aim;
        } else {
            now.lo = aim.between(now.lo, aim.lo, t);
            now.hi = aim.between(now.hi, aim.hi, t);
            self.again = true;
        }
        g.ends = [now.lo, now.hi];
        now
    }

    fn scale_words(&self, marks: &Marks, unit: Unit) -> Vec<(f32, String)> {
        let top = marks.at.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        // The wages of 1750 are pence, and are written in pence all the way up.
        if unit == Unit::PoundsAnHour && top < 0.0995 {
            return marks.at.iter().map(|v| (*v, if *v == top { self.words.number(*v as f64, unit) } else { format!("{}p", self.words.bare(*v as f64 * 100.0, Unit::OfGood)) })).collect();
        }
        marks.at.iter().map(|v| (*v, self.words.on_a_scale(*v as f64, unit, marks.step as f64, *v == top))).collect()
    }

    /// `edge` is where the room of the graph ends at the right, beyond the names.
    fn years_below(&mut self, f: &Field, small: bool, high: f32, edge: f32) {
        let z = self.z;
        let y = f.at.y + f.at.h + z;
        if small {
            // The first and the last year say enough under a small graph.
            let half = rect(f.at.x, y, f.at.w / 2.0, high);
            let (a, b) = (Day(f.from), Day(f.to));
            let short = b.0 - a.0 < 3 * 365;
            let say = |d: Day| if short { self.words.date(d) } else { d.year().to_string() };
            let (a, b) = (say(a), say(b));
            self.pen.label(&a, TextLook::Faint, Look::faint(), half, Side::Left);
            self.pen.label(&b, TextLook::Faint, Look::faint(), rect(half.x + half.w, y, half.w, high), Side::Right);
            return;
        }
        let (days, months) = day_marks(Day(f.from), Day(f.to), f.at.w / z);
        self.pen.across(f.at.x, f.at.y + f.at.h, f.at.w, self.pen.hair(), Look::edge());
        // The first one is pushed in from the edge, and may then reach into the second.
        let mut free = f32::NEG_INFINITY;
        for day in days {
            let x = f.x(day);
            let text = if months { self.words.date(day) } else { day.year().to_string() };
            let wide = self.pen.wide(&text, TextLook::Faint);
            self.pen.upright(x, f.at.y + f.at.h, 3.0 * z, self.pen.hair(), Look::edge());
            let from = (x - wide / 2.0).max(f.at.x - 4.0 * z).min(edge - wide);
            if from < free { continue; }
            free = from + wide + 6.0 * z;
            self.pen.label(&text, TextLook::Faint, Look::faint(), rect(from, y, wide + 1.0, high), Side::Left);
        }
    }

    /// Edits and great events, as strokes above the lines. An edit is orange and longer, so
    /// that the two can be told apart without their colours.
    fn ticks_above(&mut self, ticks: &[Tick], f: &Field, top: f32) {
        let z = self.z;
        for edit in [false, true] {
            // Ticks that fall on the same spot are drawn once.
            let mut last = f32::NEG_INFINITY;
            for t in ticks.iter().filter(|t| t.edit == edit && t.day.0 >= f.from && t.day.0 <= f.to) {
                let x = f.x(t.day);
                if (x - last).abs() < 1.0 {
                    continue;
                }
                last = x;
                let long = if edit { 9.0 * z } else { 6.0 * z };
                self.pen.upright(x - 0.75 * z, top, long, 1.5 * z, if edit { Look::orange() } else { Look::kind(6) });
                if edit {
                    self.pen.upright(x, top + long, (f.at.y + f.at.h - top - long).max(0.0), self.pen.hair(), with_alpha(Look::orange(), 0.35));
                }
            }
        }
    }

    /// One line, broken where nothing is known.
    fn trace(&mut self, l: &GraphLine, f: &Field) {
        let z = self.z;
        let usual = if l.faint { 1.3 } else { 1.8 };
        let wide = z * if l.wide > 0.0 { l.wide } else { usual };
        let ink = if l.faint && l.colour[3] > 0.8 { with_alpha(l.colour, 0.4) } else { l.colour };
        for run in runs(&l.points, f, 1.0 / self.pen.hair()) {
            if let [only] = run[..] {
                // Known in one year alone: a dot, for a line needs two.
                self.pen.disc(only, wide * 1.8, ink);
            } else {
                self.pen.dashed(run, wide, ink, if l.dashed { 5.0 * z } else { 0.0 });
            }
        }
    }

    /// An arrow where a line runs out at the top, with how high it goes there.
    fn over_the_top(&mut self, g: &Graph, fields: &[Field], units: &[Unit], high: f32) {
        let z = self.z;
        let mut taken: Vec<(f32, f32)> = Vec::new();
        for (n, l) in g.lines.iter().enumerate().filter(|(_, l)| !l.faint && !l.dashed) {
            let on = on_scale(g, n).min(fields.len() - 1);
            let f = &fields[on];
            let peak = f.within(&l.points, |p| p.0).iter().filter_map(|p| p.1.map(|v| (p.0, v))).filter(|p| p.0.0 >= f.from && p.0.0 <= f.to).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
            // The scale may still be gliding: only what is well above it runs out.
            let Some((day, v)) = peak.filter(|p| p.1 > f.scale.hi * 1.02) else { continue };
            let x = f.x(day);
            let text = self.words.short(v as f64, units[on]);
            let wide = self.pen.wide(&text, TextLook::Faint) + 9.0 * z;
            let left = x + wide + 4.0 * z > f.at.x + f.at.w;
            let (from, to) = if left { (x - wide - 4.0 * z, x + 4.0 * z) } else { (x - 4.0 * z, x + wide + 4.0 * z) };
            let ink = blend(l.colour, Look::brown(), 0.3);
            self.pen.wedge([x, f.at.y + 5.0 * z], 5.0 * z, Point::Up, ink);
            if g.small || taken.iter().any(|t| from < t.1 && to > t.0) { continue; }
            taken.push((from, to));
            let place = if left { rect(from, f.at.y, wide - 5.0 * z, high) } else { rect(x + 9.0 * z, f.at.y, wide, high) };
            self.pen.label(&text, TextLook::Faint, ink, place, if left { Side::Right } else { Side::Left });
        }
    }

    /// Writes the names at the ends of their lines, moved apart where the lines end close
    /// together, each joined to its line where it had to move far.
    fn names(&mut self, mut ends: Vec<End>, f: &Field, wide: f32, high: f32) {
        let z = self.z;
        ends.retain(|e| !e.name.is_empty());
        // With more names than fit, those of the faint lines go first, and then the last ones.
        let fit = ((f.at.h + high) / (high * 0.86)).floor().max(1.0) as usize;
        if ends.len() > fit {
            ends.sort_by_key(|e| e.faint);
            ends.truncate(fit);
        }
        let wanted: Vec<f32> = ends.iter().map(|e| e.y).collect();
        let ys = spread(&wanted, high * 0.86, f.at.y, f.at.y + f.at.h);
        let right = f.at.x + f.at.w;
        for (e, y) in ends.iter().zip(ys) {
            // Darker than the line itself: thin letters need more ink than a stroke does.
            let ink = if e.faint { Look::faint() } else { blend(e.ink, Look::brown(), 0.3) };
            let x = right + 8.0 * z;
            if (y - e.y).abs() > 3.0 * z && (right - e.x).abs() < 6.0 * z {
                self.pen.line(vec![[right + 1.5 * z, e.y], [x - 1.5 * z, y]], self.pen.hair().max(0.8 * z), with_alpha(ink, 0.5));
            }
            self.pen.label(&e.name, TextLook::Small, ink, rect(x, y - high / 2.0, wide, high), Side::Left);
        }
    }

    /// Shares of a whole laid on one another. Gives back where each name belongs: in the
    /// middle of its band, at the last year.
    fn stacked(&mut self, g: &Graph, f: &Field) -> Vec<End> {
        let whole = stack::lay(&g.lines, f);
        for band in whole.bands {
            let l = &g.lines[band.line];
            let paper = blend(l.colour, Look::cream(), if l.faint { 0.6 } else { 0.18 });
            // A hair of paper between the bands, because colours alone tell nothing apart.
            let edge = band.upper.clone();
            self.pen.band(band.upper, band.lower, paper);
            self.pen.line(edge, self.pen.hair().max(0.8 * self.z), Look::cream());
        }
        whole
            .last
            .into_iter()
            .enumerate()
            .filter(|(_, l)| l.is_some_and(|(lo, hi)| hi - lo > 0.012))
            .filter_map(|(n, l)| l.map(|(lo, hi)| (n, (lo + hi) / 2.0)))
            .map(|(n, middle)| End { name: g.lines[n].name.clone(), ink: g.lines[n].colour, faint: g.lines[n].faint, x: f.at.x + f.at.w, y: f.y(middle) })
            .collect()
    }

    /// What every line says in the year under the pointer.
    fn read_out(&mut self, g: &Graph, fields: &[Field], units: &[Unit], high: f32) {
        let z = self.z;
        let f = &fields[0];
        let of_line = |n: usize| on_scale(g, n).min(fields.len() - 1);
        let Some(p) = self.hand.at else { return };
        // The nearest day on which something is known.
        let wanted = f.day(p[0]);
        let nearest = g
            .lines
            .iter()
            .filter_map(|l| {
                let i = l.points.partition_point(|q| q.0 < wanted);
                let near = |i: usize| l.points.get(i).filter(|q| q.1.is_some() && q.0.0 >= f.from && q.0.0 <= f.to).map(|q| q.0);
                [near(i), i.checked_sub(1).and_then(near)].into_iter().flatten().min_by_key(|d| (d.0 - wanted.0).abs())
            })
            .min_by_key(|d| (d.0 - wanted.0).abs());
        let Some(day) = nearest else { return };
        let x = f.x(day);
        self.pen.upright(x, f.at.y, f.at.h, self.pen.hair(), Look::faint());

        let shares = g.stacked.then(|| stack::shares_at(&g.lines, day));
        let mut said: Vec<(Rgba, String, String, f32)> = Vec::new();
        for (n, l) in g.lines.iter().enumerate().filter(|(_, l)| !l.faint) {
            let value = match &shares {
                Some(s) => s[n],
                None => value_at(l, day),
            };
            let Some(v) = value else { continue };
            if !g.stacked && v <= fields[of_line(n)].scale.hi {
                self.pen.disc([x, fields[of_line(n)].y(v)], 5.0 * z, l.colour);
            }
            said.push((l.colour, l.name.clone(), self.words.number(v as f64, units[of_line(n)]), v));
        }
        if said.len() > READ_OUT {
            // The largest ones, in their old order.
            let mut largest: Vec<f32> = said.iter().map(|s| s.3).collect();
            largest.sort_by(|a, b| b.total_cmp(a));
            let least = largest[READ_OUT - 1];
            said.retain(|s| s.3 >= least);
            said.truncate(READ_OUT);
        }
        let events: Vec<&Tick> = g.ticks.iter().filter(|t| !t.what.is_empty() && (f.x(t.day) - x).abs() < 4.0 * z).take(3).collect();

        // Points a year apart are the figures of a year, and the month would be a lie.
        let yearly = g.lines.iter().any(|l| {
            let i = l.points.partition_point(|q| q.0 < day);
            let next = l.points.get(i + 1).or_else(|| i.checked_sub(1).and_then(|i| l.points.get(i)));
            next.is_some_and(|q| (q.0.0 - day.0).abs() > 300)
        });
        let head = if yearly { day.year().to_string() } else { self.words.date(day) };
        let mut wide = self.pen.wide(&head, TextLook::Small);
        for (_, name, value, _) in &said {
            wide = wide.max(self.pen.wide(name, TextLook::Small) + self.pen.wide(value, TextLook::Small) + 24.0 * z);
        }
        for t in &events {
            wide = wide.max(self.pen.wide(&t.what, TextLook::Small) + 12.0 * z);
        }
        let pad = 6.0 * z;
        let wide = (wide + 2.0 * pad).min((f.at.w * 0.7).max(120.0 * z));
        let tall = high * (1 + said.len() + events.len()) as f32 + 2.0 * pad;
        // On the side with more room, so that it does not lie on what one is looking at.
        let left = if x > f.at.x + f.at.w * 0.5 { x - wide - 8.0 * z } else { x + 8.0 * z };
        let top = f.at.y.min(self.window[1] - tall - 4.0).max(4.0);
        let on = rect(left, top, wide, tall);
        self.pen.frame(on, with_alpha(Look::cream(), 0.95), 5.0 * z, self.pen.hair(), Look::edge());
        let mut y = top + pad;
        let line = |y: f32| rect(left + pad, y, wide - 2.0 * pad, high);
        self.pen.label(&head, TextLook::Small, Look::navy(), line(y), Side::Left);
        for (ink, name, value, _) in &said {
            y += high;
            let l = line(y);
            self.pen.fill(rect(l.x, y + high * 0.5 - 1.5 * z, 8.0 * z, 3.0 * z), *ink, 1.0);
            let number = self.pen.label(value, TextLook::Small, Look::brown(), l, Side::Right);
            self.pen.label(name, TextLook::Small, Look::brown(), rect(l.x + 12.0 * z, y, (number.x - l.x - 16.0 * z).max(1.0), high), Side::Left);
        }
        for t in events {
            y += high;
            let l = line(y);
            self.pen.fill(rect(l.x + 2.0 * z, y + 4.0 * z, 1.5 * z, high - 8.0 * z), if t.edit { Look::orange() } else { Look::kind(6) }, 0.0);
            self.pen.label(&t.what, TextLook::Small, Look::brown(), rect(l.x + 12.0 * z, y, l.w - 12.0 * z, high), Side::Left);
        }
    }
}

/// Where a line ends, for its name.
struct End { name: String, ink: Rgba, faint: bool, x: f32, y: f32 }

fn end_of(l: &GraphLine, f: &Field) -> Option<(f32, f32)> {
    let some = f.within(&l.points, |p| p.0);
    let (day, value) = some.iter().rev().filter(|p| p.0.0 <= f.to).find_map(|p| p.1.filter(|v| f.scale.takes(*v)).map(|v| (p.0, v)))?;
    Some((f.x(day), f.y(value).clamp(f.at.y, f.at.y + f.at.h)))
}

/// What a line says on a day, or on the last day before it, within the year.
pub(crate) fn value_at(l: &GraphLine, day: Day) -> Option<f32> {
    let i = l.points.partition_point(|p| p.0 <= day).checked_sub(1)?;
    let p = l.points[i];
    if day.0 - p.0.0 > 370 { None } else { p.1 }
}

/// Which scale a line stands on, 0 being the one on the left.
fn on_scale(g: &Graph, line: usize) -> usize { g.stands_on.get(line).copied().unwrap_or(0).min(g.right.len()) }

/// The least and the most of everything that is drawn on one scale.
fn ends_of(g: &Graph, f: &Field, scale: usize) -> Option<(f32, f32)> {
    let mut ends: Option<(f32, f32)> = None;
    let mut take = |v: f32| {
        if v.is_finite() && !(g.by_ratio && v <= 0.0) {
            ends = Some(ends.map_or((v, v), |(lo, hi)| (lo.min(v), hi.max(v))));
        }
    };
    for (_, l) in g.lines.iter().enumerate().filter(|(n, _)| on_scale(g, *n) == scale) {
        for p in f.within(&l.points, |p| p.0) {
            if let Some(v) = p.1 {
                take(v);
            }
        }
    }
    // The shade belongs to the picture only where there is a line in it.
    if let Some(s) = g.shade.as_ref().filter(|_| scale == 0) {
        for p in f.within(&s.points, |p| p.0) {
            take(p.1);
            take(p.2);
        }
    }
    ends
}

/// The top of a scale that carries several lines. One of them may run away for a few years, as the price of a thing does
/// that can hardly be had, and would press all the others flat. So the scale reaches no further than twice the height
/// that the highest line keeps below for nineteen years in twenty, and what goes beyond runs out at the top.
///
/// Twice, because a line that has grown to this day is at its highest today: to cut it off there would be to hide what
/// one looks for. And each line by itself, because the largest of eight is above the others all the time.
fn held_down(g: &Graph, f: &Field, scale: usize, from_nought: bool, hi: f32) -> f32 {
    if g.by_ratio || !from_nought { return hi; }
    let usual: Vec<f32> = g.lines.iter().enumerate().filter(|(n, l)| on_scale(g, *n) == scale && !l.faint && !l.dashed).filter_map(|(_, l)| usual_height(f.within(&l.points, |p| p.0))).collect();
    let most = usual.iter().copied().fold(0.0, f32::max);
    if usual.len() < 2 || most <= 0.0 { hi } else { hi.min(most * 2.0) }
}

/// What a line keeps below for nineteen days in twenty. A figure of a year counts for a year, and one of a month for a month.
fn usual_height(points: &[(Day, Option<f32>)]) -> Option<f32> {
    let days = |n: usize| {
        let (a, b) = if n > 0 { (n - 1, n) } else { (0, 1.min(points.len() - 1)) };
        (points[b].0.0 - points[a].0.0).clamp(1, 370) as f32
    };
    let mut all: Vec<(f32, f32)> = points.iter().enumerate().filter_map(|(n, p)| Some((p.1.filter(|v| v.is_finite())?, days(n)))).collect();
    all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let most = all.iter().map(|p| p.1).sum::<f32>() * 0.95;
    let mut so_far = 0.0;
    all.iter().find(|p| { so_far += p.1; so_far >= most }).or(all.last()).map(|p| p.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(values: impl Iterator<Item = f32>) -> GraphLine {
        GraphLine { name: "a".to_string(), points: values.enumerate().map(|(n, v)| (Day(n as i32 * 365), Some(v))).collect(), colour: [0.0; 4], dashed: false, faint: false, wide: 1.0 }
    }
    fn top(lines: Vec<GraphLine>) -> f32 {
        let hi = lines.iter().flat_map(|l| &l.points).filter_map(|p| p.1).fold(0.0, f32::max);
        let f = Field { at: rect(0.0, 0.0, 100.0, 100.0), from: 0, to: 100 * 365, scale: Scale::UNIT };
        held_down(&Graph { lines, ..Graph::default() }, &f, 0, true, hi)
    }

    #[test]
    fn a_line_that_runs_away_presses_no_other_flat() {
        let mad = line((0..100).map(|n| if (70..73).contains(&n) { 600_000.0 } else { 40.0 }));
        assert_eq!(top(vec![mad, line((0..100).map(|_| 30.0))]), 80.0);
    }
    #[test]
    fn a_line_that_grows_to_this_day_is_seen_whole() {
        assert_eq!(top(vec![line((0..100).map(|n| n as f32)), line((0..100).map(|_| 5.0))]), 99.0);
        // Three in a hundred a year, for a hundred years.
        let grown = line((0..100).map(|n| 1.03f32.powi(n)));
        assert_eq!(top(vec![grown.clone(), line((0..100).map(|_| 1.0))]), grown.points[99].1.unwrap());
    }
    #[test]
    fn a_line_by_itself_is_never_cut() {
        assert_eq!(top(vec![line((0..100).map(|n| if n == 70 { 600_000.0 } else { 40.0 }))]), 600_000.0);
    }
}

/// The points of a line on the screen, in pieces between the gaps. Where there are more
/// points than dots, each column of dots gets the least and the most that falls into it, so
/// that no peak is lost.
fn runs(points: &[(Day, Option<f32>)], f: &Field, dots: f32) -> Vec<Vec<[f32; 2]>> {
    let some = f.within(points, |p| p.0);
    let crowded = some.len() as f32 > f.at.w * dots * 2.0;
    let mut out: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut run: Vec<[f32; 2]> = Vec::with_capacity(some.len().min((f.at.w * dots * 2.0) as usize + 2));
    // The column being filled: its number, and its two extremes in the order they came.
    let mut column: Option<(i32, [f32; 2], [f32; 2])> = None;
    let close = |column: &mut Option<(i32, [f32; 2], [f32; 2])>, run: &mut Vec<[f32; 2]>| {
        if let Some((_, a, b)) = column.take() {
            let (first, second) = if a[0] <= b[0] { (a, b) } else { (b, a) };
            run.push(first);
            if second != first {
                run.push(second);
            }
        }
    };
    for (day, value) in some {
        let Some(v) = value.filter(|v| f.scale.takes(*v)) else {
            close(&mut column, &mut run);
            if !run.is_empty() {
                out.push(std::mem::take(&mut run));
            }
            continue;
        };
        let p = [f.x(*day), f.y(v)];
        if !crowded {
            run.push(p);
            continue;
        }
        let n = (p[0] * dots).floor() as i32;
        match &mut column {
            Some((at, high, low)) if *at == n => {
                if p[1] < high[1] { *high = p; }
                if p[1] > low[1] { *low = p; }
            }
            _ => {
                close(&mut column, &mut run);
                column = Some((n, p, p));
            }
        }
    }
    close(&mut column, &mut run);
    if !run.is_empty() {
        out.push(run);
    }
    out
}
