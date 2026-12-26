//! The hand: the mouse and the keys.
//!
//! What is clicked is settled by what was last seen. A click says "that one", and the
//! next picture finds the same thing again by its mark and gives back what was written on
//! it. So a row that has moved since, or a number that has changed, never takes a click
//! that was meant for something else.

use crate::inside::Inside;
use crate::look::{grown, rect};
use crate::{Button, Doing, KeyName};
use draw::Rect;

/// A piece of the last picture that hears the mouse.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Zone {
    pub id: u64,
    /// Only what could be seen of it.
    pub at: Rect,
    pub does: Does,
    /// It has a tooltip.
    pub tells: bool,
    /// 0 for the page, 1 for the first tooltip, 2 for one opened from inside it.
    pub level: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Does {
    /// The ground of a panel. What lies under it hears nothing.
    Stops,
    /// Has a tooltip and nothing else.
    Tells,
    Press,
    /// The head of a table's column.
    Sort { table: u64 },
    Fold { id: u64, open: bool },
    /// Rolls when the wheel turns over it.
    Scroll { id: u64 },
    /// The handle beside something that scrolls: how far that goes for each point.
    Handle { id: u64, each: f32 },
    /// A track with a value for each point of it.
    Slide { lo: f64, hi: f64, x: f32, w: f32 },
    /// A graph, where a click picks a year.
    Year { from: i32, to: i32, x: f32, w: f32 },
    Type,
    /// Opens the list of choices.
    Drop,
    /// The ground of a tree, which is dragged about.
    Carpet { id: u64 },
}

impl Does {
    fn is_pressed(self) -> bool { !matches!(self, Does::Stops | Does::Tells | Does::Scroll { .. }) }
    /// Can be reached with the Tab key.
    fn is_reached(self) -> bool { matches!(self, Does::Press | Does::Sort { .. } | Does::Fold { .. } | Does::Slide { .. } | Does::Type | Does::Drop) }
}

/// What the player asked of one thing, until the next picture finds that thing again.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Wish {
    Click,
    To(f64),
    /// So many small steps on, by the keys.
    Step(f64),
    Text(String),
}

/// The left button is down on something of ours.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Held {
    pub zone: Zone,
    pub from: [f32; 2],
    /// What the scroll or the tree stood at when it was taken hold of.
    pub was: [f32; 2],
    /// The tree it lies on, which can be dragged by its boxes as well as by its ground.
    pub carpet: Option<u64>,
    /// Moved further than a shaking hand does.
    pub dragged: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Hand {
    /// None while the pointer is outside the window.
    pub at: Option<[f32; 2]>,
    pub held: Option<Held>,
    /// A button went down on the map and is still down: the map keeps the mouse.
    pub maps: bool,
    pub focus: Option<u64>,
    /// The focus was moved by a key, so it is shown.
    pub by_key: bool,
    pub typing: Option<Typing>,
    /// Where a box to type in was just clicked.
    pub caret_at: Option<f32>,
    pub wishes: Vec<(u64, Wish)>,
    pub shift: bool,
    /// The key for changing things is held.
    pub changing: bool,
}

/// A line being typed. While somebody types, the box shows this and not what the page says.
#[derive(Clone, Debug, Default)]
pub(crate) struct Typing {
    pub id: u64,
    pub text: String,
    pub caret: usize,
    /// The other end of what is marked; the same as `caret` when nothing is.
    pub other: usize,
    /// What the page said last. If the page says something new by itself, it is right.
    pub given: String,
    /// What was told to the page and has not come back from it yet.
    pub sent: Vec<String>,
    /// How far a long line is pushed to the left.
    pub pushed: f32,
}

impl Typing {
    pub(crate) fn marked(&self) -> (usize, usize) { (self.caret.min(self.other), self.caret.max(self.other)) }
    fn put(&mut self, new: &str) {
        let (a, b) = self.marked();
        self.text.replace_range(a..b, new);
        self.caret = a + new.len();
        self.other = self.caret;
    }
    fn before(&self) -> usize { self.text[..self.caret].char_indices().next_back().map_or(0, |(i, _)| i) }
    fn after(&self) -> usize { self.text[self.caret..].chars().next().map_or(self.caret, |c| self.caret + c.len_utf8()) }
    fn go(&mut self, to: usize, marking: bool) {
        self.caret = to.min(self.text.len());
        if !marking {
            self.other = self.caret;
        }
    }
}

/// The topmost piece under a point that `wanted` takes. The ground of a panel hides
/// whatever lies below it.
pub(crate) fn top(zones: &[Zone], p: [f32; 2], wanted: impl Fn(&Zone) -> bool) -> Option<Zone> {
    for z in zones.iter().rev().filter(|z| z.at.holds(p)) {
        if wanted(z) {
            return Some(*z);
        }
        if z.does == Does::Stops {
            return None;
        }
    }
    None
}

impl Inside {
    /// What a click here would do.
    pub(crate) fn hot(&self) -> Option<Zone> {
        if let Some(h) = &self.hand.held {
            return Some(h.zone);
        }
        self.hand.at.and_then(|p| top(&self.zones, p, |z| z.does.is_pressed()))
    }

    /// Is the pointer on something of ours? While the map is being dragged it is not, wherever
    /// it goes, and while something of ours is held it always is.
    pub(crate) fn over(&self) -> bool {
        if self.hand.maps {
            return false;
        }
        self.hand.held.is_some() || self.hand.at.is_some_and(|p| self.zones.iter().any(|z| z.at.holds(p)))
    }

    /// Would the toolkit use this key itself?
    pub(crate) fn takes(&self, doing: &Doing) -> bool {
        let typing = self.hand.typing.is_some();
        match doing {
            Doing::Typed(_) => typing,
            Doing::Key { key, ctrl, .. } => match key {
                KeyName::Escape => typing || !self.tips.is_empty() || self.memory.dropped.is_some(),
                KeyName::F(_) => false,
                KeyName::Tab => self.hand.focus.is_some(),
                // Taking back means the word and not the bridge, while somebody writes.
                KeyName::Letter(c) => typing && (!*ctrl || matches!(c.to_ascii_lowercase(), 'a' | 'c' | 'v' | 'x' | 'z')),
                KeyName::Enter => typing || (self.hand.by_key && self.hand.focus.is_some()),
                KeyName::Left | KeyName::Right => typing || (self.hand.by_key && self.focused().is_some_and(|z| matches!(z.does, Does::Slide { .. }))),
                KeyName::Up | KeyName::Down => false,
                _ => typing,
            },
            _ => false,
        }
    }

    fn focused(&self) -> Option<Zone> { self.hand.focus.and_then(|f| self.zones.iter().find(|z| z.id == f && z.does.is_reached()).copied()) }

    fn wish(&mut self, id: u64, wish: Wish) {
        // Of a dragged slider only the last place counts.
        if matches!(wish, Wish::To(_) | Wish::Text(_)) {
            self.hand.wishes.retain(|(i, w)| *i != id || matches!(w, Wish::Click | Wish::Step(_)));
        }
        self.hand.wishes.push((id, wish));
    }

    pub(crate) fn hear(&mut self, doing: &Doing) {
        match doing {
            Doing::Move(p) => {
                self.hand.at = Some(*p);
                self.drag(*p);
            }
            Doing::Leave => self.hand.at = None,
            Doing::Resized(size) => self.window = *size,
            Doing::Press(Button::Left) => self.press(),
            Doing::Press(_) => {
                let over = self.over();
                self.hand.maps |= !over;
            }
            Doing::Release(Button::Left) => self.release(),
            Doing::Release(_) => self.hand.maps = false,
            Doing::Changing(on) => self.hand.changing = *on,
            Doing::Wheel(turns) => self.wheel(*turns),
            Doing::Typed(text) => self.typed(text),
            Doing::Key { key, down, shift, ctrl } => {
                self.hand.shift = *shift;
                if *down {
                    self.key(*key, *shift, *ctrl);
                }
            }
        }
    }

    fn press(&mut self) {
        let Some(p) = self.hand.at else { return };
        self.hand.by_key = false;
        let under = top(&self.zones, p, |z| z.does.is_pressed());
        // A list that hangs open closes when anything but itself is pressed.
        if let Some(open) = self.memory.dropped {
            if !under.is_some_and(|z| z.level == usize::MAX || z.id == open) {
                self.memory.dropped = None;
            }
        }
        let Some(zone) = under else {
            self.hand.maps = !self.over();
            self.leave_box();
            return;
        };
        if zone.does != Does::Type || self.hand.focus != Some(zone.id) {
            self.leave_box();
        }
        let mut was = [0.0, 0.0];
        match zone.does {
            Does::Slide { .. } => self.slide(&zone, p),
            Does::Type => {
                self.hand.focus = Some(zone.id);
                self.hand.caret_at = Some(p[0]);
            }
            Does::Handle { id, .. } => was[1] = self.memory.scrolls.get(&id).map_or(0.0, |s| s.to),
            _ => {}
        }
        let carpet = top(&self.zones, p, |z| matches!(z.does, Does::Carpet { .. })).and_then(|z| match z.does {
            Does::Carpet { id } => Some(id),
            _ => None,
        });
        if let Some(tree) = carpet.and_then(|id| self.memory.trees.get(&id)) {
            was = tree.pushed;
        }
        self.hand.held = Some(Held { zone, from: p, was, carpet, dragged: false });
    }

    /// The button goes up: a click, if it is still over what it went down on.
    fn release(&mut self) {
        self.hand.maps = false;
        let Some(held) = self.hand.held.take() else { return };
        let Some(p) = self.hand.at else { return };
        let there = top(&self.zones, p, |z| z.does.is_pressed()).is_some_and(|z| z.id == held.zone.id);
        if there {
            // Whoever has dragged a tree along by one of its boxes did not mean the box.
            if !(held.dragged && held.carpet.is_some()) {
                self.click(&held.zone, Some(p));
            }
        }
    }

    fn click(&mut self, zone: &Zone, p: Option<[f32; 2]>) {
        match zone.does {
            Does::Press => self.wish(zone.id, Wish::Click),
            Does::Sort { table } => {
                self.wish(zone.id, Wish::Click);
                // The page hears of it after this picture, and hands the rows over sorted anew in
                // the next.
                if let Some(t) = self.memory.tables.get_mut(&table) {
                    t.anew_at = Some(self.picture + 2);
                }
            }
            Does::Fold { id, open } => { self.memory.folds.insert(id, !open); }
            Does::Year { from, to, x, w } => {
                if let Some(p) = p {
                    let share = ((p[0] - x) / w.max(1.0)).clamp(0.0, 1.0) as f64;
                    self.wish(zone.id, Wish::To((from as f64 + share * (to - from) as f64).round()));
                }
            }
            Does::Drop => self.memory.dropped = if self.memory.dropped == Some(zone.id) { None } else { Some(zone.id) },
            Does::Type => self.hand.focus = Some(zone.id),
            _ => {}
        }
    }

    fn slide(&mut self, zone: &Zone, p: [f32; 2]) {
        if let Does::Slide { lo, hi, x, w } = zone.does {
            let share = ((p[0] - x) / w.max(1.0)).clamp(0.0, 1.0) as f64;
            self.wish(zone.id, Wish::To(lo + (hi - lo) * share));
        }
    }

    fn drag(&mut self, p: [f32; 2]) {
        let Some(mut held) = self.hand.held else { return };
        let (dx, dy) = (p[0] - held.from[0], p[1] - held.from[1]);
        held.dragged |= dx * dx + dy * dy > 16.0;
        self.hand.held = Some(held);
        match held.zone.does {
            Does::Slide { .. } => self.slide(&held.zone, p),
            Does::Handle { id, each } => {
                if let Some(s) = self.memory.scrolls.get_mut(&id) {
                    s.to = (held.was[1] + dy * each).clamp(0.0, s.most);
                    s.at = s.to;
                }
            }
            Does::Type => {
                // Marks from where the button went down to here; the box finds the letters.
                self.hand.caret_at = Some(p[0]);
            }
            _ => {
                if let Some(t) = held.carpet.filter(|_| held.dragged).and_then(|id| self.memory.trees.get_mut(&id)) {
                    t.push([held.was[0] - dx, held.was[1] - dy]);
                }
            }
        }
    }

    /// One notch away from the player is 1, and shows what stands further up.
    fn wheel(&mut self, turns: f32) {
        let Some(p) = self.hand.at else { return };
        let by = -turns * 54.0 * self.times;
        let rolls = |z: &Zone| matches!(z.does, Does::Scroll { .. } | Does::Carpet { .. });
        match top(&self.zones, p, rolls).map(|z| z.does) {
            Some(Does::Scroll { id }) => {
                if let Some(s) = self.memory.scrolls.get_mut(&id) {
                    s.to = (s.to + by).clamp(0.0, s.most);
                }
            }
            Some(Does::Carpet { id }) => {
                let aside = self.hand.shift;
                if let Some(t) = self.memory.trees.get_mut(&id) {
                    let [x, y] = t.pushed;
                    t.push(if aside { [x + by, y] } else { [x, y + by] });
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------------ keys

    fn typed(&mut self, text: &str) {
        let Some(t) = &mut self.hand.typing else { return };
        let clean: String = text.chars().filter(|c| !c.is_control()).collect();
        if clean.is_empty() {
            return;
        }
        t.put(&clean);
        self.tell_text();
    }

    fn tell_text(&mut self) {
        if let Some(t) = &mut self.hand.typing {
            let (id, text) = (t.id, t.text.clone());
            t.sent.push(text.clone());
            self.wish(id, Wish::Text(text));
        }
    }

    /// Nothing is typed in or reached any more.
    pub(crate) fn leave_box(&mut self) {
        self.hand.focus = None;
        self.hand.typing = None;
        self.hand.caret_at = None;
    }

    fn key(&mut self, key: KeyName, shift: bool, ctrl: bool) {
        match key {
            KeyName::Escape => {
                if !self.tips.is_empty() || self.memory.dropped.is_some() {
                    self.close_tips();
                    self.memory.dropped = None;
                } else {
                    self.leave_box();
                }
                return;
            }
            KeyName::Tab => {
                if self.hand.focus.is_some() {
                    self.reach(if shift { -1 } else { 1 });
                }
                return;
            }
            _ => {}
        }
        if self.hand.typing.is_some() {
            return self.edit(key, shift, ctrl);
        }
        let Some(zone) = self.focused().filter(|_| self.hand.by_key) else { return };
        match (key, zone.does) {
            (KeyName::Enter, _) => {
                let middle = [zone.at.x + zone.at.w / 2.0, zone.at.y + zone.at.h / 2.0];
                self.click(&zone, Some(middle));
            }
            (KeyName::Left | KeyName::Right, Does::Slide { .. }) => {
                let by = if key == KeyName::Left { -1.0 } else { 1.0 } * if shift { 10.0 } else { 1.0 };
                self.wish(zone.id, Wish::Step(by));
            }
            _ => {}
        }
    }

    fn edit(&mut self, key: KeyName, shift: bool, ctrl: bool) {
        let Some(t) = &mut self.hand.typing else { return };
        let (a, b) = t.marked();
        let mut changed = false;
        match key {
            KeyName::Back | KeyName::Delete => {
                if a == b {
                    let other = if key == KeyName::Back { t.before() } else { t.after() };
                    t.other = other;
                }
                changed = t.caret != t.other;
                t.put("");
            }
            KeyName::Left => { let to = if a != b && !shift { a } else { t.before() }; t.go(to, shift) }
            KeyName::Right => { let to = if a != b && !shift { b } else { t.after() }; t.go(to, shift) }
            KeyName::Home => t.go(0, shift),
            KeyName::End => t.go(usize::MAX, shift),
            KeyName::Letter(c) if ctrl && c.eq_ignore_ascii_case(&'a') => {
                t.other = 0;
                t.caret = t.text.len();
            }
            KeyName::Enter => {
                self.tell_text();
                self.leave_box();
                return;
            }
            _ => {}
        }
        if changed {
            self.tell_text();
        }
    }

    /// Goes on to the next thing that a key can reach, round and round, in the order in which
    /// they stand on the screen.
    fn reach(&mut self, by: isize) {
        let stops: Vec<&Zone> = self.zones.iter().filter(|z| z.does.is_reached()).collect();
        if stops.is_empty() {
            return;
        }
        let now = stops.iter().position(|z| Some(z.id) == self.hand.focus);
        let next = now.map_or(0, |n| (n as isize + by).rem_euclid(stops.len() as isize) as usize);
        let id = stops[next].id;
        self.leave_box();
        self.hand.focus = Some(id);
        self.hand.by_key = true;
    }
}

/// The ground that is safe to cross on the way from a word to its tooltip.
pub(crate) fn bridge(from: Rect, tip: Rect) -> Rect {
    let x = from.x.max(tip.x);
    let to = (from.x + from.w).min(tip.x + tip.w);
    let y = from.y.min(tip.y);
    let foot = (from.y + from.h).max(tip.y + tip.h);
    grown(rect(x, y, (to - x).max(0.0), foot - y), 4.0)
}
