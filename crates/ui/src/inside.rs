//! What the toolkit remembers from one picture to the next, and the making of a picture.

use crate::controls::Dropped;
use crate::form::{Form, Laid, Layouts, Say, Way};
use crate::hand::{Does, Hand, Wish, Zone, top};
use crate::letters::Letters;
use crate::look::{rect, shared};
use crate::make::Maker;
use crate::marks::mix;
use crate::pen::Pen;
use crate::reading::Written;
use crate::tips::OpenTip;
use crate::tree::Grown;
use crate::{El, Icons, Outcome, PictureId, Place, Tip, Words};
use base::Key;
use draw::{Rect, Sheet};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Inside {
    pub words: Words,
    pub icons: Icons,
    /// The pictures in colours that lie on the card already, each by its number and its size.
    pub painted: BTreeSet<u32>,
    pub letters: Letters,
    /// Those that have been handed over, and those that wait for the next sheet.
    pub pictures: BTreeSet<PictureId>,
    pub new_pictures: Vec<draw::Picture>,
    pub layouts: Layouts,
    pub memory: Memory,
    pub hand: Hand,
    /// What hears the mouse, as the last picture showed it, the topmost last.
    pub zones: Vec<Zone>,
    pub tips: Vec<OpenTip>,
    /// Which word the pointer rests on, and since when.
    pub rest: Option<(u64, f64)>,
    /// When the last tooltip closed: the next one opens at once if it is soon.
    pub closed: f64,
    pub clock: f64,
    pub picture: u32,
    /// How much larger than usual everything in a place is drawn.
    pub times: f32,
    /// Dots of the screen to a point of the window.
    pub dots: f32,
    pub window: [f32; 2],
    roots: Vec<Root>,
    next_seed: u64,
    /// So many shapes the last picture had, to make room for as many.
    shapes: usize,
    /// What the last picture said, if somebody wants to read it.
    pub noted: Option<Vec<Written>>,
}

/// What stays when a page closes and opens again.
#[derive(Default)]
pub(crate) struct Memory {
    pub scrolls: BTreeMap<u64, Scrolled>,
    pub folds: BTreeMap<u64, bool>,
    pub tables: BTreeMap<u64, Kept>,
    pub trees: BTreeMap<u64, Grown>,
    pub glides: BTreeMap<u64, Glide>,
    /// Cells of tables that hold more than one line of text.
    pub cells: BTreeMap<u64, (Laid, u32)>,
    /// The choices whose list hangs open.
    pub dropped: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Scrolled {
    pub at: f32,
    /// Where it is rolling to.
    pub to: f32,
    /// How far it can go.
    pub most: f32,
}

/// The order in which a table was opened or last sorted.
#[derive(Clone, Debug, Default)]
pub(crate) struct Kept {
    pub order: Vec<Key>,
    /// From this picture on the rows are taken as they are given.
    pub anew_at: Option<u32>,
    pub seen: u32,
}

/// The two ends of a graph's scale on their way to where they should be.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glide { pub ends: [f32; 2], pub seen: u32 }

/// The boxes of one place on the screen.
struct Root { seed: u64, at: Rect, named: Option<crate::ElId>, room: [Option<f32>; 2], laid: Laid }

impl Memory {
    /// Moves a scroll on towards where it is rolling. True while it is still under way.
    pub(crate) fn roll(&mut self, id: u64, content: f32, seen: f32, seconds: f32) -> (f32, bool) {
        let s = self.scrolls.entry(id).or_default();
        s.most = (content - seen).max(0.0);
        s.to = s.to.clamp(0.0, s.most);
        s.at = s.at.clamp(0.0, s.most);
        let left = s.to - s.at;
        if left.abs() < 0.5 {
            s.at = s.to;
        } else {
            s.at += left * (1.0 - (-18.0 * seconds).exp());
        }
        (s.at, s.at != s.to)
    }
}

/// A picture while it is being made: everything a kind of [`El`] needs to draw itself, hear
/// the mouse and give back what was written on it.
pub(crate) struct Show<'a, Act> {
    pub pen: Pen<'a>,
    pub painted: &'a mut BTreeSet<u32>,
    pub layouts: &'a mut Layouts,
    pub memory: &'a mut Memory,
    pub hand: &'a mut Hand,
    pub words: &'a Words,
    pub pictures: &'a BTreeSet<PictureId>,
    pub zones: Vec<Zone>,
    pub acts: Vec<Act>,
    /// The topmost thing under the pointer that can be pressed.
    pub hot: Option<u64>,
    /// The level the pointer is on.
    pub pointed: Option<usize>,
    /// The word whose tooltip is wanted, and those whose tooltips are open.
    pub asked: Option<u64>,
    pub open: Vec<u64>,
    /// What those words say now.
    pub found: Vec<(u64, Tip, Rect)>,
    pub dropped: Option<Dropped<Act>>,
    pub level: usize,
    /// How many panels one is inside of.
    pub depth: usize,
    /// What is drawn just now stands in a cell of a table.
    pub in_cell: bool,
    pub z: f32,
    pub seconds: f32,
    pub picture: u32,
    pub window: [f32; 2],
    pub again: bool,
}

impl<Act: Clone> Show<'_, Act> {
    /// Notes a piece that hears the mouse.
    pub(crate) fn zone(&mut self, id: u64, at: Rect, does: Does, tip: Option<&Tip>) {
        let at = shared(at, self.pen.seen());
        if at.w <= 0.0 || at.h <= 0.0 {
            return;
        }
        if let Some(tip) = tip {
            if self.asked == Some(id) || self.open.contains(&id) {
                self.found.push((id, tip.clone(), at));
            }
        }
        self.zones.push(Zone { id, at, does, tells: tip.is_some(), level: self.level });
    }

    /// Takes one wish for this thing, if the player had one.
    pub(crate) fn wish(&mut self, id: u64) -> Option<Wish> {
        if self.hand.wishes.is_empty() {
            return None;
        }
        let n = self.hand.wishes.iter().position(|(i, _)| *i == id)?;
        Some(self.hand.wishes.remove(n).1)
    }

    /// Gives back what is written on a thing if it was clicked.
    pub(crate) fn press(&mut self, id: u64, act: &Act) -> bool {
        let clicked = matches!(self.wish(id), Some(Wish::Click));
        if clicked {
            self.acts.push(act.clone());
        }
        clicked
    }

    /// Does the pointer lie on this and on nothing above it?
    pub(crate) fn pointed_at(&self, at: Rect) -> bool {
        self.pointed == Some(self.level) && self.hand.at.is_some_and(|p| at.holds(p) && self.pen.seen().holds(p))
    }
    pub(crate) fn is_hot(&self, id: u64) -> bool { self.hot == Some(id) }
    pub(crate) fn is_held(&self, id: u64) -> bool { self.hand.held.is_some_and(|h| h.zone.id == id) }
    /// Reached with the Tab key.
    pub(crate) fn is_reached(&self, id: u64) -> bool { self.hand.by_key && self.hand.focus == Some(id) }
}

impl Inside {
    pub(crate) fn new(words: Words) -> Inside {
        Inside {
            words,
            icons: Icons::default(),
            painted: BTreeSet::new(),
            letters: Letters::new(),
            pictures: BTreeSet::new(),
            new_pictures: Vec::new(),
            layouts: Layouts::new(),
            memory: Memory::default(),
            hand: Hand::default(),
            zones: Vec::new(),
            tips: Vec::new(),
            rest: None,
            closed: f64::NEG_INFINITY,
            clock: 0.0,
            picture: 0,
            times: 1.0,
            dots: 1.0,
            window: [1280.0, 720.0],
            roots: Vec::new(),
            next_seed: 1,
            shapes: 1024,
            noted: None,
        }
    }

    pub(crate) fn show<Act: Clone>(&mut self, places: &[Place<Act>], seconds: f32, tell: &mut dyn FnMut(&Tip) -> El<Act>) -> (Sheet, Outcome<Act>) {
        let seconds = seconds.clamp(0.0, 0.25);
        self.clock += seconds as f64;
        self.picture += 1;
        self.letters.next_picture();
        let asked = self.watch_tips(seconds);

        let hot = self.hot().map(|z| z.id);
        let pointed = self.hand.at.and_then(|p| top(&self.zones, p, |_| true)).map(|z| z.level);
        let mut roots = self.match_roots(places);
        let mut sheet = Sheet { shapes: Vec::with_capacity(self.shapes + 64), new_letters: Vec::new(), new_pictures: std::mem::take(&mut self.new_pictures), new_painted: Vec::new(), scale: self.letters.dots() };
        let mut tips = std::mem::take(&mut self.tips);
        let mut show = Show {
            pen: Pen::new(&mut sheet, &mut self.letters, self.noted.is_some()),
            painted: &mut self.painted,
            layouts: &mut self.layouts,
            memory: &mut self.memory,
            hand: &mut self.hand,
            words: &self.words,
            pictures: &self.pictures,
            zones: Vec::with_capacity(self.zones.len() + 16),
            acts: Vec::new(),
            hot,
            pointed,
            asked,
            open: tips.iter().map(|t| t.id).collect(),
            found: Vec::new(),
            dropped: None,
            level: 0,
            depth: 0,
            in_cell: false,
            z: self.times,
            seconds,
            picture: self.picture,
            window: self.window,
            again: false,
        };

        for (place, root) in places.iter().zip(&mut roots) {
            let first = show.pen.sheet.shapes.len();
            show.place(place, root);
            if place.shown < 1.0 {
                for s in &mut show.pen.sheet.shapes[first..] { s.thin(place.shown.max(0.0)); }
                show.again = true;
            }
        }
        show.draw_tips(&mut tips, tell);
        show.draw_dropped();

        let Show { zones, acts, found, again, pen, .. } = show;
        let noted = pen.noted;
        self.zones = zones;
        self.tips = tips;
        self.noted = noted;
        let mut again = again;
        again |= self.open_tip(asked, found);
        again |= self.hand.wishes.drain(..).count() > 0;
        // A box that is gone from the page is no longer typed in.
        if self.hand.focus.is_some_and(|f| !self.zones.iter().any(|z| z.id == f)) && self.hand.typing.is_some() {
            self.leave_box();
        }
        self.roots = roots.into_iter().flatten().collect();
        if self.picture % 256 == 0 {
            self.tidy();
        }
        self.shapes = sheet.shapes.len();
        let again = again || !acts.is_empty();
        let over = self.over();
        (sheet, Outcome { acts, over, again })
    }

    /// Finds for each place the boxes it had in the last picture: those of its name if it has one, and if not those that stood on the
    /// same spot, or else those that have slid along one side. A strip of news that comes in
    /// between must not make a stranger of everything after it.
    fn match_roots<Act>(&mut self, places: &[Place<Act>]) -> Vec<Option<Root>> {
        let mut old: Vec<Option<Root>> = std::mem::take(&mut self.roots).into_iter().map(Some).collect();
        let mut new: Vec<Option<Root>> = Vec::with_capacity(places.len());
        let mut take = |same: &dyn Fn(&Root) -> bool| old.iter_mut().find(|o| matches!(o, Some(r) if same(r))).and_then(Option::take);
        for p in places {
            new.push(take(&|r: &Root| r.named == p.named && (p.named.is_some() || r.at.x == p.at.x && r.at.y == p.at.y)));
        }
        for (p, n) in places.iter().zip(&mut new) {
            if n.is_none() && p.named.is_none() {
                *n = take(&|r: &Root| r.named.is_none() && (r.at.x == p.at.x || r.at.y == p.at.y) && r.at.w == p.at.w);
            }
        }
        for gone in old.into_iter().flatten() {
            self.layouts.forget(gone.laid);
        }
        for n in &mut new {
            if n.is_none() {
                let laid = self.layouts.settle(None, Form::default(), 0, || Say::Nothing, Vec::new(), true);
                *n = Some(Root { seed: mix(0x91ace, self.next_seed), at: rect(0.0, 0.0, 0.0, 0.0), named: None, room: [None, None], laid });
                self.next_seed += 1;
            }
        }
        new
    }

    /// Everything has to be measured anew: another screen, another size of text.
    pub(crate) fn measure_anew(&mut self) {
        self.letters.sized(self.dots, self.times);
        self.layouts = Layouts::new();
        self.roots.clear();
        self.memory.cells.clear();
        for t in &mut self.tips {
            t.laid = None;
        }
    }

    /// Throws away what has not been seen for a while.
    fn tidy(&mut self) {
        let now = self.picture;
        let old: Vec<u64> = self.memory.cells.iter().filter(|(_, c)| now - c.1 > 256).map(|(id, _)| *id).collect();
        for id in old {
            if let Some((laid, _)) = self.memory.cells.remove(&id) {
                self.layouts.forget(laid);
            }
        }
        self.memory.glides.retain(|_, g| now - g.seen < 256);
    }
}

impl<Act: Clone> Show<'_, Act> {
    /// Lays out and draws one place.
    fn place(&mut self, place: &Place<Act>, root: &mut Option<Root>) {
        let Some(mut r) = root.take() else { return };
        // A place without a height is as high as what is in it, down to the foot of the window.
        let high = if place.at.h > 0.0 { place.at.h } else { (self.window[1] - place.at.y).max(0.0) };
        let room = [Some(place.at.w), Some(high)];
        let kids_before = std::mem::take(&mut r.laid.kids);
        let mut maker = Maker::new(&mut *self.layouts, &self.memory.folds, self.z, false);
        let (kids, _, same) = maker.kids(std::slice::from_ref(&place.el), kids_before, Way::Down);
        let form = Form { wide: room[0], high: room[1], ..Form::default() };
        r.laid = self.layouts.settle(Some(r.laid), form, 0, || Say::Nothing, kids, same);
        if self.layouts.changed() || r.room != room {
            self.layouts.compute(&r.laid, room, self.pen.letters);
        }
        r.room = room;
        (r.at, r.named) = (place.at, place.named);
        self.pen.on_paper(place.at, 0);
        self.kids(std::slice::from_ref(&place.el), &r.laid, [place.at.x, place.at.y], r.seed);
        *root = Some(r);
    }

    /// Lays out something by itself: what a tooltip holds, or a cell that holds more than a
    /// line of text. Gives back its boxes, to be used again, and how large it came out.
    pub(crate) fn alone(&mut self, el: &El<Act>, old: Option<Laid>, form: Form) -> (Laid, [f32; 2]) {
        let mut old = old.unwrap_or_else(|| self.layouts.settle(None, form, 0, || Say::Nothing, Vec::new(), true));
        let kids_before = std::mem::take(&mut old.kids);
        let mut maker = Maker::new(&mut *self.layouts, &self.memory.folds, self.z, self.in_cell);
        let (kids, _, same) = maker.kids(std::slice::from_ref(el), kids_before, form.way);
        let laid = self.layouts.settle(Some(old), form, 0, || Say::Nothing, kids, same);
        if self.layouts.changed() {
            self.layouts.compute(&laid, [form.wide, form.high], self.pen.letters);
        }
        let size = laid.kids.first().map_or([0.0, 0.0], |k| {
            let r = self.layouts.at(k);
            [r.x + r.w + form.pad[2], r.y + r.h + form.pad[3]]
        });
        (laid, size)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Button, Doing, El, LinkKind, Place, Ui, Words};
    use draw::Rect;

    /// A name over the land moves along both ways while the view glides, and hears the click all the same.
    #[test]
    fn a_click_finds_a_place_that_has_moved() {
        let mut ui = Ui::new(Words::default());
        let mut show = |ui: &mut Ui, x: f32, named| {
            let el = El::Link { text: "a town".to_string(), kind: LinkKind::Term, act: 7, tip: None };
            ui.show(vec![Place { at: Rect { x, y: x / 2.0, w: 120.0, h: 30.0 }, el, shown: 1.0, named }], 0.02, &mut |_| El::Nothing).1.acts
        };
        for (named, heard) in [(Some(1), vec![7]), (None, Vec::new())] {
            show(&mut ui, 100.0, named);
            ui.hear(&Doing::Move([112.0, 62.0]));
            ui.hear(&Doing::Press(Button::Left));
            show(&mut ui, 103.0, named);
            ui.hear(&Doing::Release(Button::Left));
            assert_eq!(show(&mut ui, 106.0, named), heard);
        }
    }
}
