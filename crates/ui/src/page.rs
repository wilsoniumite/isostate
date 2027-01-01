//! Drawing a page: boxes in boxes, what scrolls, words and links, and bars.

use crate::form::Laid;
use crate::hand::Does;
use crate::inside::Show;
use crate::letters::Fit;
use crate::look::{Look, blend, rect, with_alpha};
use crate::make::{is_absent, link_ink, named, peel};
use crate::marks::{gist, mark, mix};
use crate::pen::Side;
use crate::{El, LinkKind, TextLook, Tip};
use draw::{Rect, Rgba};

impl<Act: Clone> Show<'_, Act> {
    /// Draws the things in a box whose own corner is `from`.
    pub(crate) fn kids(&mut self, els: &[El<Act>], laid: &Laid, from: [f32; 2], id: u64) {
        let mut boxes = laid.kids.iter();
        for (n, el) in els.iter().enumerate().filter(|(_, e)| !is_absent(e)) {
            let Some(one) = boxes.next() else { return };
            let r = self.layouts.at(one);
            self.one(el, one, rect(from[0] + r.x, from[1] + r.y, r.w, r.h), mix(id, n as u64));
        }
    }

    /// Draws one thing in its place.
    pub(crate) fn one(&mut self, el: &El<Act>, laid: &Laid, at: Rect, id: u64) {
        if !self.pen.sees(at) {
            return;
        }
        let z = self.z;
        let core = peel(el).0;
        match core {
            El::Column { kids, .. } | El::Row { kids, .. } => self.kids(kids, laid, [at.x, at.y], id),
            El::Panel { kid, .. } => {
                if self.depth == 0 {
                    self.pen.raised(at, Look::cream(), Look::ROUND * z, Look::SHADOW * z);
                    self.zone(id, at, Does::Stops, None);
                } else {
                    // A box inside a panel holds what one looks for first. It has a gold edge.
                    self.pen.fill(at, Look::sand(), Look::ROUND_SMALL * z);
                    self.pen.fill(rect(at.x, at.y, 2.5 * z, at.h), Look::gold(), 1.0);
                }
                self.depth += 1;
                self.kids(std::slice::from_ref(&**kid), laid, [at.x, at.y], id);
                self.depth -= 1;
            }
            El::Change { act, tip, kid } => {
                self.kids(std::slice::from_ref(&**kid), laid, [at.x, at.y], id);
                self.changeable(act.as_ref(), tip, at, id);
            }
            El::Shade { ink, kid, .. } => {
                if let Some(ink) = ink { self.pen.fill(at, *ink, 4.0 * z); }
                self.kids(std::slice::from_ref(&**kid), laid, [at.x, at.y], id);
            }
            El::Scroll { id: name, kid } => {
                let id = named(*name);
                let high = laid.kids.first().map_or(0.0, |k| self.layouts.at(k).h);
                let (off, moving) = self.memory.roll(id, high, at.h, self.seconds);
                self.again |= moving;
                // Cut off above and below. At the sides there is a little room, for rings and long words.
                self.pen.clip(rect(at.x - 5.0 * z, at.y, at.w + 5.0 * z, at.h));
                self.zone(id, at, Does::Scroll { id }, None);
                self.kids(std::slice::from_ref(&**kid), laid, [at.x, at.y - off], id);
                self.pen.unclip();
                self.scroll_bar(id, at, high, off);
            }
            El::Fold { id: name, head, open_at_first, kid } => self.fold(named(*name), head, *open_at_first, kid, laid, at),
            El::Table(t) => self.table(t, at),
            El::Text { .. } | El::Term { .. } | El::Link { .. } => self.words_in(core, at, id, self.in_cell.then_some(Side::Left)),
            El::Button { text, icon, on, off, act, tip } => self.button(text, *icon, *on, *off, act, tip.as_ref(), at, id),
            El::Check { text, on, one, off, act, tip } => self.check(text, *on, *one, *off, act, tip.as_ref(), at, id),
            El::Icon { icon, tip, act, .. } => self.icon_el(*icon, tip.as_ref(), act.as_ref(), at, id),
            El::Picture { picture, on, tip, act, .. } => self.picture_el(*picture, *on, tip.as_ref(), act.as_ref(), at, id),
            El::Bar { parts, .. } => self.bar(parts, at, id),
            El::Pair { a, b, hatched } => self.pair(*a, *b, *hatched, at),
            El::Graph { graph, pick, .. } => self.graph(graph, at, id, *pick),
            El::Flows { flows, .. } => self.flows(flows, at, id),
            El::Tree(tree) => self.tree(tree, at),
            El::Slider { id: name, lo, hi, at: value, ticks, act } => self.slider(named(*name), [*lo, *hi, *value], ticks, *act, at),
            El::Input { id: name, text, hint, act } => self.input(named(*name), text, hint, *act, at),
            El::Choices { id: name, choices, hang } => self.choices(named(*name), choices, *hang, laid, at),
            El::Rule => self.pen.fill(at, Look::hair(), 0.0),
            El::Space(_) | El::Nothing | El::Fill(_) | El::Sized { .. } => {}
        }
    }

    /// The bright edge round something that can be changed, while the key for that is held. It lies over what stands there,
    /// so a click changes the thing and does not follow its link.
    pub(crate) fn changeable(&mut self, act: Option<&Act>, tip: &Tip, at: Rect, id: u64) {
        if !self.hand.changing { return; }
        let (z, id) = (self.z, mix(id, 0xc7a9));
        let on = crate::look::grown(at, 2.0 * z);
        if let Some(act) = act {
            self.press(id, act);
            let tint = with_alpha(Look::orange(), if self.is_hot(id) { 0.22 } else { 0.07 });
            self.pen.frame(on, tint, 5.0 * z, 1.5 * z, Look::orange());
        }
        self.zone(id, on, if act.is_some() { Does::Press } else { Does::Tells }, Some(tip));
    }

    /// The handle beside something that scrolls. Nothing when all of it can be seen.
    pub(crate) fn scroll_bar(&mut self, id: u64, at: Rect, content: f32, off: f32) {
        let z = self.z;
        let most = content - at.h;
        if most < 1.0 || at.h < 30.0 * z {
            return;
        }
        let long = (at.h * at.h / content).clamp(24.0 * z, at.h);
        let y = at.y + (at.h - long) * (off / most);
        let handle = mix(id, 0x5c);
        let wide = 4.0 * z;
        let on = rect(at.x + at.w - wide - 1.0, y, wide, long);
        let ink = if self.is_hot(handle) { Look::edge() } else { blend(Look::hair(), Look::edge(), 0.4) };
        self.pen.fill(on, ink, wide / 2.0);
        // Easier to take hold of than it looks.
        let hold = rect(on.x - 4.0 * z, on.y, wide + 4.0 * z + 1.0, on.h);
        self.zone(handle, hold, Does::Handle { id, each: most / (at.h - long).max(1.0) }, None);
    }

    // ----------------------------------------------------------------------- words

    /// A text, a term or a link. On a page (`side` is None) it runs over as many lines as it
    /// needs; in a cell of a table it keeps to one.
    pub(crate) fn words_in(&mut self, core: &El<Act>, at: Rect, id: u64, side: Option<Side>) {
        match core {
            El::Text { text, look } => { self.put(text, *look, look.ink(), at, side); }
            El::Term { text, look, tip, act } => {
                let id = mark(id, &tip.term.0);
                if let Some(act) = act {
                    self.press(id, act);
                }
                let hot = act.is_some() && self.is_hot(id);
                // On the land the dark of what is pointed at would be lost in the edge of the letters.
                let ink = if !hot { look.ink() } else if look.halo().is_some() { [1.0, 0.83, 0.45, 1.0] } else { Look::navy() };
                let on = self.put(text, *look, ink, at, side);
                // A term looks like any other word until the pointer rests on it. A page of dotted
                // lines would be harder to read than the words are.
                if hot || self.pointed_at(on) {
                    self.underline(text, *look, on, side, with_alpha(ink, 0.55), !hot);
                }
                self.reached(id, on);
                self.zone(id, on, if act.is_some() { Does::Press } else { Does::Tells }, Some(tip));
            }
            El::Link { text, kind, act, tip } => {
                let id = gist(id, text);
                self.press(id, act);
                let ink = link_ink(*kind);
                let ink = if self.is_hot(id) { blend(ink, Look::orange(), 0.6) } else { ink };
                let arrow = if *kind == LinkKind::Web { 11.0 * self.z } else { 0.0 };
                let room = rect(at.x, at.y, (at.w - arrow).max(1.0), at.h);
                let mut on = self.put(text, TextLook::Body, ink, room, side);
                self.underline(text, TextLook::Body, on, side, with_alpha(ink, 0.7), *kind == LinkKind::Term);
                if arrow > 0.0 {
                    self.outward([on.x + on.w + 6.0 * self.z, on.y + on.h * 0.42], ink);
                    on.w += arrow;
                }
                self.reached(id, on);
                self.zone(id, on, Does::Press, tip.as_ref());
            }
            _ => {}
        }
    }

    /// Puts words down and gives back the ground they cover.
    fn put(&mut self, text: &str, look: TextLook, ink: Rgba, at: Rect, side: Option<Side>) -> Rect {
        match side {
            Some(side) => self.pen.label(text, look, ink, at, side),
            None => {
                let [w, h] = self.pen.write(text, look, ink, [at.x, at.y], on_page(look, at.w));
                rect(at.x, at.y, w, h)
            }
        }
    }

    /// Under each line of a text: dots for a term, a stroke for a thing or a page to go to.
    fn underline(&mut self, text: &str, look: TextLook, on: Rect, side: Option<Side>, ink: Rgba, dotted: bool) {
        // The very fit it was written with, so that the lines are found and not set again. A cut
        // text covers less than its room, and is looked up by what it covers.
        let fit = if side.is_some() { Fit::Cut(on.w + 1.0) } else { on_page(look, on.w) };
        let key = self.pen.letters.set(text, look, fit);
        let lines = self.pen.letters.of(key).lines.clone();
        let z = self.z;
        for l in lines {
            let (x, y) = (on.x + l.x, on.y + l.base + 2.5 * z);
            if dotted {
                self.pen.dashed(vec![[x, y], [x + l.wide, y]], 1.2 * z, ink, 1.8 * z);
            } else {
                self.pen.across(x, y, l.wide, z.max(self.pen.hair()), ink);
            }
        }
    }

    /// The small arrow behind a link that leaves the game.
    fn outward(&mut self, middle: [f32; 2], ink: Rgba) {
        let [x, y] = middle;
        let s = 3.0 * self.z;
        let wide = 1.3 * self.z;
        self.pen.line(vec![[x - s, y + s], [x + s, y - s]], wide, ink);
        self.pen.line(vec![[x - s * 0.5, y - s], [x + s, y - s], [x + s, y + s * 0.5]], wide, ink);
    }

    /// A ring round what the Tab key has reached.
    pub(crate) fn reached(&mut self, id: u64, at: Rect) {
        if self.is_reached(id) {
            let z = self.z;
            self.pen.frame(crate::look::grown(at, 2.0 * z), with_alpha(Look::navy(), 0.0), 5.0 * z, 1.5 * z, Look::navy());
        }
    }

    // ------------------------------------------------------------------------ bars

    /// Parts of a whole, side by side, with a hair of paper between them so that they can be
    /// told apart without their colours.
    pub(crate) fn bar(&mut self, parts: &[(f32, Rgba, Option<Tip>)], at: Rect, id: u64) {
        let whole: f32 = parts.iter().map(|p| part(p.0)).sum();
        if whole <= 0.0 {
            self.pen.fill(at, Look::hair(), 2.0 * self.z);
            return;
        }
        let hair = self.pen.hair().max(self.z * 0.8);
        let mut x = at.x;
        for (n, (value, colour, tip)) in parts.iter().enumerate() {
            let wide = at.w * part(*value) / whole;
            let on = rect(x, at.y, (wide - hair).max(wide.min(hair)), at.h);
            x += wide;
            if wide <= 0.0 {
                continue;
            }
            if colour[3] > 0.0 {
                self.pen.fill(on, *colour, 0.0);
            }
            let id = tip.as_ref().map_or(mix(id, n as u64), |t| mark(id, &t.term.0));
            if tip.is_some() {
                if self.pointed_at(on) {
                    self.pen.across(on.x, at.y + at.h + self.z, on.w, 1.5 * self.z, Look::brown());
                }
                self.zone(id, on, Does::Tells, tip.as_ref());
            }
        }
    }

    /// Made above, used below, from one line on the left: two lengths that begin together are
    /// compared at a glance, and two back to back are not. What is used up within the walls
    /// that made it is hatched in both: so much of the upper bar, and as long a piece of the
    /// lower one.
    pub(crate) fn pair(&mut self, a: f32, b: f32, hatched: f32, at: Rect) {
        let z = self.z;
        let largest = part(a).max(part(b)).max(1.0);
        let within = part(a) * part(hatched).min(1.0);
        let gap = z;
        let high = ((at.h - gap) / 2.0).min(6.0 * z);
        let top = at.y + (at.h - 2.0 * high - gap) / 2.0;
        for (n, (value, ink)) in [(a, Look::kind(0)), (b, Look::kind(1))].into_iter().enumerate() {
            let y = top + n as f32 * (high + gap);
            let long = at.w * part(value) / largest;
            if part(value) > 0.0 {
                self.pen.fill(rect(at.x, y, long.max(self.pen.hair()), high), ink, 0.0);
            }
            let long = at.w * within.min(part(value)) / largest;
            self.pen.hatch(rect(at.x, y, long, high), 3.5 * z, z, with_alpha(Look::cream(), 0.8));
        }
    }
}

fn on_page(look: TextLook, wide: f32) -> Fit {
    // A number is never broken in two.
    if look == TextLook::Number { Fit::Cut(wide + 1.0) } else { Fit::Wrap(wide + 0.9) }
}

/// A part of a bar: nothing less than nought, and nothing unknown.
fn part(value: f32) -> f32 { if value.is_finite() { value.max(0.0) } else { 0.0 } }
