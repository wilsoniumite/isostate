//! What can be worked: buttons, folds, choices, sliders and boxes to type in.

use crate::form::Laid;
use crate::hand::{Does, Typing, Wish};
use crate::inside::Show;
use crate::letters::Fit;
use crate::look::{Look, blend, grown, rect, with_alpha};
use crate::make::{BUTTON_GAP, BUTTON_ICON, BUTTON_PAD, CHECK_MARK, CHOICES_OPEN, FOLD_IN, RAIL};
use crate::marks::{gist, mix};
use crate::pen::{Point, Side};
use crate::{El, Icon, PictureId, TextLook, Tip};
use draw::{Rect, Rgba};

/// A list of choices that hangs open over the page.
pub(crate) struct Dropped<Act> { id: u64, from: Rect, choices: Vec<(String, Act, bool)> }

/// How high one choice in an open list is.
const CHOICE_HIGH: f32 = 24.0;
/// So many choices are seen at once; the rest are scrolled to.
const CHOICES_SEEN: usize = 12;

impl<Act: Clone> Show<'_, Act> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn button(&mut self, text: &str, icon: Option<Icon>, on: bool, off: bool, act: &Act, tip: Option<&Tip>, at: Rect, id: u64) {
        let z = self.z;
        let id = match icon {
            Some(i) if text.is_empty() => mix(id, i.0 as u64),
            _ => gist(id, text),
        };
        if !off {
            self.press(id, act);
        }
        let hot = !off && self.is_hot(id);
        let down = hot && self.is_held(id);
        let size = BUTTON_ICON * z;
        let words = if text.is_empty() { 0.0 } else { self.pen.wide(text, TextLook::Body) };
        // The same sum as in `form`: too narrow for picture and text beside each other.
        let stacked = icon.is_some() && words > 0.0 && at.h >= 36.0 * z && at.w + 1.0 < (size + BUTTON_GAP * z + words).max(RAIL * z) + (BUTTON_PAD[0] + BUTTON_PAD[2]) * z;
        let (ground, ink) = if stacked {
            // In the rail only what is open or pointed at has a ground.
            (if on { Look::tan() } else if hot { Look::sand() } else { with_alpha(Look::tan(), 0.0) }, if on { Look::navy() } else { Look::brown() })
        } else if on {
            (if hot { blend(Look::navy(), Look::term(), 0.4) } else { Look::navy() }, Look::cream())
        } else if off {
            (with_alpha(Look::tan(), 0.45), with_alpha(Look::faint(), 0.7))
        } else {
            (if down { Look::edge() } else if hot { Look::tan_warm() } else { Look::tan() }, Look::brown())
        };
        self.pen.fill(at, ground, Look::ROUND_BUTTON * z);
        match icon {
            Some(i) if stacked => {
                let line = TextLook::Small.line() * z;
                let top = at.y + ((at.h - size - 2.0 * z - line) / 2.0).max(0.0);
                self.icon(i, rect(at.x + (at.w - size) / 2.0, top, size, size), ink);
                // A long word may stand out a little on both sides, where there is only paper.
                self.pen.label(text, TextLook::Small, ink, rect(at.x - 5.0 * z, top + size + 2.0 * z, at.w + 10.0 * z, line), Side::Middle);
            }
            Some(i) => {
                let beside = if words > 0.0 { (words + BUTTON_GAP * z).min(at.w - size) } else { 0.0 };
                let x = at.x + ((at.w - size - beside) / 2.0).max(4.0 * z);
                self.icon(i, rect(x, at.y + (at.h - size) / 2.0, size, size), ink);
                if beside > 0.0 {
                    self.pen.label(text, TextLook::Body, ink, rect(x + size + BUTTON_GAP * z, at.y, beside, at.h), Side::Left);
                }
            }
            None => { self.pen.label(text, TextLook::Body, ink, at, Side::Middle); }
        }
        self.reached(id, at);
        self.zone(id, at, if off { Does::Tells } else { Does::Press }, tip);
    }

    /// A line that can be switched on: a small box before it, or a ring where only one of its
    /// kind can be on.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn check(&mut self, text: &str, on: bool, one: bool, off: bool, act: &Act, tip: Option<&Tip>, at: Rect, id: u64) {
        let z = self.z;
        let id = gist(id, text);
        if !off {
            self.press(id, act);
        }
        let hot = !off && self.is_hot(id);
        if hot {
            self.pen.fill(at, Look::sand(), Look::ROUND_SMALL * z);
        }
        let side = 11.0 * z;
        let mark = rect(at.x + 3.0 * z, at.y + (at.h - side) / 2.0, side, side);
        let round = if one { side / 2.0 } else { 2.5 * z };
        let edge = if off { with_alpha(Look::edge(), 0.7) } else if on { Look::navy() } else { Look::faint() };
        self.pen.frame(mark, if on { Look::navy() } else { with_alpha(Look::cream(), 0.0) }, round, 1.4 * z, edge);
        if on {
            // The pale heart of it tells that it is on without the colour.
            self.pen.fill(grown(mark, -3.4 * z), Look::cream(), if one { side / 2.0 } else { 1.0 * z });
        }
        let ink = if off { with_alpha(Look::faint(), 0.7) } else if on || hot { Look::navy() } else { Look::brown() };
        let room = rect(at.x + CHECK_MARK * z, at.y, (at.w - (CHECK_MARK + 2.0) * z).max(1.0), at.h);
        self.pen.label(text, TextLook::Body, ink, room, Side::Left);
        self.reached(id, at);
        self.zone(id, at, if off { Does::Tells } else { Does::Press }, tip);
    }

    pub(crate) fn icon_el(&mut self, icon: Icon, tip: Option<&Tip>, act: Option<&Act>, at: Rect, id: u64) {
        let id = mix(id, icon.0 as u64);
        if let Some(act) = act {
            self.press(id, act);
        }
        let hot = act.is_some() && self.is_hot(id);
        if hot {
            self.pen.fill(grown(at, 2.0 * self.z), Look::tan_warm(), 4.0 * self.z);
        }
        self.icon(icon, at, if hot { Look::navy() } else { Look::brown() });
        self.reached(id, at);
        if act.is_some() || tip.is_some() {
            // Small pictures are easier to hit than they look.
            self.zone(id, grown(at, 2.0 * self.z), if act.is_some() { Does::Press } else { Does::Tells }, tip);
        }
    }

    /// A picture in a thin frame. Where there is none yet an empty plate keeps its place.
    pub(crate) fn picture_el(&mut self, picture: PictureId, on: bool, tip: Option<&Tip>, act: Option<&Act>, at: Rect, id: u64) {
        let z = self.z;
        let id = mix(id, picture.0 as u64);
        if let Some(act) = act {
            self.press(id, act);
        }
        let hot = act.is_some() && self.is_hot(id);
        let round = 5.0 * z;
        if self.pictures.contains(&picture) {
            self.pen.picture(picture.0, at, round);
        } else {
            self.pen.fill(at, Look::tan(), round);
        }
        let (wide, edge) = if on { (2.4 * z, Look::navy()) } else if hot { (2.4 * z, Look::orange()) } else { (self.pen.hair().max(z * 0.8), Look::edge()) };
        self.pen.frame(at, with_alpha(Look::cream(), 0.0), round, wide, edge);
        self.reached(id, at);
        if act.is_some() || tip.is_some() {
            self.zone(id, at, if act.is_some() { Does::Press } else { Does::Tells }, tip);
        }
    }

    pub(crate) fn fold(&mut self, id: u64, head: &El<Act>, open_at_first: bool, kid: &El<Act>, laid: &Laid, at: Rect) {
        let z = self.z;
        let open = self.memory.folds.get(&id).copied().unwrap_or(open_at_first);
        let Some(first) = laid.kids.first() else { return };
        let r = self.layouts.at(first);
        let line = rect(at.x + r.x, at.y + r.y, r.w, r.h);
        if self.is_hot(id) {
            self.pen.fill(line, Look::sand(), Look::ROUND_SMALL * z);
        }
        // Below what stands in the head, so that a term in it keeps its tooltip and a link its click.
        self.zone(id, line, Does::Fold { id, open }, None);
        let middle = [line.x + FOLD_IN * z * 0.42, line.y + line.h / 2.0];
        self.pen.wedge(middle, 6.5 * z, if open { Point::Down } else { Point::Right }, Look::faint());
        self.kids(std::slice::from_ref(head), first, [line.x, line.y], mix(id, 1));
        self.reached(id, line);
        if let Some(second) = laid.kids.get(1) {
            let r = self.layouts.at(second);
            self.one(kid, second, rect(at.x + r.x, at.y + r.y, r.w, r.h), mix(id, 2));
        }
    }

    pub(crate) fn choices(&mut self, id: u64, choices: &[(String, Act, bool)], hang: bool, laid: &Laid, at: Rect) {
        let z = self.z;
        if hang || choices.len() > CHOICES_OPEN {
            let open = self.memory.dropped == Some(id);
            let hot = self.is_hot(id) || open;
            self.pen.frame(at, if hot { Look::tan_warm() } else { Look::tan() }, Look::ROUND_BUTTON * z, self.pen.hair(), Look::edge());
            let chosen = choices.iter().find(|c| c.2).map_or("", |c| c.0.as_str());
            self.pen.label(chosen, TextLook::Body, Look::brown(), rect(at.x + 10.0 * z, at.y, at.w - 26.0 * z, at.h), Side::Left);
            self.pen.wedge([at.x + at.w - 12.0 * z, at.y + at.h / 2.0], 6.5 * z, Point::Down, Look::faint());
            self.reached(id, at);
            self.zone(id, at, Does::Drop, None);
            if open {
                self.dropped = Some(Dropped { id, from: at, choices: choices.to_vec() });
            }
            return;
        }
        for (n, ((text, act, chosen), one)) in choices.iter().zip(&laid.kids).enumerate() {
            let r = self.layouts.at(one);
            let on = rect(at.x + r.x, at.y + r.y, r.w, r.h);
            let own = gist(mix(id, n as u64), text);
            self.press(own, act);
            let hot = self.is_hot(own);
            let ground = if *chosen { Look::navy() } else if hot { Look::tan_warm() } else { Look::tan() };
            self.pen.fill(on, ground, Look::ROUND_BUTTON * z);
            self.pen.label(text, TextLook::Body, if *chosen { Look::cream() } else { Look::brown() }, on, Side::Middle);
            self.reached(own, on);
            self.zone(own, on, Does::Press, None);
        }
    }

    /// The open list, above everything else.
    pub(crate) fn draw_dropped(&mut self) {
        let Some(d) = self.dropped.take() else {
            // The choices it belonged to are gone from the page.
            self.memory.dropped = None;
            return;
        };
        let z = self.z;
        let line = CHOICE_HIGH * z;
        let pad = 5.0 * z;
        let widest = d.choices.iter().map(|c| self.pen.wide(&c.0, TextLook::Body)).fold(0.0, f32::max);
        let wide = (widest + 34.0 * z).max(d.from.w);
        let content = line * d.choices.len() as f32;
        let room = (self.window[1] - 16.0 * z - 2.0 * pad).max(line * 3.0);
        let high = content.min(line * CHOICES_SEEN as f32).min(room);
        let below = d.from.y + d.from.h + 3.0 * z;
        let y = if below + high + 2.0 * pad <= self.window[1] { below } else { (d.from.y - 3.0 * z - high - 2.0 * pad).max(4.0) };
        let x = d.from.x.min(self.window[0] - wide - 4.0).max(4.0);
        let sheet = rect(x, y, wide, high + 2.0 * pad);
        let level = std::mem::replace(&mut self.level, usize::MAX);
        self.pen.on_paper(sheet, usize::MAX);
        self.pen.raised(sheet, Look::cream(), Look::ROUND_BUTTON * z, Look::SHADOW * z);
        self.pen.frame(sheet, with_alpha(Look::cream(), 0.0), Look::ROUND_BUTTON * z, self.pen.hair(), Look::edge());
        self.zone(mix(d.id, 0xd0), sheet, Does::Stops, None);
        let body = rect(x, y + pad, wide, high);
        let roller = mix(d.id, 0xd1);
        let (off, moving) = self.memory.roll(roller, content, high, self.seconds);
        self.again |= moving;
        self.pen.clip(body);
        self.zone(roller, body, Does::Scroll { id: roller }, None);
        for (n, (text, act, chosen)) in d.choices.iter().enumerate() {
            let on = rect(x + pad, body.y + n as f32 * line - off, wide - 2.0 * pad, line);
            let own = gist(mix(d.id, 0xd2 + n as u64), text);
            if self.press(own, act) {
                self.memory.dropped = None;
            }
            if !self.pen.sees(on) {
                continue;
            }
            if self.is_hot(own) || *chosen {
                self.pen.fill(on, if *chosen { Look::navy() } else { Look::tan() }, 5.0 * z);
            }
            self.pen.label(text, TextLook::Body, if *chosen { Look::cream() } else { Look::brown() }, rect(on.x + 8.0 * z, on.y, on.w - 14.0 * z, on.h), Side::Left);
            self.zone(own, on, Does::Press, None);
        }
        self.pen.unclip();
        self.scroll_bar(roller, body, content, off);
        self.level = level;
    }

    // --------------------------------------------------------------------- sliders

    /// A track with a knob: the timeline, the height of the hills, how loud the birds are.
    pub(crate) fn slider(&mut self, id: u64, [lo, hi, at_now]: [f64; 3], ticks: &[(f64, Rgba)], act: fn(f64) -> Act, at: Rect) {
        let z = self.z;
        let knob = 12.0 * z;
        let x = at.x + knob / 2.0;
        let w = (at.w - knob).max(1.0);
        let y = at.y + at.h / 2.0 + if ticks.is_empty() { 0.0 } else { (at.h * 0.2).min(6.0 * z) };
        let long = hi - lo;
        let place = |v: f64| if long.abs() > 0.0 { x + w * ((v - lo) / long).clamp(0.0, 1.0) as f32 } else { x };

        let mut value = at_now;
        match self.wish(id) {
            Some(Wish::To(v)) => { value = v; self.acts.push(act(v)); }
            Some(Wish::Step(by)) => {
                value = (at_now + by * long / 100.0).clamp(lo.min(hi), lo.max(hi));
                self.acts.push(act(value));
            }
            _ => {}
        }
        // While it is dragged the knob keeps to the pointer, however long the page takes to
        // hear of it.
        if self.is_held(id) {
            if let Some(p) = self.hand.at {
                value = lo + long * ((p[0] - x) / w).clamp(0.0, 1.0) as f64;
            }
        }
        let thick = 2.5 * z;
        self.pen.fill(rect(x, y - thick / 2.0, w, thick), Look::hair(), thick / 2.0);
        let done = place(value);
        self.pen.fill(rect(x, y - thick / 2.0, (done - x).max(0.0), thick), Look::edge(), thick / 2.0);
        let tall = (y - at.y - knob * 0.5).clamp(4.0 * z, 11.0 * z);
        for (v, ink) in ticks {
            self.pen.upright(place(*v) - 0.75 * z, y - thick / 2.0 - 2.0 * z - tall, tall, 1.5 * z, *ink);
        }
        let hot = self.is_hot(id);
        if hot && !self.is_held(id) {
            if let Some(p) = self.hand.at.filter(|p| at.holds(*p)) {
                self.pen.upright(p[0].clamp(x, x + w), y - 5.0 * z, 10.0 * z, z, Look::faint());
            }
        }
        let size = if hot { knob * 1.15 } else { knob };
        self.pen.disc([done, y], size + 2.0 * z, Look::cream());
        self.pen.disc([done, y], size, Look::navy());
        self.reached(id, at);
        self.zone(id, at, Does::Slide { lo, hi, x, w }, None);
    }

    // ---------------------------------------------------------------------- typing

    pub(crate) fn input(&mut self, id: u64, text: &str, hint: &str, act: fn(String) -> Act, at: Rect) {
        let z = self.z;
        while let Some(wish) = self.wish(id) {
            if let Wish::Text(new) = wish {
                self.acts.push(act(new));
            }
        }
        let mine = self.hand.focus == Some(id);
        let mut typing = if mine { self.hand.typing.take().filter(|t| t.id == id) } else { None };
        if mine && typing.is_none() {
            // All of it is marked at first, so that typing begins afresh and one key keeps it.
            typing = Some(Typing { id, text: text.to_string(), caret: text.len(), other: 0, given: text.to_string(), ..Typing::default() });
        }
        if let Some(t) = &mut typing {
            t.hear_page(text);
        }

        let hot = self.is_hot(id);
        let edge = if mine { Look::navy() } else if hot { Look::faint() } else { Look::edge() };
        self.pen.frame(at, box_paper(), 6.0 * z, if mine { 1.5 * z } else { self.pen.hair().max(z * 0.8) }, edge);
        let pad = 8.0 * z;
        let room = rect(at.x + pad, at.y, (at.w - 2.0 * pad).max(1.0), at.h);
        let look = TextLook::Body;

        let shown = typing.as_ref().map_or(text, |t| t.text.as_str()).to_string();
        if shown.is_empty() {
            self.pen.label(hint, look, with_alpha(Look::faint(), 0.8), room, Side::Left);
        }
        match &mut typing {
            None => { self.pen.label(&shown, look, Look::brown(), room, Side::Left); }
            Some(t) => {
                let key = self.pen.letters.set(&shown, look, Fit::Free);
                if let Some(x) = self.hand.caret_at.take() {
                    let there = self.pen.letters.nearest(key, x - room.x + t.pushed);
                    t.caret = there.min(t.text.len());
                    if !self.hand.held.is_some_and(|h| h.dragged) {
                        t.other = t.caret;
                    }
                }
                let caret = self.pen.letters.along(key, t.caret);
                let (wide, high) = { let s = self.pen.letters.of(key); (s.wide, s.high) };
                // A long line is pushed along until the caret can be seen.
                t.pushed = t.pushed.min(caret).max(caret - room.w + 2.0 * z).min((wide - room.w + 2.0 * z).max(0.0)).max(0.0);
                let (x, y) = (room.x - t.pushed, room.y + (room.h - high) / 2.0);
                self.pen.clip(grown(room, 1.0));
                let (a, b) = t.marked();
                if a != b {
                    let (from, to) = (self.pen.letters.along(key, a), self.pen.letters.along(key, b));
                    self.pen.fill(rect(x + from, y, to - from, high), Look::tan_warm(), 2.0 * z);
                }
                self.pen.write(&shown, look, Look::brown(), [x, y], Fit::Free);
                self.pen.upright(x + caret, y + 1.0 * z, high - 2.0 * z, 1.5 * z, Look::navy());
                self.pen.unclip();
            }
        }
        if mine {
            self.hand.typing = typing;
        }
        self.zone(id, at, Does::Type, None);
    }
}

impl Typing {
    /// The page says what stands in the box. Mostly that is the echo of what was typed, a
    /// picture or two late, and the box knows better. If the page says something else of its
    /// own accord, the page is right.
    fn hear_page(&mut self, text: &str) {
        if text == self.given {
            return;
        }
        if let Some(n) = self.sent.iter().position(|s| s == text) {
            self.sent.drain(..=n);
        } else {
            self.text = text.to_string();
            self.caret = self.text.len();
            self.other = self.caret;
            self.sent.clear();
        }
        self.given = text.to_string();
    }
}

/// What one writes on: whiter than the page it lies on, or darker where the page is dark.
fn box_paper() -> Rgba { if Look::is_dark() { blend(Look::cream(), [0.0, 0.0, 0.0, 1.0], 0.3) } else { blend(Look::cream(), [1.0; 4], 0.55) } }
