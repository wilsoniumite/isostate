//! The pen: what every part of the toolkit draws with. It keeps to what can be seen, so
//! nobody else has to ask.

use crate::TextLook;
use crate::letters::{Fit, Letters};
use crate::look::{rect, shared, with_alpha};
use crate::reading::Written;
use draw::{Rect, Rgba, Shape, Sheet};

/// Where a text lies in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side { Left, Middle, Right }

pub(crate) struct Pen<'a> {
    pub sheet: &'a mut Sheet,
    pub letters: &'a mut Letters,
    /// Nothing outside the last of these can be seen.
    clips: Vec<Rect>,
    /// Everything is drawn so much paler: the row of a good that nobody makes any more.
    pub pale: f32,
    /// Every text that was written, for whoever reads the picture back.
    pub noted: Option<Vec<Written>>,
    place: usize,
    paper: Rect,
    level: usize,
}

const EVERYWHERE: Rect = rect(-1.0e6, -1.0e6, 2.0e6, 2.0e6);

impl<'a> Pen<'a> {
    pub(crate) fn new(sheet: &'a mut Sheet, letters: &'a mut Letters, notes: bool) -> Pen<'a> {
        Pen { sheet, letters, clips: Vec::new(), pale: 1.0, noted: notes.then(Vec::new), place: 0, paper: rect(0.0, 0.0, 0.0, 0.0), level: 0 }
    }

    /// What is written from here on stands on this paper.
    pub(crate) fn on_paper(&mut self, paper: Rect, level: usize) {
        self.place += 1;
        self.paper = paper;
        self.level = level;
    }
    fn note(&mut self, text: &str, look: TextLook, at: Rect, fit: Fit) {
        let seen = shared(at, self.seen());
        if self.noted.is_none() || text.is_empty() || seen.w <= 0.0 || seen.h <= 0.0 {
            return;
        }
        let free = self.letters.set(text, look, Fit::Free);
        let (wants, least) = { let s = self.letters.of(free); (s.wide, s.least) };
        let written = Written {
            text: text.to_string(), look, at, seen, wants,
            cut: matches!(fit, Fit::Cut(w) if wants > w + 0.5),
            broken: matches!(fit, Fit::Wrap(w) if least > w + 1.0),
            place: self.place, paper: self.paper, level: self.level,
        };
        if let Some(all) = &mut self.noted {
            all.push(written);
        }
    }

    pub(crate) fn seen(&self) -> Rect { self.clips.last().copied().unwrap_or(EVERYWHERE) }
    pub(crate) fn sees(&self, at: Rect) -> bool {
        let s = self.seen();
        at.x < s.x + s.w && at.x + at.w > s.x && at.y < s.y + s.h && at.y + at.h > s.y
    }
    pub(crate) fn clip(&mut self, at: Rect) {
        let at = shared(at, self.seen());
        self.clips.push(at);
        self.sheet.shapes.push(Shape::Clip(at));
    }
    pub(crate) fn unclip(&mut self) {
        self.clips.pop();
        self.sheet.shapes.push(Shape::Unclip);
    }
    /// One dot of the screen, in points: the thinnest line there is.
    pub(crate) fn hair(&self) -> f32 { 1.0 / self.letters.dots() }

    fn paler(&self, c: Rgba) -> Rgba { with_alpha(c, self.pale) }

    pub(crate) fn fill(&mut self, at: Rect, fill: Rgba, round: f32) { self.shape(at, fill, round, None, 0.0); }
    pub(crate) fn frame(&mut self, at: Rect, fill: Rgba, round: f32, wide: f32, edge: Rgba) { self.shape(at, fill, round, Some((wide, edge)), 0.0); }
    pub(crate) fn raised(&mut self, at: Rect, fill: Rgba, round: f32, shadow: f32) { self.shape(at, fill, round, None, shadow); }
    fn shape(&mut self, at: Rect, fill: Rgba, round: f32, edge: Option<(f32, Rgba)>, shadow: f32) {
        if at.w <= 0.0 || at.h <= 0.0 || !self.sees(at) {
            return;
        }
        let round = round.min(at.w / 2.0).min(at.h / 2.0);
        let (fill, edge) = (self.paler(fill), edge.map(|(w, c)| (w, self.paler(c))));
        self.sheet.shapes.push(Shape::Box { at, fill, round, edge, shadow });
    }
    /// A disc is a box as round as it is wide.
    pub(crate) fn disc(&mut self, middle: [f32; 2], across: f32, fill: Rgba) {
        self.fill(rect(middle[0] - across / 2.0, middle[1] - across / 2.0, across, across), fill, across / 2.0);
    }
    pub(crate) fn circle(&mut self, middle: [f32; 2], across: f32, wide: f32, edge: Rgba) {
        let at = rect(middle[0] - across / 2.0, middle[1] - across / 2.0, across, across);
        self.frame(at, with_alpha(edge, 0.0), across / 2.0, wide, edge);
    }

    pub(crate) fn line(&mut self, points: Vec<[f32; 2]>, wide: f32, colour: Rgba) { self.dashed(points, wide, colour, 0.0); }
    pub(crate) fn dashed(&mut self, points: Vec<[f32; 2]>, wide: f32, colour: Rgba, dash: f32) {
        if points.len() < 2 {
            return;
        }
        let colour = self.paler(colour);
        self.sheet.shapes.push(Shape::Line { points, wide, colour, dash });
    }
    /// A straight hairline or stroke, laid on whole dots so that it stands sharp.
    pub(crate) fn across(&mut self, x: f32, y: f32, long: f32, thick: f32, colour: Rgba) { self.fill(self.on_dots(rect(x, y, long, thick)), colour, 0.0); }
    pub(crate) fn upright(&mut self, x: f32, y: f32, long: f32, thick: f32, colour: Rgba) { self.fill(self.on_dots(rect(x, y, thick, long)), colour, 0.0); }
    fn on_dots(&self, r: Rect) -> Rect {
        let d = self.letters.dots();
        let whole = |v: f32| (v * d).round() / d;
        rect(whole(r.x), whole(r.y), whole(r.w).max(1.0 / d), whole(r.h).max(1.0 / d))
    }
    /// The space between two lines of points that have the same number of points.
    pub(crate) fn band(&mut self, upper: Vec<[f32; 2]>, lower: Vec<[f32; 2]>, fill: Rgba) {
        if upper.len() < 2 || upper.len() != lower.len() {
            return;
        }
        let fill = self.paler(fill);
        self.sheet.shapes.push(Shape::Band { upper, lower, fill });
    }
    /// A small filled triangle: which way something has moved, or whether a fold is open.
    pub(crate) fn wedge(&mut self, middle: [f32; 2], size: f32, points: Point, ink: Rgba) {
        let [x, y] = middle;
        let s = size / 2.0;
        let (upper, lower) = match points {
            Point::Up => (vec![[x - s, y + s], [x, y - s], [x + s, y + s]], vec![[x - s, y + s], [x, y + s], [x + s, y + s]]),
            Point::Down => (vec![[x - s, y - s], [x, y - s], [x + s, y - s]], vec![[x - s, y - s], [x, y + s], [x + s, y - s]]),
            Point::Right => (vec![[x - s, y - s], [x + s, y]], vec![[x - s, y + s], [x + s, y]]),
        };
        self.band(upper, lower, ink);
    }

    /// A picture with round corners. One of those that were handed over.
    pub(crate) fn picture(&mut self, id: u32, at: Rect, round: f32) {
        if at.w > 0.0 && at.h > 0.0 && self.sees(at) { self.sheet.shapes.push(Shape::Picture { id, at, round }); }
    }

    /// Writes a text with its top left corner here, and says how large it came out.
    pub(crate) fn write(&mut self, text: &str, look: TextLook, ink: Rgba, at: [f32; 2], fit: Fit) -> [f32; 2] {
        let key = self.letters.set(text, look, fit);
        let size = { let s = self.letters.of(key); [s.wide, s.high] };
        if self.sees(rect(at[0], at[1], size[0], size[1])) {
            self.halo(key, look, at);
            let ink = self.paler(ink);
            self.letters.draw(key, at, ink, self.sheet);
            self.note(text, look, rect(at[0], at[1], size[0], size[1]), fit);
        }
        size
    }
    /// Writes one line in the middle of a place's height, cut off where the place ends. Gives
    /// back the ground it covers.
    pub(crate) fn label(&mut self, text: &str, look: TextLook, ink: Rgba, at: Rect, side: Side) -> Rect {
        let key = self.letters.set(text, look, Fit::Cut(at.w));
        let (wide, high) = { let s = self.letters.of(key); (s.wide, s.high) };
        let x = match side {
            Side::Left => at.x,
            Side::Middle => at.x + ((at.w - wide) / 2.0).max(0.0),
            Side::Right => at.x + (at.w - wide).max(0.0),
        };
        let on = rect(x, at.y + (at.h - high) / 2.0, wide, high);
        if self.sees(on) {
            self.halo(key, look, [on.x, on.y]);
            let ink = self.paler(ink);
            self.letters.draw(key, [on.x, on.y], ink, self.sheet);
            self.note(text, look, on, Fit::Cut(at.w));
        }
        on
    }
    /// The same letters a point off on every side, in the dark ink that goes round them.
    fn halo(&mut self, key: crate::letters::SetKey, look: TextLook, at: [f32; 2]) {
        let Some(ink) = look.halo() else { return };
        for [x, y] in [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0], [-0.8, -0.8], [0.8, -0.8], [-0.8, 0.8], [0.8, 0.8]] { self.letters.draw(key, [at[0] + x, at[1] + y], ink, self.sheet); }
    }
    pub(crate) fn wide(&mut self, text: &str, look: TextLook) -> f32 { self.letters.wide(text, look) }

    /// Slanted hairs over a box: what a works uses up within its own walls.
    pub(crate) fn hatch(&mut self, at: Rect, apart: f32, wide: f32, ink: Rgba) {
        if at.w <= 0.0 || at.h <= 0.0 || !self.sees(at) {
            return;
        }
        self.clip(at);
        let mut x = at.x - at.h + apart / 2.0;
        while x < at.x + at.w {
            self.line(vec![[x, at.y + at.h], [x + at.h, at.y]], wide, ink);
            x += apart;
        }
        self.unclip();
    }

    /// An arc of a circle, from the top round to the right, as a share of the whole round.
    pub(crate) fn arc(&mut self, middle: [f32; 2], across: f32, share: f32, wide: f32, ink: Rgba) {
        let steps = (24.0 * share).ceil().max(1.0) as usize;
        let points = (0..=steps)
            .map(|i| {
                let turn = std::f32::consts::TAU * share * i as f32 / steps as f32;
                [middle[0] + turn.sin() * across / 2.0, middle[1] - turn.cos() * across / 2.0]
            })
            .collect();
        self.line(points, wide, ink);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Point { Up, Down, Right }
