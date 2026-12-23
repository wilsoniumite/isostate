//! A university as a place: quadrangles of ranges round courts of grass,
//! either side of a street that runs back from the road, each quad in the
//! style of the year it was built.
//!
//! What the game holds of a university is its town, the year it was founded
//! and its students year by year (the core's `university.rs`), and that is
//! what this is drawn from: a quad for every `STUDENTS_A_QUAD` students it
//! has had at the most, the first the year it was founded and each later one
//! the year its students first called for it (a quad once built stands, as a
//! house outlasts a fall in its street's people). A quad of before 1880 is of
//! stone, three storeys under steep slate with tall arched windows and a
//! gate tower to the street, as the colleges of the old universities are; one
//! of 1880 to 1939 of red brick under tiles, its tower lower, as the civic
//! universities of the north were built; one of 1940 on of concrete, four
//! storeys under a flat roof with long bands of glass, as the universities of
//! the 1960s were. Its ranges stand at the houses' scale, a storey as a
//! house's, as the church does.
//!
//! Where the quads stand is settled by the plot alone (`places`): the street
//! down the middle of it from the gate in its front, the quads either side
//! of it, the front rows first. A plot that grew round what stood on it
//! (`Plot::before`) keeps the quads built before it grew where they were, and
//! the street where it ran.

use glam::Vec3;

use crate::old::colour::{shade, Rgba};
use crate::old::forms::{flat_roof, Tones};
use crate::old::hash::Seed;
use crate::old::kit::{Detail, End, Kit, Open, Opening, Range, RoofSpec, Side, Wall, STOREY};
use crate::old::mesh::MeshBuf;
use crate::old::palette::Palette;
use crate::old::site::Site;

/// A quad's side, its ranges' depth, and the room between two quads and round the plot's edge.
pub const QUAD: f32 = 0.11;
pub(crate) const RANGE: f32 = 0.024;
pub(crate) const GAP: f32 = 0.014;
pub(crate) const EDGE: f32 = 0.012;
/// How wide the street is.
pub const STREET: f32 = 0.026;
/// The students a quad holds: a college of the old universities had some
/// four to six hundred (a rule of the drawing's, not of the simulation's).
pub const STUDENTS_A_QUAD: f32 = 500.0;

/// The look of a quad of a year.
pub(crate) struct Style {
    wall: Wall,
    roof: Option<Rgba>,
    storeys: usize,
    window: Open,
    tower: f32,
}

pub(crate) fn style(year: i32, pal: &Palette) -> Style {
    let t = Tones::of(pal);
    if year < 1880 {
        let stone = *pal.stone.church;
        Style { wall: Wall { col: stone, plinth: Some(shade(stone, 0.85)), frame: shade(stone, 0.7), sill: shade(stone, 1.06) }, roof: Some(*pal.roofs.stone_slate), storeys: 3, window: Open::Paned { cols: 2, rows: 3, round: true, lit: false }, tower: 2.4 }
    } else if year < 1940 {
        let brick = *pal.brick.red;
        Style { wall: Wall { col: brick, plinth: Some(shade(brick, 0.8)), frame: *pal.walls.window_frame, sill: *pal.stone.sill }, roof: Some(*pal.roofs.tile_red), storeys: 3, window: Open::Sash, tower: 1.6 }
    } else {
        Style { wall: Wall { col: t.concrete, plinth: Some(t.concrete_dark), frame: t.concrete_dark, sill: t.concrete }, roof: None, storeys: 4, window: Open::Glazed { glass: t.glass_office, cols: 3, rows: 1 }, tower: 0.0 }
    }
}

/// The windows of a face `len` long, a row to each storey; with `arch`, a way
/// through for the gate in the middle of the ground storey.
pub(crate) fn windows(len: f32, storeys: usize, kind: Open, arch: bool) -> Vec<Opening> {
    let mut out = Vec::new();
    let glazed = matches!(kind, Open::Glazed { .. });
    let pitch = if glazed { 0.02 } else { 0.0115 };
    let n = ((len - 0.008) / pitch).floor().max(1.0) as usize;
    let step = (len - 0.008) / n as f32;
    for s in 0..storeys {
        for i in 0..n {
            let u = 0.004 + step * (i as f32 + 0.5);
            if arch && s == 0 && (u - len * 0.5).abs() < 0.014 {
                continue;
            }
            let (w, h) = if glazed { (step * 0.86, 0.01) } else { (0.0052, if s == 0 { 0.0125 } else { 0.011 }) };
            out.push(Opening { u, y: s as f32 * STOREY + 0.006, w, h, kind });
        }
    }
    if arch {
        out.push(Opening { u: len * 0.5, y: 0.0, w: 0.014, h: 0.016, kind: Open::Arch });
    }
    out
}

/// The place between two of the windows `windows` puts along a wall of length `len` whose end is
/// at `from`, nearest `at`: where a hall standing proud of the range ends, so that no window of
/// the range is cut by its end wall and shows as a sliver beside it.
pub(crate) fn between_windows(len: f32, from: f32, kind: Open, at: f32) -> f32 {
    let pitch = if matches!(kind, Open::Glazed { .. }) { 0.02 } else { 0.0115 };
    let n = ((len - 0.008) / pitch).floor().max(1.0);
    let step = (len - 0.008) / n;
    from + 0.004 + step * ((at - from - 0.004) / step).round().clamp(0.0, n)
}

/// A quad with its middle at `at` in the campus's frame, its gate on side
/// `gate` (0 toward the front, 1 toward +x, 3 toward -x), built in `year`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn quad(solid: &mut MeshBuf, site: &Site, at: (f32, f32), gate: u8, year: i32, detail: Detail, pal: &Palette, pick: f32) {
    let st = style(year, pal);
    let here = site.at(at.0, at.1);
    let qs = site.moved(here, site.yaw);
    let h = st.storeys as f32 * STOREY + 0.004;
    let half = QUAD * 0.5;
    // the court: grass, and two paths across it
    let grass = *pal.ground.churchyard_grass;
    let path = *pal.ground.garden_path;
    let inner = half - RANGE;
    let lift = Vec3::Y * 0.0034;
    let corner = |x: f32, z: f32| qs.at(x, z) + lift;
    solid.quad(corner(-inner, inner), corner(inner, inner), corner(inner, -inner), corner(-inner, -inner), grass);
    if detail != Detail::Far {
        let p = 0.003;
        let up = Vec3::Y * 0.0004;
        solid.quad(corner(-p, inner) + up, corner(p, inner) + up, corner(p, -inner) + up, corner(-p, -inner) + up, path);
        solid.quad(corner(-inner, p) + up, corner(inner, p) + up, corner(inner, -p) + up, corner(-inner, -p) + up, path);
    }
    let mut k = Kit::new(solid, &qs, pal, detail, 0.0);
    // the four ranges: front and back the whole width, the sides between them
    let ranges = [
        (0u8, Range::rect(-half, half, half - RANGE, half)),
        (2, Range::rect(-half, half, -half, -half + RANGE)),
        (1, Range::rect_across(half - RANGE, half, -half + RANGE, half - RANGE)),
        (3, Range::rect_across(-half, -half + RANGE, -half + RANGE, half - RANGE)),
    ];
    for (side, rg) in &ranges {
        let y0 = -k.drop(rg);
        let arch = *side == gate;
        let long = windows(rg.len, st.storeys, st.window, arch);
        let end = windows(rg.dep, st.storeys, st.window, false);
        let (long_side, end_side) = if k.far() { (Side::PLAIN, Side::PLAIN) } else { (Side::with(&long), Side::with(&end)) };
        let sides = [long_side, end_side, long_side, end_side];
        k.walls(rg, y0, h, &st.wall, sides, true, st.roof.is_some());
        match st.roof {
            Some(col) => k.roof(rg, &RoofSpec { h, rise: RANGE * 0.55, eaves: 0.002, verge: 0.0015, ends: [End::Hip, End::Hip], col, gable: st.wall.col, thick: 0.0009 }),
            None => {
                let (hl, hd) = (rg.len * 0.5, rg.dep * 0.5);
                let (x0, x1, z0, z1) = if rg.turn % 2 == 0 { (rg.cx - hl, rg.cx + hl, rg.cz - hd, rg.cz + hd) } else { (rg.cx - hd, rg.cx + hd, rg.cz - hl, rg.cz + hl) };
                flat_roof(&mut k, x0, x1, z0, z1, h, 0.003, shade(st.wall.col, 0.9), Tones::of(pal).felt);
            }
        }
    }
    // the gate tower over the way in, and a hall: one range of the court stands taller, its roof steeper
    if st.tower > 0.0 {
        let (tw, tt) = (0.03, st.tower * STOREY);
        let (x0, x1, z0, z1) = match gate {
            1 => (half - RANGE - 0.002, half + 0.003, -tw * 0.5, tw * 0.5),
            3 => (-half - 0.003, -half + RANGE + 0.002, -tw * 0.5, tw * 0.5),
            _ => (-tw * 0.5, tw * 0.5, half - RANGE - 0.002, half + 0.003),
        };
        k.boxy(x0, x1, z0, z1, 0.0, h + tt, st.wall.col, Some(shade(st.wall.col, 0.92)));
        if !k.far() {
            // its battlements: four little blocks at its corners
            let b = 0.006;
            for (cx, cz) in [(x0, z0), (x1 - b, z0), (x0, z1 - b), (x1 - b, z1 - b)] {
                k.boxy(cx, cx + b, cz, cz + b, h + tt, h + tt + 0.006, st.wall.col, Some(shade(st.wall.col, 1.05)));
            }
        }
        // the hall, on the side across the court from the gate, its roof a storey higher
        if let Some(col) = st.roof {
            // (a little proud of the range it stands in, both faces, so that its walls cover the range's
            // and their windows, where once the two fought in one plane)
            // (and its ends between two of the range's windows, `between_windows`)
            let o = 0.002;
            let (side, across) = (QUAD - 2.0 * RANGE, -half + RANGE);
            let (z0, z1) = (between_windows(side, across, st.window, across + 0.01), between_windows(side, across, st.window, -across - 0.01));
            let hall = match gate {
                1 => Range::rect_across(-half - o, -half + RANGE + o, z0, z1),
                3 => Range::rect_across(half - RANGE - o, half + o, z0, z1),
                _ => Range::rect(between_windows(QUAD, -half, st.window, -half + 0.012 + pick * 0.02), between_windows(QUAD, -half, st.window, half - 0.012 - (1.0 - pick) * 0.02), -half - o, -half + RANGE + o),
            };
            let hh = h + STOREY;
            let y0 = -k.drop(&hall);
            // (the rooms under it windowed as the range's are, and the hall's own tall windows over them)
            let mut ops = windows(hall.len, st.storeys, st.window, false);
            ops.extend(windows(hall.len, 1, st.window, false).into_iter().map(|o| Opening { y: o.y + h - STOREY * 0.2, h: o.h * 1.6, ..o }));
            let long = if k.far() { Side::PLAIN } else { Side::free(&ops) };
            k.walls(&hall, y0, hh, &st.wall, [long, Side::PLAIN, long, Side::PLAIN], true, true);
            k.roof(&hall, &RoofSpec { h: hh, rise: RANGE * 0.8, eaves: 0.002, verge: 0.0015, ends: [End::Gable, End::Gable], col, gable: st.wall.col, thick: 0.0009 });
        }
    }
}
