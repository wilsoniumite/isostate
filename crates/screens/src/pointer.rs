//! Whatever the pages did not want: the mouse over the map and the planet, and the keys.
//!
//! Events are kept until the pages have been drawn, because only then is it known whether
//! the pointer lies over a page and whether a letter went into a field.

use crate::act::{Act, Pick, Side};
use crate::camera::{Follow, mover_at, on_window};
use crate::globe::{self, Hold};
use crate::keys;
use crate::pages::{State, Where};
use crate::running::Running;
use crate::tool::{Placing, Preview, painted};
use crate::{inks, pages};
use base::*;
use board::{EditWhat, Thing};
use draw::{Rect, Shape, Sheet};
use game::Order;
use scene::{Disc, Layer};
use ui::{Button, Doing, KeyName};

#[derive(Default)]
pub(crate) struct Mouse {
    /// The key for changing things is held.
    pub changing: bool,
    /// Points from the top left of the window.
    pub at: [f32; 2],
    /// It is in the window. Before it has first been moved nobody knows where it is.
    pub there: bool,
    pressed: Option<(Button, [f32; 2])>,
    /// Where the last button went down, over the map or not.
    began: [f32; 2],
    /// It has gone further than a hand trembles since the button went down.
    dragged: bool,
    clicked: Option<([f32; 2], f64)>,
    /// Since when the pointer has lain still.
    pub still: f64,
    /// The line between two maps is being pulled.
    parting: bool,
    /// The timeline had the button when it went down.
    on_timeline: bool,
}

impl Mouse {
    /// Was the button held and moved, and not only clicked?
    pub fn pulled(&self) -> bool { self.dragged }
}

/// The boxes in which Enter means more than that the word is finished ([`State::enter`]).
pub(crate) const ENTERED: [&str; 6] = ["surprise.number", "note", "tool.text", "tool.amount", "tool.find", "find"];

const TREMBLES: f32 = 4.0;
const TWICE_S: f64 = 0.35;

impl State {
    pub(crate) fn share(&self, at: [f32; 2]) -> [f32; 2] { [at[0] / self.size[0], at[1] / self.size[1]] }

    pub(crate) fn hear_all(&mut self) -> bool {
        let over = self.over;
        let mut any = false;
        for (doing, was_over) in std::mem::take(&mut self.waiting) {
            any = true;
            self.over = was_over || self.sure.is_some();
            match doing {
                Doing::Move(at) => self.moved(at),
                Doing::Press(b) => self.press(b),
                Doing::Release(b) => self.release(b),
                Doing::Wheel(by) => self.wheel(by),
                Doing::Key { key, down, shift, ctrl } => self.key(key, down, shift, ctrl),
                Doing::Leave => { self.down.clear(); self.mouse.there = false; }
                Doing::Changing(on) => self.mouse.changing = on,
                Doing::Typed(_) | Doing::Resized(_) => {}
            }
        }
        self.over = over;
        if let Some(name) = self.entered.take() { self.enter(name); any = true; }
        // Moved by the keys, the timeline is never let go of; then a year counts as clicked.
        if !self.mouse.on_timeline && self.run.as_ref().is_some_and(|r| r.pulled.is_some()) { self.let_go_of_timeline(); }
        any
    }

    // ---------------------------------------------------------------- the mouse

    fn press(&mut self, button: Button) {
        self.mouse.dragged = false;
        self.mouse.began = self.mouse.at;
        self.mouse.on_timeline = self.at == Where::Game && self.run.as_ref().is_some_and(|r| self.room(r.graph_out).foot.holds(self.mouse.at));
        if self.over { return; }
        self.mouse.pressed = Some((button, self.mouse.at));
        let at = self.share(self.mouse.at);
        match self.at {
            Where::Game => {
                let Some(run) = &mut self.run else { return };
                if run.beside.is_some() && (run.parted - at[0]).abs() * self.size[0] < 8.0 { self.mouse.parting = true; return; }
                if let (Some(Placing::Brush { points, .. } | Placing::Area { points }), Button::Left) = (&mut run.placing, button) {
                    points.clear();
                    points.extend(crate::camera::ground(&run.camera.now, at).map(|g| Spot::from_m(g[0], g[1])));
                }
            }
            Where::Planets if button == Button::Left => {
                let shape = self.size[0] / self.size[1];
                let place = self.globe.pick(at, shape);
                self.globe.hold = match place {
                    Some(p) if self.globe.making.is_none() && self.globe.age.is_none() => Some(self.globe.grip(p).unwrap_or(Hold::Ball)),
                    _ => Some(Hold::Ball),
                };
            }
            // The other button draws a new region from corner to corner.
            Where::Planets if button == Button::Right && self.globe.planet.is_some() && self.globe.making.is_none() => {
                self.globe.hold = self.globe.pick(at, self.size[0] / self.size[1]).map(|at| Hold::Corner { at });
            }
            _ => {}
        }
    }

    /// Is the pointer on one of the panels, and not only on a name over the land?
    fn on_a_panel(&self) -> bool {
        let Some(run) = &self.run else { return true };
        let room = self.room(run.graph_out);
        let at = self.mouse.at;
        [(room.find, true), (room.rail, true), (room.panel, run.side.is_some()), (room.date, true), (room.maps, self.maps_shown(run)), (room.foot, true), (room.graph, run.graph_out)].iter().any(|(r, on)| *on && r.holds(at))
    }

    fn moved(&mut self, to: [f32; 2]) {
        let from = std::mem::replace(&mut self.mouse.at, to);
        self.mouse.there = true;
        if from != to { self.mouse.still = self.clock; }
        if self.mouse.on_timeline && (to[0] - self.mouse.began[0]).abs() > TREMBLES { self.mouse.dragged = true; }
        let Some((button, began)) = self.mouse.pressed else { return };
        if (to[0] - began[0]).abs() + (to[1] - began[1]).abs() > TREMBLES { self.mouse.dragged = true; }
        if !self.mouse.dragged { return; }
        let (a, b) = (self.share(from), self.share(to));
        let (shape, clock) = (self.size[0] / self.size[1], self.clock);
        match self.at {
            Where::Game => {
                let Some(run) = &mut self.run else { return };
                if self.mouse.parting { run.parted = b[0].clamp(0.02, 0.98); return; }
                if let (Some(Placing::Brush { points, wide_m, .. }), Button::Left) = (&mut run.placing, button) {
                    if let Some(g) = crate::camera::ground(&run.camera.now, b) {
                        let g = Spot::from_m(g[0], g[1]);
                        if points.last().is_none_or(|l| l.far(g) > *wide_m * 0.2) { points.push(g); }
                    }
                    return;
                }
                if let (Some(Placing::Area { points }), Button::Left) = (&mut run.placing, button) {
                    // As fine as the eye can see from where it is.
                    let fine = run.camera.now.far * 0.004;
                    if let Some(g) = crate::camera::ground(&run.camera.now, b) {
                        let g = Spot::from_m(g[0], g[1]);
                        if points.last().is_none_or(|l| l.far(g) > fine) { points.push(g); }
                    }
                    return;
                }
                match button {
                    Button::Left => run.camera.drag(a, b),
                    // Turned and tipped by the other buttons, as one turns a table.
                    Button::Right | Button::Middle => run.camera.spin((b[0] - a[0]) * 3.0, (b[1] - a[1]) * 2.0),
                }
            }
            Where::Planets => match self.globe.hold {
                Some(Hold::Ball) | None => self.globe.drag(a, b, shape),
                Some(_) => {
                    if let Some(at) = self.globe.pick(b, shape) { self.globe.pull(at, clock); }
                }
            },
            _ => {}
        }
    }

    fn release(&mut self, button: Button) {
        // Letting go of the timeline returns to the present, unless it was only clicked.
        if self.mouse.on_timeline {
            self.mouse.on_timeline = false;
            self.let_go_of_timeline();
        }
        let pressed = self.mouse.pressed.take();
        self.mouse.parting = false;
        let Some((b, _)) = pressed.filter(|p| p.0 == button) else { return };
        let at = self.share(self.mouse.at);
        let (dragged, shape, clock) = (self.mouse.dragged, self.size[0] / self.size[1], self.clock);
        match self.at {
            Where::Game => {
                if b == Button::Left && self.run.as_ref().is_some_and(|r| matches!(r.placing, Some(Placing::Brush { .. }))) { self.painted(); return; }
                if b == Button::Left && self.run.as_ref().is_some_and(|r| matches!(r.placing, Some(Placing::Area { .. }))) { self.shut_in(); return; }
                if dragged { return; }
                if b == Button::Right {
                    // The other button lets go: of what is being placed, and of the panel.
                    // Of a way only its last bend, as long as there is another.
                    if let Some(run) = &mut self.run {
                        match &mut run.placing {
                            Some(Placing::Way { points, .. }) if points.len() > 1 => { points.pop(); }
                            Some(_) => {
                                run.placing = None;
                                run.preview = None;
                            }
                            None => run.show(None),
                        }
                    }
                    return;
                }
                let twice = self.mouse.clicked.is_some_and(|(p, t)| clock - t < TWICE_S && (p[0] - self.mouse.at[0]).abs() + (p[1] - self.mouse.at[1]).abs() < 8.0);
                self.mouse.clicked = Some((self.mouse.at, clock));
                self.click(at, twice);
            }
            Where::Planets => {
                let hold = self.globe.hold.take();
                if dragged || b != Button::Left { return; }
                let Some(place) = self.globe.pick(at, shape) else { return };
                if self.globe.planet.is_none() || self.globe.making.is_some() || self.globe.age.is_some() { return; }
                // What the place is like, and a region put down there unless one lies there.
                self.globe.place = self.globe.planet.as_ref().map(|p| p.place(place));
                if hold == Some(Hold::Ball) { self.act(Act::PickRegion(place)); }
            }
            _ => {}
        }
    }

    fn wheel(&mut self, by: f32) {
        // The names of towns lie over the land and do not keep the wheel from it.
        if self.over && (self.at != Where::Game || self.on_a_panel()) { return; }
        let at = self.share(self.mouse.at);
        let times = f64::from(-by * 0.16).exp();
        match self.at {
            Where::Game => if let Some(run) = &mut self.run { run.camera.zoom(times, Some(at)); },
            Where::Planets => self.globe.zoom(times),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- a click on the map

    fn click(&mut self, at: [f32; 2], twice: bool) {
        let moves = self.moves;
        let Some(run) = &mut self.run else { return };
        let Some(sight) = run.sight.clone() else { return };
        // The marks of a map view lie over the land and stand for something: whoever clicks on one means that.
        let free = run.placing.is_none() && run.tool.is_none();
        let marked = if free { self.mark_under(at) } else { None };
        let Some(run) = &mut self.run else { return };
        let hit = marked.or_else(|| run.stage.pick(&sight, &run.camera.now, at));
        let Some((thing, spot)) = hit else { return };
        if run.placing.is_some() { self.place_at(spot, twice); return; }
        // Choosing the other end of a way, or whatever a tool asks for.
        if let (Thing::Town(t), Some(tool)) = (thing, &run.tool)
            && tool.what == "way"
            && tool.thing != thing
        {
            self.act(Act::Tool(Pick::Town(t)));
            return;
        }
        run.spot = Some(spot);
        run.mover = if marked.is_some() { None } else { moving_at(run, spot, moves) };
        let thing = run.mover.as_ref().map_or(thing, |m| m.of);
        let thing = meant(&sight, thing);
        let changing = self.mouse.changing;
        self.act(Act::Choose(thing));
        // On the map as on a card: with the key for changing held, all that can be changed about the thing.
        if changing { self.act(Act::ChangeHere(thing, "", None)); } else if twice { self.act(Act::GoTo(thing)); }
    }

    /// The disc or the square of a map view that lies under the pointer, the smallest of several, as they lie on one another: what it
    /// stands for, and where. A ring is open, and through it one points at the land.
    fn mark_under(&self, at: [f32; 2]) -> Option<(Thing, Spot)> {
        let run = self.run.as_ref()?;
        let mut there: Vec<&Disc> = Vec::new();
        for l in &run.layers {
            match l {
                Layer::Discs { discs } => there.extend(discs),
                Layer::Parted { at: line, left, right } => for l in if at[0] < *line { left } else { right } {
                    if let Layer::Discs { discs } = l { there.extend(discs); }
                },
                _ => {}
            }
        }
        let p = [at[0] * self.size[0], at[1] * self.size[1]];
        let under = |d: &&Disc| !d.ring && self.seen(run, d.at, 0.0).is_some_and(|s| {
            let off = [(s[0] - p[0]).abs(), (s[1] - p[1]).abs()];
            (if d.square { off[0].max(off[1]) } else { off[0].hypot(off[1]) }) <= (d.across / 2.0).max(TREMBLES)
        });
        there.into_iter().filter(under).min_by(|a, b| a.across.total_cmp(&b.across)).and_then(|d| Some((d.of?, d.at)))
    }

    /// Puts down what is in the hand.
    fn place_at(&mut self, spot: Spot, twice: bool) {
        let Some(run) = &mut self.run else { return };
        let edit = match &mut run.placing {
            Some(Placing::Town { people }) => EditWhat::FoundTown { at: spot, people: *people },
            Some(Placing::Works { recipe, size }) => EditWhat::FoundWorks { at: spot, recipe: *recipe, size: *size },
            Some(Placing::Public { build, size }) => EditWhat::Public { at: spot, build: *build, size: *size },
            Some(Placing::Way { points, .. }) => {
                // A town is an end. On open land it is a bend, and a second click there ends it.
                let last = points.last().copied();
                let again = twice && points.len() > 1;
                let in_town = run.sight.as_ref().and_then(|s| town_at(s, spot));
                let spot = in_town.unwrap_or(spot);
                if !again && last.is_none_or(|l| l.far(spot) > 50.0) { points.push(spot); }
                if points.len() > 1 && (again || in_town.is_some()) { self.end_way(); }
                return;
            }
            Some(Placing::Brush { .. } | Placing::Area { .. }) | None => return,
        };
        run.placing = None;
        run.spot = Some(spot);
        self.act(Act::Edit(edit));
    }

    /// The way ends where it was clicked last. Its line and its cost stand on the panel, which has
    /// the buttons.
    pub(crate) fn end_way(&mut self) {
        let Some(run) = &mut self.run else { return };
        let Some(Placing::Way { kind, points }) = run.placing.take() else { return };
        let Some(sight) = run.sight.clone().filter(|_| points.len() > 1) else { return };
        let (game, shown) = (run.player.game(), run.standing.shown);
        match &mut run.preview {
            Some(p) if p.kind == kind => {
                p.done = true;
                if p.points != points { p.ask(game, shown, &sight, points); }
            }
            other => *other = Some(Preview::start(game, shown, &sight, kind, points, true)),
        }
    }

    /// While a way is drawn, the line to where the pointer rests is looked for again and again: one
    /// question at a time, and the next when the pointer has gone some way on.
    pub(crate) fn draw_on(&mut self) {
        let here = self.run.as_ref().and_then(|run| crate::camera::ground(&run.camera.now, self.share(self.mouse.at))).map(|g| Spot::from_m(g[0], g[1]));
        let (over, rests) = (self.over || !self.mouse.there, self.clock - self.mouse.still > 0.12);
        let Some(run) = &mut self.run else { return };
        let Some(Placing::Way { kind, points }) = &run.placing else { return };
        let (Some(sight), Some(here)) = (run.sight.clone(), here) else { return };
        if points.is_empty() || over || !rests || run.preview.as_ref().is_some_and(|p| p.coming.is_some()) { return; }
        let here = town_at(&sight, here).unwrap_or(here);
        let mut to = points.clone();
        if to.last().is_none_or(|l| l.far(here) > 50.0) { to.push(here); }
        if to.len() < 2 { return; }
        let (kind, game, shown) = (*kind, run.player.game(), run.standing.shown);
        match &mut run.preview {
            Some(p) if p.kind == kind => {
                let near = p.points.len() == to.len() && p.points.iter().zip(&to).all(|(a, b)| a.far(*b) < 0.004 * run.camera.now.far.max(1.0));
                if !near { p.ask(game, shown, &sight, to); }
            }
            other => *other = Some(Preview::start(game, shown, &sight, kind, to, false)),
        }
    }

    /// The line round an area is closed where the button was let go. One that shuts nothing in is drawn
    /// again.
    fn shut_in(&mut self) {
        let Some(run) = &mut self.run else { return };
        let Some(present) = run.player.present().or(run.sight.clone()) else { return };
        let Some(Placing::Area { points }) = &mut run.placing else { return };
        let area = crate::area::Area::of(points, &present);
        points.clear();
        let Some(area) = area else { return };
        run.area = Some(std::sync::Arc::new(area));
        run.placing = None;
        run.show(Some(Side::Area));
    }

    fn painted(&mut self) {
        let Some(run) = &mut self.run else { return };
        let Some(sight) = run.sight.clone() else { return };
        let Some(Placing::Brush { stroke, wide_m, points }) = &mut run.placing else { return };
        let edge = painted(points, *wide_m);
        points.clear();
        let edits = edge.map(|e| stroke.edits(e, &sight)).unwrap_or_default();
        // The brush stays in the hand for the next stroke.
        for e in edits { self.act(Act::Edit(e)); }
    }

    // ---------------------------------------------------------------- keys

    fn key(&mut self, key: KeyName, down: bool, shift: bool, ctrl: bool) {
        if !down { self.down.lift(&key); return; }
        // The page of settings waits for a key to give to something.
        if let Some(what) = self.key_for.take() {
            if key != KeyName::Escape {
                let written = keys::written(&key, shift, ctrl);
                // One key does one thing: whoever had it goes without.
                for k in self.settings.keys.values_mut() { if *k == written { k.clear(); } }
                self.settings.keys.insert(what, written);
            }
            return;
        }
        if self.sure.is_some() {
            match key {
                KeyName::Enter => self.act(Act::Yes),
                KeyName::Escape => self.act(Act::No),
                _ => {}
            }
            return;
        }
        if key == KeyName::Escape { self.act(Act::Close); return; }
        let Some(what) = keys::does(&self.settings.keys, &key, shift, ctrl).map(str::to_string) else { return };
        if self.down.press(&what, key) { return; }
        self.pressed(&what);
    }

    /// Enter closes what was typed, by what it was typed into.
    fn enter(&mut self, name: &str) {
        match (self.at, name) {
            (Where::Start, "surprise.number") => if let Some(n) = pages::surprise::number_of(self.typed(name)) { self.act(Act::Put("surprise.go".to_string(), n.to_string())); },
            (Where::Game, "note") => self.act(Act::KeepNote),
            (Where::Game, "tool.text" | "tool.amount" | "tool.find") => self.act(Act::DoTool),
            (Where::Game, "find") => {
                let first = self.game_ctx().and_then(|c| pages::find::first(&c));
                if let Some(act) = first { self.act(act); }
            }
            _ => {}
        }
    }

    fn pressed(&mut self, what: &str) {
        if what == "full_screen" { self.settings.full_screen = !self.settings.full_screen; return; }
        // A planet has a past that plays as well.
        if self.at == Where::Planets && what == "play" { self.act(Act::PlayAges); return; }
        if self.at != Where::Game { return; }
        match what {
            "play" => self.act(Act::PlayPause),
            "faster" => self.act(Act::Faster),
            "slower" => self.act(Act::Slower),
            "month_on" => self.act(Act::Step(1)),
            "month_back" => self.act(Act::Step(-1)),
            "year_on" => self.act(Act::Step(12)),
            "year_back" => self.act(Act::Step(-12)),
            "whole" => if let Some(run) = &mut self.run { run.camera.whole(); },
            "views" => if let Some(run) = &mut self.run { run.maps_out = !run.maps_out; run.hidden = false; },
            "slice" => { let open = self.run.as_ref().is_some_and(|r| r.cut.is_none()); self.act(Act::Slice(open)); }
            "note" => { self.act(Act::WriteNote); self.focus = Some(crate::parts::id("note")); }
            "back" => self.act(Act::Back),
            "undo" => self.act(Act::Order(Order::Undo)),
            "find" => { self.act(Act::Show(Side::Find)); self.focus = Some(crate::parts::id("find")); }
            "save" => self.act(Act::Order(Order::SaveNow)),
            "hide" => { let hide = self.run.as_ref().is_some_and(|r| !r.hidden); self.act(Act::HideAll(hide)); }
            "picture" => self.act(Act::Picture),
            "ideas" => self.act(Act::Open(crate::Page::Ideas)),
            "night" => { let on = self.run.as_ref().is_some_and(|r| r.hour.is_none()); self.act(Act::Hour(on.then_some(crate::EVENING))); }
            "focus" => { let on = self.settings.narrow_focus; self.act(Act::Setting("narrow_focus".to_string(), if on { "no" } else { "yes" }.to_string())); }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- drawn over the picture

    /// Outlines, stakes and the brush: under the panels, over the land.
    pub(crate) fn draw_over(&self, sheet: &mut Sheet) {
        let mut marks: Vec<Shape> = Vec::new();
        let [w, h] = self.size;
        let shape = w / h;
        match self.at {
            Where::Planets | Where::Beginning | Where::Loading => {
                let g = &self.globe;
                if g.age.is_none() && g.making.is_none()
                    && let Some(region) = &g.region
                {
                    for line in globe::outline(region, &g.eye, g.radius_km(), shape) {
                        let points: Vec<[f32; 2]> = line.into_iter().map(|p| [p[0] * w, p[1] * h]).collect();
                        marks.push(Shape::Line { points: points.clone(), wide: 4.0, colour: inks::faint(inks::brown(), 0.35), dash: 0.0 });
                        marks.push(Shape::Line { points, wide: 2.0, colour: inks::gold(), dash: 0.0 });
                    }
                }
            }
            Where::Game => if let Some(run) = &self.run { self.over_region(run, &mut marks); },
            _ => {}
        }
        if !marks.is_empty() { sheet.shapes.splice(0..0, marks); }
    }

    /// Where a spot of the region is seen, in points. Hills are drawn taller than life.
    pub(crate) fn seen(&self, run: &Running, at: Spot, up_m: f64) -> Option<[f32; 2]> {
        let sight = run.sight.as_ref()?;
        let eye = &run.camera.now;
        let hills = f64::from(self.settings.hills);
        let looked = run.stage.stands_on(sight, eye);
        let (x, y) = at.m();
        let up = (f64::from(sight.land.height(at)) + up_m - looked) * hills;
        let (p, _) = on_window(eye, [x, y], up)?;
        Some([p[0] * self.size[0], p[1] * self.size[1]])
    }

    /// The scale at the left of the face of a cut: where the ground is, and where each round number of metres under it. The first is the
    /// ground itself, and the last the foot.
    pub(crate) fn depths(&self, run: &Running) -> Vec<([f32; 2], f64)> {
        /// So far from the edge of the free window, and at least so far from one mark to the next.
        const IN: f32 = 26.0;
        const APART: f32 = 46.0;
        let (Some(face), Some(sight)) = (run.cut.as_ref().and_then(|c| c.face.as_ref()), &run.sight) else { return Vec::new() };
        let free = self.free_window(run);
        let spot = |t: f64| Spot::from_m(face.ends[0][0] + (face.ends[1][0] - face.ends[0][0]) * t, face.ends[0][1] + (face.ends[1][1] - face.ends[0][1]) * t);
        // Where along the face the scale stands: halved and halved again, for it is seen from left to right.
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for _ in 0..24 {
            let t = (lo + hi) / 2.0;
            match self.seen(run, spot(t), 0.0) { Some(p) if p[0] > free.x + IN => hi = t, _ => lo = t }
        }
        // On the land, if that begins further to the right.
        let Some(at) = (0..40).map(|n| spot(lo + (1.0 - lo) * 0.02 * f64::from(n))).find(|s| sight.land.tract_at(*s).is_some()) else { return Vec::new() };
        let under = (f64::from(sight.land.height(at)) - face.foot_m) / face.times;
        let place = |m: f64| self.seen(run, at, -m * face.times);
        if under <= 0.0 { return Vec::new(); }
        let (Some(top), Some(foot)) = (place(0.0), place(under)) else { return Vec::new() };
        let least = f64::from(APART / (foot[1] - top[1]).max(1.0)) * under;
        if least > under { return Vec::new(); }
        let ten = 10f64.powf(least.log10().floor());
        let step = [1.0, 2.0, 5.0, 10.0].map(|n| n * ten).into_iter().find(|s| *s >= least).unwrap_or(ten * 10.0);
        (0..).map(|n| f64::from(n) * step).take_while(|m| *m <= under).chain(std::iter::once(under)).filter_map(|m| Some((place(m)?, m))).collect()
    }

    fn over_region(&self, run: &Running, marks: &mut Vec<Shape>) {
        let scale = self.depths(run);
        if let (Some(first), Some(last)) = (scale.first(), scale.last()) {
            marks.push(Shape::Line { points: vec![first.0, last.0], wide: 1.6, colour: inks::light(), dash: 0.0 });
            for (p, _) in &scale[..scale.len() - 1] { marks.push(Shape::Line { points: vec![*p, [p[0] + 9.0, p[1]]], wide: 1.6, colour: inks::light(), dash: 0.0 }); }
        }
        let line = |spots: &[Spot], closed: bool| -> Vec<Vec<[f32; 2]>> {
            let mut out = vec![Vec::new()];
            let all = spots.iter().chain(spots.first().filter(|_| closed));
            for s in all {
                match self.seen(run, *s, 0.0) {
                    Some(p) => out.last_mut().expect("never empty").push(p),
                    None => out.push(Vec::new()),
                }
            }
            out.retain(|l| l.len() > 1);
            out
        };
        // The line across the window between two maps, with something to hold it by.
        if run.beside.is_some() {
            let x = run.parted * self.size[0];
            marks.push(Shape::Line { points: vec![[x, 0.0], [x, self.size[1]]], wide: 3.0, colour: inks::navy(), dash: 0.0 });
            marks.push(Shape::Disc { at: [x, self.size[1] / 2.0], across: 18.0, fill: inks::navy(), edge: Some((2.0, inks::pale())), from: 0.0, to: 1.0 });
        }
        // Where the window cuts off a flow, an arrow in its own ink.
        for l in self.leaving(run) {
            let (tip, back) = (l.at, [l.at[0] - l.way[0] * 13.0, l.at[1] - l.way[1] * 13.0]);
            let side = [-l.way[1] * 8.0, l.way[0] * 8.0];
            for (wide, colour) in [(6.5, inks::light()), (4.0, l.colour)] {
                marks.push(Shape::Line { points: vec![[back[0] + side[0], back[1] + side[1]], tip, [back[0] - side[0], back[1] - side[1]]], wide, colour, dash: 0.0 });
            }
        }
        // Edits set for a later day have a stake on their ground.
        for (_, edit) in run.game.history(run.standing.played).into_iter().flat_map(|h| h.to_come(run.standing.day)) {
            let Some(at) = pages::edits::where_is(run, &edit.what) else { continue };
            let (Some(foot), Some(top)) = (self.seen(run, at, 0.0), self.seen(run, at, run.camera.now.far * 0.02)) else { continue };
            marks.push(Shape::Line { points: vec![foot, top], wide: 3.0, colour: inks::brown(), dash: 0.0 });
            marks.push(Shape::Box { at: Rect { x: top[0], y: top[1], w: 16.0, h: 10.0 }, fill: inks::orange(), round: 1.0, edge: None, shadow: 0.0 });
        }
        // Notes, as small discs.
        for n in &run.game.notes {
            if let Some(p) = self.seen(run, n.at, 0.0) { marks.push(Shape::Disc { at: p, across: 9.0, fill: inks::gold(), edge: Some((1.5, inks::brown())), from: 0.0, to: 1.0 }); }
        }
        // A way before it is built.
        if let Some(p) = &run.preview {
            match p.sketch() {
                Some(s) => {
                    for l in line(&s.line.line.0, false) { marks.push(Shape::Line { points: l, wide: 5.0, colour: inks::orange(), dash: 0.0 }); }
                    let mut along = vec![0.0f64];
                    for w in s.line.line.0.windows(2) { along.push(along.last().copied().unwrap_or(0.0) + w[0].far(w[1])); }
                    for piece in &s.line.pieces {
                        // Where it leaves the ground: over it in white, under it dashed.
                        let (colour, dash) = match piece.what {
                            ways::PieceWhat::Bridge | ways::PieceWhat::Viaduct | ways::PieceWhat::Ferry => (inks::light(), 0.0),
                            ways::PieceWhat::Tunnel => (inks::brown(), 5.0),
                            ways::PieceWhat::Rope => (inks::light(), 5.0),
                            _ => continue,
                        };
                        let (from, to) = (f64::from(piece.from_m), f64::from(piece.to_m));
                        let mut part: Vec<Spot> = s.line.line.at(from).map(|x| x.0).into_iter().collect();
                        part.extend(s.line.line.0.iter().zip(&along).filter(|(_, a)| **a > from && **a < to).map(|x| *x.0));
                        part.extend(s.line.line.at(to).map(|x| x.0));
                        for l in line(&part, false) { marks.push(Shape::Line { points: l, wide: 3.0, colour, dash }); }
                    }
                }
                None => {
                    for l in line(&p.points, false) { marks.push(Shape::Line { points: l, wide: 2.0, colour: inks::orange(), dash: 6.0 }); }
                }
            }
            for at in &p.points {
                if let Some(at) = self.seen(run, *at, 0.0) { marks.push(Shape::Disc { at, across: 9.0, fill: inks::orange(), edge: Some((1.5, inks::brown())), from: 0.0, to: 1.0 }); }
            }
        }
        // An area, while it is drawn and once it is there.
        if let Some(a) = run.area.as_ref().filter(|_| run.side == Some(Side::Area)) {
            for l in line(&a.edge.0, true) { marks.push(Shape::Line { points: l, wide: 2.5, colour: inks::orange(), dash: 0.0 }); }
        }
        match &run.placing {
            Some(Placing::Area { points }) if points.len() > 1 => {
                for l in line(points, false) { marks.push(Shape::Line { points: l, wide: 2.0, colour: inks::orange(), dash: 0.0 }); }
                // What would close it.
                if let (Some(a), Some(b)) = (self.seen(run, points[0], 0.0), self.seen(run, points[points.len() - 1], 0.0)) { marks.push(Shape::Line { points: vec![b, a], wide: 1.5, colour: inks::orange(), dash: 6.0 }); }
            }
            Some(Placing::Brush { points, wide_m, .. }) => {
                let here = crate::camera::ground(&run.camera.now, self.share(self.mouse.at)).map(|g| Spot::from_m(g[0], g[1]));
                let ring = if points.is_empty() { here.and_then(|p| painted(&[p], *wide_m)) } else { painted(points, *wide_m) };
                if let Some(ring) = ring {
                    for l in line(&ring.0, true) { marks.push(Shape::Line { points: l, wide: 2.0, colour: inks::orange(), dash: 0.0 }); }
                }
            }
            Some(Placing::Way { points, .. }) if !points.is_empty() => {
                for l in line(points, false) { marks.push(Shape::Line { points: l, wide: 1.5, colour: inks::orange(), dash: 6.0 }); }
                if let Some(p) = points.last().and_then(|p| self.seen(run, *p, 0.0)).filter(|_| !self.over) { marks.push(Shape::Line { points: vec![p, self.mouse.at], wide: 1.5, colour: inks::orange(), dash: 6.0 }); }
            }
            Some(_) if !self.over => {
                marks.push(Shape::Disc { at: self.mouse.at, across: 22.0, fill: inks::NONE, edge: Some((2.0, inks::orange())), from: 0.0, to: 1.0 });
            }
            _ => {}
        }
        // Whatever the view goes along with has a ring round it.
        if let Some(f) = &run.camera.follow {
            let (at, _) = f.at(self.moves);
            if let Some(p) = self.seen(run, Spot::from_m(at[0], at[1]), 0.0) {
                marks.push(Shape::Disc { at: p, across: 34.0, fill: inks::NONE, edge: Some((2.0, inks::gold())), from: 0.0, to: 1.0 });
            }
        }
    }
}

/// The middle of the town that a spot lies in, for whatever leads there.
fn town_at(sight: &record::Sight, spot: Spot) -> Option<Spot> {
    let within = |t: &board::TownLine| maths::sqrt(t.built_m2.max(30_000) as f64 / maths::PI).max(400.0);
    sight.board.towns_alive().map(|(_, t)| (t.middle.far(spot), t)).filter(|(far, t)| *far < within(t)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, t)| t.middle)
}

/// The train, cart or herd that a click fell on, if one passed there just then.
fn moving_at(run: &Running, spot: Spot, seconds: f32) -> Option<Follow> {
    let (x, y) = spot.m();
    let mut best: Option<(f64, Follow)> = None;
    for patch in run.stage.with_doings() {
        for m in &patch.movers {
            let Some(at) = mover_at(m, patch.from, seconds) else { continue };
            let off = (at[0] - x).hypot(at[1] - y);
            if off < run.camera.now.far * 0.012 && best.as_ref().is_none_or(|b| off < b.0) {
                best = Follow::of(m, patch.from).map(|f| (off, f));
            }
        }
    }
    best.map(|b| b.1)
}

/// The thing itself, before the ground it stands on: the works on its site, the way over
/// its strip.
fn meant(sight: &record::Sight, thing: Thing) -> Thing {
    let Thing::Site(id) = thing else { return thing };
    if let Some(land::SiteUse::Way(l)) = sight.land.sites.get(id).map(|s| s.what) { return Thing::Link(l); }
    scene::works_of(sight, id).map_or(thing, Thing::Works)
}
