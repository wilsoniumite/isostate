//! The houses of four climates that the earlier version did not know: the steep roof of the north,
//! the white house of dry summers, the court under a flat roof of the desert, and the raised house
//! of the rains.
//!
//! These were drawn for this game, with the building kit of the earlier version, so that a street of
//! them has the same doors, panes and eaves as a street of the others.

use crate::houses::{Asked, Built, site};
use crate::old::colour::shade;
use crate::old::forms::flat_roof;
use crate::old::kit::{End, FOOT, Kit, Open, Opening, Over, Range, RoofSpec, STOREY, Side, Wall};
use crate::old::{Model, Rgba};
use crate::stuff::palette;
use crate::taken::units;
use kit::{Ink, Style};

/// The windows of a wall so long, a row to each floor, and a door in the middle bay of the lowest.
struct Row { len: f32, floors: usize, from: f32, bay: f32, pane: [f32; 2], sill: f32, kind: Open, door: Option<(Open, [f32; 2])> }

impl Row {
    fn openings(&self) -> Vec<Opening> {
        let n = ((self.len / self.bay).round() as usize).max(1);
        let mut out = Vec::new();
        for s in 0..self.floors {
            for i in 0..n {
                let u = self.len * (i as f32 + 0.5) / n as f32;
                match self.door {
                    Some((kind, [w, h])) if s == 0 && i == n / 2 => out.push(Opening { u, y: self.from + FOOT, w, h, kind }),
                    _ => out.push(Opening { u, y: self.from + s as f32 * STOREY + self.sill, w: self.pane[0], h: self.pane[1], kind: self.kind }),
                }
            }
        }
        out
    }
}

impl Asked<'_> {
    fn model(&self, draw: impl FnOnce(&mut Kit)) -> Model {
        let mut m = Model::default();
        let here = site();
        draw(&mut Kit::new(&mut m.solid, &here, &self.dress.palette, self.level, 0.0));
        m
    }
    fn wall(&self, plinth: bool) -> Wall {
        let p = &self.dress.palette;
        let base = palette();
        let col = match (self.house.style, self.house.wall) {
            // A town of these is white from end to end.
            (Style::WhiteLowTile, Ink::Limewash) => shade(*base.walls.limewash, 0.97 + 0.03 * self.r(5)),
            // The north builds in boards, and paints them with the red of its copper mines, in ochre
            // or not at all.
            (Style::SteepNorth, Ink::DarkTimber | Ink::Timber) => [*base.brick.barn, *base.timber.boards, *base.timber.barn_tarred, *base.brick.barn, *base.walls.ochre][(self.r(7) * 5.0) as usize % 5],
            _ => self.dress.wall,
        };
        Wall { col, plinth: plinth.then(|| *p.stone.plinth), frame: *p.walls.window_frame, sill: *p.stone.sill }
    }
    fn paint(&self, n: i32) -> Rgba { crate::old::colour::pick(&self.dress.palette.walls.door_paints, self.r(n)) }

    /// Snow slides off it: the roof is as high as the walls, its gable to the street and its white
    /// boards at every edge. A window under the ridge gives light to where one sleeps.
    pub(crate) fn steep_north(&self) -> Built {
        let floors = usize::from(self.storeys.clamp(1, 4));
        let (hw, hd) = (self.w * 0.5, self.d.min(self.w * 1.35) * 0.5);
        let h = floors as f32 * STOREY + 0.003;
        let joined = self.joined();
        let m = self.model(|k| {
            let wall = self.wall(true);
            let white = wall.frame;
            // The ridge runs to the back, but along the street where the next house leans on it.
            let rg = if joined { Range::rect(-hw, hw, -hd, hd) } else { Range::rect_across(-hw, hw, -hd, hd) };
            let row = |len: f32, door: bool| Row { len, floors, from: 0.0, bay: units(2.5), pane: [0.0066, 0.0084], sill: 0.0068, kind: Open::Casement, door: door.then(|| (Open::Door { paint: self.paint(4), over: Over::Hood }, [0.0056, 0.0132])) }.openings();
            let (front, side, back) = (row(hw * 2.0, true), row(hd * 2.0, false), row(hw * 2.0, false));
            let (f, s, b) = (Side::free(&front), Side::free(&side), Side::free(&back));
            let sides = if joined { [f, if self.house.joined[0] { Side::NONE } else { s }, b, if self.house.joined[1] { Side::NONE } else { s }] } else { [s, b, s, f] };
            k.walls(&rg, -k.drop(&rg), h, &wall, sides, true, true);
            let rise = rg.dep * 0.5 * (1.22 + 0.16 * self.r(3));
            let ends = [End::Gable, End::Gable];
            k.roof(&rg, &RoofSpec { h, rise, eaves: 0.0042, verge: if joined { 0.0 } else { 0.0046 }, ends, col: self.dress.tile, gable: wall.col, thick: 0.0016 });
            if !k.far() && !joined {
                // The light in the gable, and the boards that close every corner.
                let gable = |k: &mut Kit, side: usize| {
                    let (w, y, tall) = (0.0056, h + rise * 0.18, 0.0085);
                    k.strip(&rg, side, hw - w * 0.5 - 0.0011, hw + w * 0.5 + 0.0011, y - 0.0011, y + tall + 0.0011, 0.0005, white);
                    k.strip(&rg, side, hw - w * 0.5, hw + w * 0.5, y, y + tall, 0.0009, *k.pal.glass.window);
                };
                gable(k, 3);
                gable(k, 1);
                for i in 0..4 {
                    let len = rg.face(i).len;
                    for u in [0.0, len - 0.0016] { k.strip(&rg, i, u, u + 0.0016, 0.0, h, 0.0006, white); }
                }
            }
            let stone = *k.pal.stone.plinth;
            let brick = if self.dress.upland { shade(stone, 0.92) } else { *k.pal.brick.chimney };
            let z = hd * (self.r(6) - 0.5) * 0.5;
            let (x, z) = if joined { (hw * 0.5, 0.0) } else { (0.0, z) };
            k.stack(x, z, 0.0064, 0.0058, h + rise * 0.6, h + rise + 0.0062, brick, 1);
        });
        Built::new(m, hd)
    }

    /// Thick walls, small windows behind shutters, and a roof that need carry no snow. At one end a
    /// lower part with arches to sit under when the sun is high.
    pub(crate) fn white_low_tile(&self) -> Built {
        let floors = usize::from(self.storeys.clamp(1, 4));
        let (hw, hd) = (self.w * 0.5, self.depth(0.8, 4.0) * 0.5);
        let h = floors as f32 * STOREY + 0.001;
        let joined = self.joined();
        let porch = if joined || self.w < units(8.0) { 0.0 } else { self.w * 0.32 };
        let left = self.turn % 2 == 0;
        let m = self.model(|k| {
            let wall = Wall { frame: *k.pal.timber.door, ..self.wall(false) };
            let (x0, x1) = if porch == 0.0 { (-hw, hw) } else if left { (-hw + porch, hw) } else { (-hw, hw - porch) };
            let shutter = self.paint(8);
            let row = |len: f32, door: bool| Row { len, floors, from: 0.0, bay: units(2.9), pane: [0.0046, 0.0072], sill: 0.0078, kind: Open::Casement, door: door.then(|| (Open::Leaves { paint: self.paint(4), round: true }, [0.0076, 0.0148])) }.openings();
            let body = Range::rect(x0, x1, -hd, hd);
            let (front, side, back) = (row(body.len, true), row(hd * 2.0, false), row(body.len, false));
            let end = |shut: bool| if shut { Side::NONE } else { Side::free(&side) };
            k.walls(&body, -k.drop(&body), h, &wall, [Side::free(&front), end(self.house.joined[0]), Side::free(&back), end(self.house.joined[1])], true, true);
            let rise = hd * 0.36;
            let close = if joined { End::Gable } else if self.turn % 3 == 0 { End::Hip } else { End::Gable };
            k.roof(&body, &RoofSpec { h, rise, eaves: 0.0034, verge: if joined { 0.0 } else { 0.0016 }, ends: [close, close], col: self.dress.tile, gable: wall.col, thick: 0.0014 });
            if !k.far() {
                for (side, ops) in [(0usize, &front), (2, &back)] {
                    for o in ops.iter().filter(|o| matches!(o.kind, Open::Casement)) {
                        for u in [o.u - o.w * 0.5 - 0.0027, o.u + o.w * 0.5 + 0.0003] { k.strip(&body, side, u, u + 0.0024, o.y, o.y + o.h, 0.0007, shutter); }
                    }
                }
            }
            if porch > 0.0 {
                let (a, b) = if left { (-hw, -hw + porch) } else { (hw - porch, hw) };
                let rg = Range::rect(a, b, -hd * 0.7, hd * 0.86);
                let low = STOREY * 0.94;
                let n = ((porch / units(1.9)).round() as usize).max(1);
                let arch = |len: f32, n: usize| (0..n).map(|i| Opening { u: len * (i as f32 + 0.5) / n as f32, y: FOOT, w: (len / n as f32) * 0.66, h: 0.0145, kind: Open::Arch }).collect::<Vec<_>>();
                let (f, e) = (arch(rg.len, n), arch(rg.dep, 2));
                let (right, west) = if left { (Side::NONE, Side::free(&e)) } else { (Side::free(&e), Side::NONE) };
                k.walls(&rg, -k.drop(&rg), low, &wall, [Side::free(&f), right, Side::PLAIN, west], true, true);
                let (one, two) = if left { (End::Party, End::Gable) } else { (End::Gable, End::Party) };
                k.roof(&rg, &RoofSpec { h: low, rise: rg.dep * 0.5 * 0.34, eaves: 0.003, verge: 0.0014, ends: [one, two], col: shade(self.dress.tile, 0.96), gable: wall.col, thick: 0.0014 });
            }
            let x = if left { x1 - 0.006 } else { x0 + 0.006 };
            k.stack(x, -hd * 0.3, 0.0062, 0.005, h + rise * 0.4, h + rise + 0.0042, wall.col, 0);
        });
        Built::new(m, hd)
    }

    /// Rooms round a court, with their backs to the street and the heat. Few windows look out and
    /// those are small and high. On some a tower catches the wind and leads it down.
    pub(crate) fn court_flat_roof(&self) -> Built {
        let floors = usize::from(self.storeys.clamp(1, 3));
        let (hw, hd) = (self.w * 0.5, self.d.min(self.w * 1.1) * 0.5);
        let h = floors as f32 * STOREY + 0.001;
        let parapet = 0.0042;
        let m = self.model(|k| {
            let wall = Wall { frame: *k.pal.timber.door, ..self.wall(false) };
            let flat = shade(wall.col, 0.9);
            let out = |len: f32, door: bool| Row { len, floors, from: 0.0, bay: units(3.2), pane: [0.0036, 0.005], sill: 0.0116, kind: Open::Casement, door: door.then(|| (Open::Leaves { paint: self.paint(4), round: true }, [0.0082, 0.0148])) }.openings();
            let within = |len: f32| Row { len, floors: 1, from: 0.0, bay: units(2.4), pane: [0.0092, 0.0142], sill: FOOT, kind: Open::Arch, door: None }.openings();
            let small = hw.min(hd) * 2.0 < units(8.5);
            let deep = if small { hd * 2.0 } else { (hw.min(hd) * 0.6).max(units(2.8)) };
            let mut parts = vec![(0u8, Range::rect(-hw, hw, hd - deep, hd))];
            if !small {
                parts.push((2, Range::rect(-hw, hw, -hd, -hd + deep)));
                parts.push((1, Range::rect(hw - deep, hw, -hd + deep, hd - deep)));
                parts.push((3, Range::rect(-hw, -hw + deep, -hd + deep, hd - deep)));
            }
            for (at, rg) in &parts {
                let (long, wide) = (rg.len, rg.dep);
                let (o, i, e, s) = (out(long, *at == 0), within(long), out(wide, false), within(wide));
                let (street, court, end, inner) = (Side::free(&o), Side::free(&i), Side::free(&e), Side::free(&s));
                let sides = match at {
                    _ if small => [street, end, street, end],
                    0 => [street, end, court, end],
                    2 => [court, end, street, end],
                    1 => [Side::NONE, end, Side::NONE, inner],
                    _ => [Side::NONE, inner, Side::NONE, end],
                };
                k.walls(rg, -k.drop(rg), h, &wall, sides, true, false);
                flat_roof(k, rg.cx - long * 0.5, rg.cx + long * 0.5, rg.cz - wide * 0.5, rg.cz + wide * 0.5, h, parapet, wall.col, flat);
            }
            if k.far() { return; }
            // Spouts throw the rare rain clear of the wall.
            for i in 0..3 { let x = hw * (i as f32 - 1.0) * 0.6 + 0.006; let (a, b) = (k.pt(x, h - 0.0012, hd - 0.001), k.pt(x, h - 0.0022, hd + 0.0042)); k.solid.beam(a, b, 0.0011, *k.pal.timber.scaffold_pole); }
            if self.turn % 3 == 0 {
                let (t, x, z, top) = (0.0068, -hw + deep * 0.5, -hd + deep * 0.5, h + 0.026);
                k.boxy(x - t, x + t, z - t, z + t, h, top, wall.col, Some(flat));
                let dark = *k.pal.smoke.soot;
                let tower = Range::rect(x - t, x + t, z - t, z + t);
                for side in 0..4 { for n in 0..3 { let u = t * 2.0 * (n as f32 + 0.5) / 3.0; k.strip(&tower, side, u - 0.0012, u + 0.0012, top - 0.0135, top - 0.002, 0.0006, dark); } }
            }
        });
        Built::new(m, hd)
    }

    /// On posts, so that the floods go under it and the wind too, with a roof that reaches far out
    /// over a gallery along the front.
    pub(crate) fn raised_deep_eaves(&self) -> Built {
        let floors = usize::from(self.storeys.clamp(1, 4));
        let hw = self.w * 0.5;
        let deep = self.depth(0.85, 4.5);
        let gallery = (deep * 0.24).min(units(1.9));
        // The floor lies high over wet ground. A taller house stands lower.
        let up = units(if floors == 1 { 1.25 } else if floors == 2 { 0.95 } else { 0.6 });
        let h = up + floors as f32 * STOREY;
        let (z0, z1) = (-deep * 0.5, deep * 0.5 - gallery);
        let m = self.model(|k| {
            let wall = Wall { frame: *k.pal.walls.window_frame, sill: *k.pal.timber.planks, ..self.wall(false) };
            let (post, plank) = (*k.pal.timber.headframe, *k.pal.timber.planks);
            let body = Range::rect(-hw, hw, z0, z1);
            let shut = if self.turn % 2 == 0 { Open::Louvre } else { Open::Casement };
            let row = |len: f32, door: bool| Row { len, floors, from: up, bay: units(2.5), pane: [0.0062, 0.0102], sill: 0.0056, kind: shut, door: door.then(|| (Open::Door { paint: self.paint(4), over: Over::Nothing }, [0.0062, 0.0142])) }.openings();
            let (front, side, back) = (row(hw * 2.0, true), row(body.dep, false), row(hw * 2.0, false));
            k.walls(&body, up, h, &wall, [Side::free(&front), Side::free(&side), Side::free(&back), Side::free(&side)], false, true);
            // The floor runs on under the gallery, one at each storey.
            for s in 0..floors {
                let y = up + s as f32 * STOREY;
                k.boxy(-hw - 0.0006, hw + 0.0006, if s == 0 { z0 } else { z1 }, deep * 0.5, y - 0.0018, y, shade(plank, 0.86), Some(plank));
            }
            let n = ((self.w / units(2.4)).round() as usize).max(2);
            let thick = if k.near() { 0.0016 } else { 0.0022 };
            if !k.far() {
                for i in 0..=n {
                    let x = -hw + 0.0012 + (self.w - 0.0024) * i as f32 / n as f32;
                    let line = |k: &mut Kit, z: f32, top: f32| { let (a, b) = (k.pt(x, -0.004, z), k.pt(x, top, z)); k.solid.beam(a, b, thick, post); };
                    line(k, z0 + 0.0014, up);
                    line(k, (z0 + z1) * 0.5, up);
                    line(k, deep * 0.5 - 0.0012, h);
                }
                for s in 0..floors {
                    // A rail to lean on, open where the steps come up.
                    let y = up + s as f32 * STOREY + 0.0068;
                    let runs: &[(f32, f32)] = if s == 0 { &[(-1.0, -0.22), (0.22, 1.0)] } else { &[(-1.0, 1.0)] };
                    for (a, b) in runs { let (a, b) = (k.pt(a * hw, y, deep * 0.5 - 0.0012), k.pt(b * hw, y, deep * 0.5 - 0.0012)); k.solid.beam(a, b, thick * 0.7, post); }
                }
                let steps = 4;
                for i in 0..steps {
                    let y = up * (i as f32 + 0.6) / steps as f32;
                    let z = deep * 0.5 + 0.0024 * (steps - i) as f32;
                    k.boxy(-0.0062, 0.0062, z - 0.0026, z, (y - 0.0014).max(-0.002), y, plank, Some(shade(plank, 1.08)));
                }
            }
            let cover = Range::rect(-hw, hw, z0, deep * 0.5);
            let rise = cover.dep * 0.5 * if self.house.roof == Ink::Thatch { 0.82 } else { 0.62 };
            let thatched = self.house.roof == Ink::Thatch;
            // Half the length has to be left for the ridge.
            let ends = if self.w > cover.dep * 1.12 { [End::Hip, End::Hip] } else { [End::HalfHip, End::HalfHip] };
            k.roof(&cover, &RoofSpec { h, rise, eaves: units(0.9), verge: units(0.7), ends, col: self.dress.tile, gable: wall.col, thick: if thatched { 0.003 } else { 0.0011 } });
        });
        Built::new(m, deep * 0.5)
    }
}
