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
use ui::{Button, Doing, KeyName};

#[derive(Default)]
pub(crate) struct Mouse {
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
                Doing::Typed(_) | Doing::Resized(_) => {}
            }
        }
        self.over = over;
        if std::mem::take(&mut self.entered) { self.enter(); any = true; }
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
                if let (Some(Placing::Brush { points, .. }), Button::Left) = (&mut run.placing, button) {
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
                if dragged { return; }
                if b == Button::Right {
                    // The other button lets go: of what is being placed, and of the panel.
                    if let Some(run) = &mut self.run
                        && run.placing.take().is_none()
                    {
                        run.show(None);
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
        let hit = run.stage.pick(&sight, &run.camera.now, at);
        let Some((thing, spot)) = hit else { return };
        if run.placing.is_some() { self.place_at(spot); return; }
        // Choosing the other end of a way, or whatever a tool asks for.
        if let (Thing::Town(t), Some(tool)) = (thing, &run.tool)
            && tool.what == "way"
            && tool.thing != thing
        {
            self.act(Act::Tool(Pick::Town(t)));
            return;
        }
        run.spot = Some(spot);
        run.mover = moving_at(run, spot, moves);
        let thing = run.mover.as_ref().map_or(thing, |m| m.of);
        let thing = meant(&sight, thing);
        self.act(Act::Choose(thing));
        if twice { self.act(Act::GoTo(thing)); }
    }

    /// Puts down what is in the hand.
    fn place_at(&mut self, spot: Spot) {
        let Some(run) = &mut self.run else { return };
        let edit = match &mut run.placing {
            Some(Placing::Town { people }) => EditWhat::FoundTown { at: spot, people: *people },
            Some(Placing::Works { recipe, size }) => EditWhat::FoundWorks { at: spot, recipe: *recipe, size: *size },
            Some(Placing::Public { build, size }) => EditWhat::Public { at: spot, build: *build, size: *size },
            Some(Placing::Way { kind, from }) => {
                let Some(first) = *from else { *from = Some(spot); return };
                let kind = *kind;
                run.placing = None;
                // The line and its cost are shown first; the panel has the button.
                run.preview = run.sight.as_ref().map(|s| Preview::start(s, kind, [first, spot]));
                return;
            }
            Some(Placing::Brush { .. }) | None => return,
        };
        run.placing = None;
        run.spot = Some(spot);
        self.act(Act::Edit(edit));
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
        if !down {
            if let Some(what) = keys::does(&self.settings.keys, &key, false, false).map(str::to_string) { self.down.lift(&what); }
            return;
        }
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
        if self.down.press(&what) { return; }
        self.pressed(&what);
    }

    /// Enter closes what was typed, by what it was typed into.
    fn enter(&mut self) {
        if self.at != Where::Game {
            if self.at == Where::Start
                && let Some(n) = pages::surprise::number_of(self.typed("surprise.number"))
            {
                self.act(Act::Put("surprise.go".to_string(), n.to_string()));
            }
            return;
        }
        let Some(run) = &self.run else { return };
        if run.writing.is_some() {
            self.act(Act::KeepNote);
        } else if run.tool.is_some() {
            self.act(Act::DoTool);
        } else if !self.typed("find").is_empty() {
            let first = self.game_ctx().and_then(|c| pages::find::first(&c));
            if let Some(act) = first { self.act(act); }
        }
    }

    fn pressed(&mut self, what: &str) {
        if what == "full_screen" { self.settings.full_screen = !self.settings.full_screen; return; }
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
        let looked = f64::from(sight.land.height(Spot::from_m(eye.at[0], eye.at[1])));
        let (x, y) = at.m();
        let up = (f64::from(sight.land.height(at)) + up_m - looked) * hills;
        let (p, _) = on_window(eye, [x, y], up)?;
        Some([p[0] * self.size[0], p[1] * self.size[1]])
    }

    fn over_region(&self, run: &Running, marks: &mut Vec<Shape>) {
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
            match &p.plan {
                Some(Some((plan, _))) => {
                    for l in line(&plan.line.0, false) { marks.push(Shape::Line { points: l, wide: 5.0, colour: inks::orange(), dash: 0.0 }); }
                }
                _ => {
                    for l in line(&p.ends, false) { marks.push(Shape::Line { points: l, wide: 2.0, colour: inks::orange(), dash: 6.0 }); }
                }
            }
        }
        match &run.placing {
            Some(Placing::Brush { points, wide_m, .. }) => {
                let here = crate::camera::ground(&run.camera.now, self.share(self.mouse.at)).map(|g| Spot::from_m(g[0], g[1]));
                let ring = if points.is_empty() { here.and_then(|p| painted(&[p], *wide_m)) } else { painted(points, *wide_m) };
                if let Some(ring) = ring {
                    for l in line(&ring.0, true) { marks.push(Shape::Line { points: l, wide: 2.0, colour: inks::orange(), dash: 0.0 }); }
                }
            }
            Some(Placing::Way { from: Some(from), .. }) => {
                if let Some(p) = self.seen(run, *from, 0.0) { marks.push(Shape::Line { points: vec![p, self.mouse.at], wide: 2.0, colour: inks::orange(), dash: 6.0 }); }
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

/// The train, cart or herd that a click fell on, if one passed there just then.
fn moving_at(run: &Running, spot: Spot, seconds: f32) -> Option<Follow> {
    let (x, y) = spot.m();
    let mut best: Option<(f64, Follow)> = None;
    for patch in run.stage.patches() {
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
    sight.board.works.iter().find(|(_, w)| w.site == Some(id)).map_or(thing, |(w, _)| Thing::Works(w))
}
