//! Houses. They are the measure for everything else, so storeys, doors, windows and
//! chimneys have the sizes that `blocks` names, and every style is told by its outline:
//! how wide, how many floors, what roof.

use crate::blocks::*;
use crate::{House, Ink, State, Style};
use glam::{Vec3, vec3};

/// What a style is like where the piece does not say.
struct Plain {
    wide: f32,
    deep: f32,
    floors: u8,
    form: RoofForm,
    /// Metres up for each metre in, and how far the eaves hang out.
    pitch: f32,
    over: f32,
    chimneys: usize,
}

fn plain(style: Style) -> Plain {
    let p = |wide, deep, floors, form, pitch, over, chimneys| Plain { wide, deep, floors, form, pitch, over, chimneys };
    use RoofForm::*;
    match style {
        Style::Cabin => p(6.0, 5.0, 1, Gable, 0.9, 0.5, 1),
        Style::Sod => p(7.0, 5.0, 1, Gable, 0.5, 0.3, 1),
        Style::Cottage => p(7.0, 5.5, 1, Gable, 1.0, 0.35, 2),
        Style::Farmhouse => p(11.0, 6.5, 2, Gable, 0.8, 0.35, 2),
        Style::TimberFrame => p(6.0, 9.0, 2, Gable, 1.15, 0.4, 1),
        Style::PlainFront => p(6.5, 9.0, 3, Gable, 0.65, 0.25, 2),
        Style::WeaverCottage => p(7.0, 6.0, 2, Gable, 0.7, 0.25, 1),
        Style::Terrace => p(5.0, 8.0, 2, Gable, 0.7, 0.25, 1),
        Style::BayTerrace => p(5.5, 9.0, 2, Gable, 0.75, 0.3, 1),
        Style::Villa => p(12.0, 10.0, 2, Hip, 0.7, 0.6, 2),
        Style::CourtBlock => p(32.0, 32.0, 5, Gable, 0.55, 0.4, 0),
        Style::OverShops => p(7.0, 11.0, 3, Gable, 0.6, 0.25, 1),
        Style::Pair => p(14.0, 8.0, 2, Hip, 0.75, 0.45, 2),
        Style::Detached => p(10.0, 8.0, 2, Gable, 0.7, 0.4, 1),
        Style::Estate => p(24.0, 9.0, 3, Gable, 0.5, 0.35, 2),
        Style::Bungalow => p(12.0, 8.0, 1, Hip, 0.55, 0.5, 1),
        Style::LowFlats => p(24.0, 10.0, 3, Flat, 0.0, 0.0, 0),
        Style::Slab => p(50.0, 12.0, 10, Flat, 0.0, 0.0, 0),
        Style::Tower => p(20.0, 20.0, 16, Flat, 0.0, 0.0, 0),
        Style::BalconyFlats => p(26.0, 13.0, 5, Flat, 0.0, 0.0, 0),
        Style::SteppedFlats => p(30.0, 18.0, 6, Flat, 0.0, 0.0, 0),
        Style::MillFlats => p(40.0, 14.0, 5, Gable, 0.5, 0.3, 0),
        Style::FrontedTerrace => p(27.0, 9.0, 3, Gable, 0.5, 0.25, 3),
        Style::BackToBacks => p(19.0, 9.0, 2, Gable, 0.6, 0.2, 3),
        Style::Tenement => p(20.0, 10.0, 4, Gable, 0.5, 0.25, 3),
        Style::SteepNorth => p(9.0, 7.0, 2, Gable, 1.4, 0.7, 1),
        Style::WhiteLowTile => p(10.0, 8.0, 1, Hip, 0.35, 0.4, 0),
        Style::CourtFlatRoof => p(14.0, 14.0, 1, Flat, 0.0, 0.0, 0),
        Style::RaisedDeepEaves => p(10.0, 8.0, 1, Hip, 0.7, 1.6, 0),
    }
}

pub(crate) fn size(h: &House) -> [f32; 2] {
    let p = plain(h.style);
    [dm(h.wide, p.wide), dm(h.deep, p.deep)]
}

/// What stands in a window, by how the house is doing.
pub(crate) fn glass(state: State) -> Ink {
    match state {
        State::InUse | State::Cold => Ink::Glass,
        State::Empty => Ink::DarkTimber,
        State::Broken | State::Roofless => Ink::Coal,
    }
}

/// Window frames have to stand out from the wall.
pub(crate) fn frame(wall: Ink) -> Ink {
    match wall {
        Ink::Limewash | Ink::Plaster | Ink::PaleStone | Ink::Concrete => Ink::Timber,
        _ => Ink::Limewash,
    }
}

pub(crate) fn make(b: &mut Blocks, h: &House, turn: u8) {
    let p = plain(h.style);
    let [w, d] = size(h);
    let floors = usize::from(if h.storeys == 0 { p.floors } else { h.storeys });
    if h.state == State::Roofless {
        shell(b, w, d, floors as f32 * STOREY, h.wall, turn);
        return;
    }
    match h.style {
        Style::CourtBlock if w > 22.0 && d > 22.0 => court(b, h, w, d, floors, 9.0, p.pitch),
        Style::CourtFlatRoof if w > 9.0 && d > 9.0 => court(b, h, w, d, floors, (w.min(d) * 0.3).max(3.0), 0.0),
        Style::Slab | Style::Tower | Style::LowFlats | Style::BalconyFlats => flats(b, h, w, d, floors),
        Style::SteppedFlats => stepped(b, h, w, d, floors),
        _ => house(b, h, &p, w, d, floors, turn),
    }
}

fn house(b: &mut Blocks, h: &House, p: &Plain, w: f32, d: f32, floors: usize, turn: u8) {
    let joined = h.joined[0] || h.joined[1];
    let raised = if h.style == Style::RaisedDeepEaves { 1.2 } else { 0.0 };
    let high = if h.style == Style::MillFlats { 3.4 } else { STOREY };
    // The walls of a cottage go on a little way under its roof.
    let eaves = raised + floors as f32 * high + if h.style == Style::Cottage { 0.4 } else { 0.0 };
    let (lo, hi) = (vec3(-w / 2.0, raised, -d / 2.0), vec3(w / 2.0, eaves, d / 2.0));
    if raised > 0.0 {
        for x in [-0.42, -0.14, 0.14, 0.42] {
            for z in [-0.42, 0.42] {
                b.stand(vec3(x * w, 0.0, z * d), 0.35, 0.35, raised, Ink::DarkTimber);
            }
        }
    }
    if h.style == Style::MillFlats || raised > 0.0 { b.cube(lo, hi, h.wall) } else { b.walls(lo, hi, h.wall) }

    let along_x = joined || match h.style { Style::TimberFrame | Style::SteepNorth => false, _ => w >= d };
    // No two houses quite alike, but a row keeps one ridge.
    let pitch = p.pitch * if joined { 1.0 } else { 0.94 + 0.02 * turn as f32 };
    let half = 0.5 * if along_x { d } else { w };
    let rise = half * pitch;
    let form = if joined && p.form == RoofForm::Hip { RoofForm::Gable } else { p.form };
    let over = if b.far() { 0.0 } else { p.over };
    let gable = if h.style == Style::TimberFrame { Ink::Plaster } else { h.wall };
    b.roof(vec3(lo.x, eaves, lo.z), vec3(hi.x, eaves, hi.z), Roof { form, rise, over, ends: if joined { 0.0 } else { over * 0.6 }, along_x, ink: h.roof, gable });

    chimneys(b, h, p.chimneys, w, d, eaves, rise, along_x, form, turn);
    if h.decade >= 201 && along_x && h.state == State::InUse && turn % 2 == 0 && form == RoofForm::Gable {
        panels(b, w, d, eaves, rise);
    }
    if b.far() {
        return;
    }

    let [front, right, back, left] = walls(lo, hi);
    let ink = glass(h.state);
    let edge = frame(h.wall);
    let rows = Rows { high, ..Rows::of_a_house(floors, ink) };
    let across = columns(w, rows.every, rows.pane[0]);
    let door = turn as usize % across.max(1);
    let step = w / across.max(1) as f32;
    let bay = h.style == Style::BayTerrace && w > 4.0;
    let long_window = h.style == Style::WeaverCottage;
    b.windows(front, rows, edge, |column, floor| {
        (floor == 0 && (h.shop || column == door)) || (bay && column != door) || (long_window && floor + 1 == floors)
    });
    b.windows(back, rows, edge, |_, _| false);
    if !h.joined[1] && d > 5.0 {
        b.windows(right, Rows { every: 3.6, ..rows }, edge, |_, _| false);
    }
    if !h.joined[0] && d > 5.0 {
        b.windows(left, Rows { every: 3.6, ..rows }, edge, |_, _| false);
    }
    if long_window {
        // Light for the loom, from wall to wall.
        b.pane(front, w * 0.12, (floors - 1) as f32 * high + 0.9, [w * 0.76, 1.3], ink);
    }
    if h.shop {
        shop(b, front, w, ink, turn);
    } else {
        let middle = step * (door as f32 + 0.5);
        let paint = [Ink::Paint1, Ink::Paint2, Ink::Paint3, Ink::DarkTimber][turn as usize % 4];
        b.door(front, middle, DOOR, if h.state == State::InUse { paint } else { Ink::DarkTimber });
    }
    if bay {
        let column = if door == 0 { across.saturating_sub(1) } else { 0 };
        let u = step * (column as f32 + 0.5);
        let foot = front.at(u, 0.0, 0.35);
        let tall = floors as f32 * high - 0.3;
        b.stand(foot, 2.0, 0.8, tall, h.wall);
        let half = vec3(1.0, 0.0, 0.4);
        let bay_wall = walls(foot - half, foot + half + Vec3::Y * tall)[0];
        for floor in 0..floors {
            b.pane(bay_wall, 0.2, floor as f32 * high + 0.8, [1.6, 1.5], ink);
        }
    }
    if h.style == Style::TimberFrame {
        for wall in [front, back] {
            for i in 0..=3 {
                b.pane(wall, (wall.wide - BEAM) * i as f32 / 3.0, 0.0, [BEAM, eaves], Ink::DarkTimber);
            }
            for floor in 1..=floors {
                b.pane(wall, 0.0, floor as f32 * high - BEAM, [wall.wide, BEAM], Ink::DarkTimber);
            }
        }
    }
    if h.style == Style::Cabin && b.near() {
        for wall in [front, right, back, left] {
            for i in 1..5 {
                b.pane(wall, 0.0, i as f32 * eaves / 5.0, [wall.wide, BAR], Ink::DarkTimber);
            }
        }
    }
}

/// A wide window, a painted board above it and, on some, a blind.
fn shop(b: &mut Blocks, front: Wall, w: f32, ink: Ink, turn: u8) {
    let paint = [Ink::Paint1, Ink::Paint2, Ink::Paint3][turn as usize % 3];
    b.pane(front, w * 0.08, 0.5, [w * 0.56, 1.7], ink);
    b.door(front, w * 0.82, DOOR, Ink::DarkTimber);
    b.pane(front, w * 0.05, 2.35, [w * 0.9, 0.45], paint);
    if turn >= 4 {
        let (a, c) = (front.at(w * 0.08, 2.3, 0.05), front.at(w * 0.64, 2.3, 0.05));
        let drop = front.out() * 1.2 - Vec3::Y * 0.5;
        b.plate([a + drop, c + drop, c, a], 0.06, paint);
    }
}

#[allow(clippy::too_many_arguments)]
fn chimneys(b: &mut Blocks, h: &House, usual: usize, w: f32, d: f32, eaves: f32, rise: f32, along_x: bool, form: RoofForm, turn: u8) {
    // Gas and electric heat need none, and new houses leave them out.
    let many = if h.decade >= 198 { 0 } else if h.decade >= 193 { usual.min(1) } else { usual };
    let stone = matches!(h.wall, Ink::GreyStone | Ink::PaleStone);
    let ink = if stone || h.style == Style::Cabin { Ink::GreyStone } else { Ink::RedBrick };
    let long = if along_x { w } else { d };
    let inset = if form == RoofForm::Hip { long * 0.25 } else { 0.55 };
    for i in 0..many {
        let side = if (i + turn as usize) % 2 == 0 { -1.0 } else { 1.0 };
        let at = side * (long / 2.0 - inset);
        let foot = if along_x { vec3(at, eaves, 0.0) } else { vec3(0.0, eaves, at) };
        b.stand(foot, 0.75, 0.9, rise + 1.1, ink);
        if b.near() {
            for z in [-0.2, 0.2] {
                b.drum(foot + vec3(0.0, rise + 1.1, z), 0.28, 0.22, 0.4, 6, Ink::RedTile, Some(Ink::Coal));
            }
        }
    }
}

/// Panels that catch the sun, on the slope to the front.
fn panels(b: &mut Blocks, w: f32, d: f32, eaves: f32, rise: f32) {
    let at = |u: f32, v: f32| vec3(w * u, eaves + rise * v + 0.2, -d / 2.0 * (1.0 - v) - 0.1);
    b.face(&[at(0.35, 0.25), at(-0.35, 0.25), at(-0.35, 0.8), at(0.35, 0.8)], Ink::Panel);
}

/// Four wings round a yard.
fn court(b: &mut Blocks, h: &House, w: f32, d: f32, floors: usize, wing: f32, pitch: f32) {
    let high = floors as f32 * STOREY;
    let ink = glass(h.state);
    let edge = frame(h.wall);
    let (x, z) = (w / 2.0, d / 2.0);
    let wings = [
        (vec3(-x, 0.0, -z), vec3(x, high, -z + wing), true),
        (vec3(-x, 0.0, z - wing), vec3(x, high, z), true),
        (vec3(-x, 0.0, -z + wing), vec3(-x + wing, high, z - wing), false),
        (vec3(x - wing, 0.0, -z + wing), vec3(x, high, z - wing), false),
    ];
    for (i, (lo, hi, along_x)) in wings.into_iter().enumerate() {
        b.walls(lo, hi, h.wall);
        let roof = if pitch > 0.0 {
            Roof { form: RoofForm::Gable, rise: wing / 2.0 * pitch, over: 0.0, ends: 0.0, along_x, ink: h.roof, gable: h.wall }
        } else {
            Roof { form: RoofForm::Flat, rise: 0.8, over: 0.0, ends: 0.0, along_x, ink: h.roof, gable: h.wall }
        };
        b.roof(vec3(lo.x, high, lo.z), vec3(hi.x, high, hi.z), roof);
        let outer = walls(lo, hi)[[0, 2, 3, 1][i]];
        // A house in the desert looks inward: few and small windows to the street.
        let rows = if h.style == Style::CourtFlatRoof {
            Rows { pane: [0.6, 0.6], sill: 1.7, every: 4.5, ..Rows::of_a_house(floors, ink) }
        } else {
            Rows::of_a_house(floors, ink)
        };
        if i == 0 {
            let gate = columns(outer.wide, rows.every, rows.pane[0]) / 2;
            b.windows(outer, rows, edge, |column, floor| floor == 0 && (h.shop || column == gate));
            b.door(outer, outer.wide * 0.5, [2.4, 2.6], Ink::DarkTimber);
            if h.shop && !b.far() {
                b.pane(outer, 1.0, 0.5, [outer.wide * 0.4, 1.7], ink);
                b.pane(outer, outer.wide * 0.58, 0.5, [outer.wide * 0.38, 1.7], ink);
            }
        } else {
            b.windows(outer, rows, edge, |_, _| false);
        }
    }
}

/// Flats with a flat roof: low, slab or tower. Their floors can be counted from afar.
fn flats(b: &mut Blocks, h: &House, w: f32, d: f32, floors: usize) {
    let high = floors as f32 * STOREY;
    let (lo, hi) = (vec3(-w / 2.0, 0.0, -d / 2.0), vec3(w / 2.0, high, d / 2.0));
    let ink = glass(h.state);
    b.walls(lo, hi, h.wall);
    b.roof(vec3(lo.x, high, lo.z), vec3(hi.x, high, hi.z), Roof { form: RoofForm::Flat, rise: 0.6, over: 0.0, ends: 0.0, along_x: true, ink: h.roof, gable: h.wall });
    let faces = walls(lo, hi);
    let square = (w - d).abs() < w * 0.3;
    for (i, wall) in faces.into_iter().enumerate() {
        if i % 2 == 1 && !square {
            continue;
        }
        if b.near() {
            b.windows(wall, Rows { every: 2.7, pane: [1.5, 1.3], ..Rows::of_a_house(floors, ink) }, frame(h.wall), |_, floor| floor == 0 && (i == 0 && h.shop));
        } else {
            b.bands(wall, floors, STOREY, 1.0, 1.2, ink);
        }
    }
    if h.shop {
        b.pane(faces[0], w * 0.05, 0.4, [w * 0.9, 1.9], ink);
    } else {
        b.door(faces[0], w * 0.5, [2.0, 2.3], Ink::Paint1);
    }
    if floors >= 6 {
        // The house of the lift.
        b.stand(vec3(w * 0.1, high, 0.0), 5.0, 4.0, 2.6, h.wall);
    }
    if h.style == Style::BalconyFlats && !b.far() {
        let each = columns(w, 6.0, 3.0);
        for floor in 1..floors {
            for i in 0..each {
                let u = w * (i as f32 + 0.5) / each as f32;
                b.stand(faces[0].at(u, floor as f32 * STOREY, 0.7), 3.2, 1.4, 0.2, Ink::Concrete);
                if b.near() {
                    b.stand(faces[0].at(u, floor as f32 * STOREY + 0.2, 1.35), 3.2, 0.1, 0.95, Ink::Glass);
                }
            }
        }
    }
    if h.decade >= 201 && h.state == State::InUse {
        for i in 0..3 {
            let x = w * (-0.32 + 0.16 * i as f32);
            let at = |side: f32, up: f32| vec3(x + side * 1.4, high + 0.3 + up, d * (0.1 + 0.2 * up));
            b.plate([at(1.0, 0.0), at(-1.0, 0.0), at(-1.0, 1.0), at(1.0, 1.0)], 0.1, Ink::Panel);
        }
    }
}

/// Every second floor steps back, and what is left of the roof below is planted.
fn stepped(b: &mut Blocks, h: &House, w: f32, d: f32, floors: usize) {
    let ink = glass(h.state);
    let steps = floors.div_ceil(2);
    for i in 0..steps {
        let high = if i + 1 == steps && floors % 2 == 1 { STOREY } else { 2.0 * STOREY };
        let y = i as f32 * 2.0 * STOREY;
        let back = d * 0.5 * i as f32 / steps as f32;
        let (lo, hi) = (vec3(-w / 2.0 + back * 0.4, y, -d / 2.0 + back), vec3(w / 2.0 - back * 0.4, y + high, d / 2.0));
        b.cube(lo, hi, h.wall);
        for (n, wall) in walls(lo, hi).into_iter().enumerate() {
            if n % 2 == 0 {
                b.bands(wall, (high / STOREY) as usize, STOREY, 0.8, 1.5, ink);
            }
        }
        if !b.far() {
            b.cube(vec3(lo.x, hi.y, lo.z), vec3(hi.x, hi.y + 0.5, lo.z + 0.7), Ink::Leaf);
        }
    }
}

/// Walls without a roof, each fallen to a height of its own.
pub(crate) fn shell(b: &mut Blocks, w: f32, d: f32, high: f32, wall: Ink, turn: u8) {
    let t = 0.4;
    let left = |n: u32| high * (0.35 + 0.65 * ((turn as u32 * 5 + n * 3) % 8) as f32 / 7.0);
    let (x, z) = (w / 2.0, d / 2.0);
    let parts = if b.far() { 1 } else { 3 };
    for i in 0..parts {
        let (u0, u1) = (i as f32 / parts as f32, (i + 1) as f32 / parts as f32);
        let n = i as u32;
        b.cube(vec3(-x + w * u0, 0.0, -z), vec3(-x + w * u1, left(n), -z + t), wall);
        b.cube(vec3(-x + w * u0, 0.0, z - t), vec3(-x + w * u1, left(n + 2), z), wall);
        b.cube(vec3(-x, 0.0, -z + d * u0), vec3(-x + t, left(n + 4), -z + d * u1), wall);
        b.cube(vec3(x - t, 0.0, -z + d * u0), vec3(x, left(n + 5), -z + d * u1), wall);
    }
    if !b.far() {
        b.stand(vec3(w * 0.1, 0.0, d * 0.1), w * 0.4, d * 0.4, 0.6, Ink::Gravel);
        // What grows where nobody sweeps.
        b.dome(vec3(-w * 0.2, 0.0, d * 0.15), 1.6, 1.4, 5, Ink::DarkLeaf);
    }
}
