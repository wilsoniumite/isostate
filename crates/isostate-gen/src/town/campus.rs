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

use crate::colour::{shade, Rgba};
use crate::forms::{flat_roof, Tones};
use crate::hash::Seed;
use crate::kit::{Detail, End, Kit, Open, Opening, Range, RoofSpec, Side, Wall, STOREY};
use crate::mesh::MeshBuf;
use crate::palette::Palette;
use crate::site::Site;
use crate::works::site::Plot;

/// A quad's side, its ranges' depth, and the room between two quads and round the plot's edge.
pub const QUAD: f32 = 0.11;
const RANGE: f32 = 0.024;
const GAP: f32 = 0.014;
const EDGE: f32 = 0.012;
/// How wide the street is.
pub const STREET: f32 = 0.026;
/// The students a quad holds: a college of the old universities had some
/// four to six hundred (a rule of the drawing's, not of the simulation's).
pub const STUDENTS_A_QUAD: f32 = 500.0;

/// The quads a university of `students` has.
pub fn quads_for(students: f32) -> usize {
    ((students / STUDENTS_A_QUAD).ceil() as usize).max(1)
}

/// The ground a university of `students` wants, as wide along its front as it
/// is deep about: its quads in rows either side of the street.
pub fn ground(students: f32) -> (f32, f32) {
    let n = quads_for(students);
    if n == 1 {
        // the street down one side of it, its gate to the street
        return (QUAD + STREET + GAP + 2.0 * EDGE, QUAD + 2.0 * EDGE + GAP);
    }
    let rows = ((n as f32 / 2.0).sqrt().ceil() as usize).max(1);
    let cols = n.div_ceil(2 * rows);
    (STREET + 2.0 * cols as f32 * (QUAD + GAP) + 2.0 * EDGE, rows as f32 * (QUAD + GAP) - GAP + 2.0 * EDGE)
}

/// A university laid out on its plot: the middle of each quad and the year it
/// was built, in the plot's frame (x along its front, +z toward the road),
/// and the line its street runs along (x), from the front to the back of
/// the quads.
#[derive(Clone, Debug, PartialEq)]
pub struct Campus {
    pub quads: Vec<((f32, f32), i32)>,
    /// its plot's edge, in the same frame: its grounds
    pub outline: Vec<(f32, f32)>,
    pub street: f32,
    pub street_back: f32,
    pub front: f32,
    pub seed: Seed,
}

/// The places a quad may stand on a plot `w` along its front and `d` deep
/// about its middle, its street along `street`: either side of the street,
/// the inner columns before the outer and the front rows before the back.
fn places(w: f32, d: f32, street: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let (hw, hd) = (w * 0.5, d * 0.5);
    let mut slots: Vec<(usize, usize, f32, f32)> = Vec::new();
    for c in 0..8usize {
        for side in [-1.0f32, 1.0] {
            let x = street + side * (STREET * 0.5 + GAP * 0.5 + QUAD * 0.5 + c as f32 * (QUAD + GAP));
            if (x - QUAD * 0.5) < -hw + EDGE * 0.5 || (x + QUAD * 0.5) > hw - EDGE * 0.5 {
                continue;
            }
            for r in 0..16usize {
                let z = hd - EDGE - QUAD * 0.5 - r as f32 * (QUAD + GAP);
                if z - QUAD * 0.5 < -hd + EDGE * 0.5 {
                    break;
                }
                slots.push((r + c, if side < 0.0 { 0 } else { 1 }, x, z));
            }
        }
    }
    slots.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.3.total_cmp(&a.3)));
    out.extend(slots.into_iter().map(|s| (s.2, s.3)));
    // a plot too narrow for a quad beside the street has one where the street would run, the
    // street ending at its gate
    if out.is_empty() {
        out.push((street.clamp(-hw + QUAD * 0.5, hw - QUAD * 0.5), hd - EDGE - QUAD * 0.5));
    }
    out
}

/// Lay a university out on its plot: `built` is the year each of its quads was built, in order.
pub fn lay(plot: &Plot, built: &[i32], seed: Seed) -> Campus {
    let (x0, x1, z0, z1) = plot.bounds();
    let (w, d) = (x1 - x0, z1 - z0);
    let (mut quads, street) = match &plot.before {
        // what stood before the plot grew stands where it stood
        Some(b) => {
            let n = built.iter().take_while(|&&y| y < b.from).count();
            let old = lay(&b.plot, &built[..n], seed);
            (old.quads.iter().map(|&((x, z), y)| ((x + b.at.0, z + b.at.1), y)).collect::<Vec<_>>(), old.street + b.at.0)
        }
        // the street down the middle, or down one side where quads do not fit both sides of it
        None if w >= STREET + GAP + 2.0 * QUAD + EDGE => (Vec::new(), (x0 + x1) * 0.5),
        None => (Vec::new(), x0 + EDGE * 0.5 + STREET * 0.5),
    };
    let free = |p: (f32, f32), quads: &[((f32, f32), i32)]| quads.iter().all(|&((x, z), _)| (x - p.0).abs() >= QUAD + GAP * 0.5 || (z - p.1).abs() >= QUAD + GAP * 0.5);
    let mut places = places(w, d, street - (x0 + x1) * 0.5).into_iter().map(|(x, z)| (x + (x0 + x1) * 0.5, z + (z0 + z1) * 0.5));
    for &year in &built[quads.len().min(built.len())..] {
        let Some(p) = places.by_ref().find(|&p| free(p, &quads)) else { break };
        quads.push((p, year));
    }
    let back = quads.iter().map(|q| q.0 .1 - QUAD * 0.5).fold(z1, f32::min);
    Campus { quads, outline: plot.outline.clone(), street, street_back: back, front: z1, seed }
}

/// The years a university's quads were built, from its students in each year
/// it has stood (`(year, students)`, in order): the first the year it was
/// founded, each later one the year its students first called for it.
pub fn built(students: &[(i32, f32)]) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for &(year, n) in students {
        while out.len() < quads_for(n) {
            out.push(year);
        }
    }
    out
}

/// The look of a quad of a year.
struct Style {
    wall: Wall,
    roof: Option<Rgba>,
    storeys: usize,
    window: Open,
    tower: f32,
}

fn style(year: i32, pal: &Palette) -> Style {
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
fn windows(len: f32, storeys: usize, kind: Open, arch: bool) -> Vec<Opening> {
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
fn between_windows(len: f32, from: f32, kind: Open, at: f32) -> f32 {
    let pitch = if matches!(kind, Open::Glazed { .. }) { 0.02 } else { 0.0115 };
    let n = ((len - 0.008) / pitch).floor().max(1.0);
    let step = (len - 0.008) / n;
    from + 0.004 + step * ((at - from - 0.004) / step).round().clamp(0.0, n)
}

/// Draw a university as it stands in `year`: the street, and each quad built by then.
pub fn campus(solid: &mut MeshBuf, site: &Site, c: &Campus, year: i32, detail: Detail, pal: &Palette) {
    // the grounds are level, at the height of the site's origin (the viewer hands in the
    // highest land under the plot), and walled up where the land falls away, as a works' yard is
    let land = site;
    let bench = Site::level(site.origin, site.yaw);
    let site = &bench;
    let lift = Vec3::Y * 0.0036;
    // the street, from the front back to the last quad, laid on the ground in lengths
    let standing: Vec<&((f32, f32), i32)> = c.quads.iter().filter(|q| q.1 <= year).collect();
    if standing.is_empty() {
        return;
    }
    grounds(solid, land, site, c, pal);
    let back = standing.iter().map(|q| q.0 .1 - QUAD * 0.5).fold(c.front, f32::min);
    let paving = *pal.ground.market_paving;
    let n = (((c.front - back) / 0.03).ceil() as usize).max(1);
    for i in 0..n {
        let (za, zb) = (c.front - (c.front - back) * i as f32 / n as f32, c.front - (c.front - back) * (i + 1) as f32 / n as f32);
        let (a, b, cc, d) = (site.at(c.street - STREET * 0.5, za), site.at(c.street + STREET * 0.5, za), site.at(c.street + STREET * 0.5, zb), site.at(c.street - STREET * 0.5, zb));
        solid.quad(a + lift, b + lift, cc + lift, d + lift, paving);
    }
    for (i, &&((x, z), built)) in standing.iter().enumerate() {
        // its gate to the street: the side of it the street runs by
        let to_street = if (c.street - x).abs() < QUAD * 0.5 { 0 } else if c.street > x { 1 } else { 3 };
        quad(solid, site, (x, z), to_street, built, detail, pal, c.seed.pick(60 + i as i32));
    }
}

/// A university's grounds: grass over all its plot, a low wall round it, and
/// the wall built down to the land where the land falls away from it.
fn grounds(solid: &mut MeshBuf, land: &Site, bench: &Site, c: &Campus, pal: &Palette) {
    let n = c.outline.len();
    if n < 3 {
        return;
    }
    let lawn = shade(*pal.ground.churchyard_grass, 0.94);
    let wall = *pal.stone.church;
    let up = Vec3::Y * 0.003;
    let mid = c.outline.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / n as f32, m.1 + p.1 / n as f32));
    for i in 0..n {
        let (a, b) = (c.outline[i], c.outline[(i + 1) % n]);
        solid.tri_toward([bench.at(mid.0, mid.1) + up, bench.at(a.0, a.1) + up, bench.at(b.0, b.1) + up], [lawn; 3], Vec3::Y);
    }
    let top = bench.origin.y + 0.003;
    let foot = Vec3::Y * 0.006;
    for i in 0..n {
        let (a, b) = (c.outline[i], c.outline[(i + 1) % n]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let out = (b.1 - a.1, a.0 - b.0);
        let ol = out.0.hypot(out.1).max(1e-6);
        let facing = bench.turn() * Vec3::new(out.0 / ol, 0.0, out.1 / ol);
        // (a side facing away from the middle is outward)
        let facing = if (a.0 - mid.0) * out.0 + (a.1 - mid.1) * out.1 < 0.0 { -facing } else { facing };
        let k = ((len / 0.03).ceil() as usize).max(1);
        let at = |j: usize| {
            let t = j as f32 / k as f32;
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        };
        for j in 0..k {
            let (p, q) = (at(j), at(j + 1));
            let (lp, lq) = (land.at(p.0, p.1), land.at(q.0, q.1));
            // its low wall, and below it the land's fall
            let (hp, hq) = (bench.at(p.0, p.1) + Vec3::Y * 0.006, bench.at(q.0, q.1) + Vec3::Y * 0.006);
            let (fp, fq) = (Vec3::new(lp.x, lp.y.min(top), lp.z) - foot, Vec3::new(lq.x, lq.y.min(top), lq.z) - foot);
            solid.quad_toward([hp, hq, fq, fp], [wall, wall, shade(wall, 0.84), shade(wall, 0.84)], facing);
        }
    }
}

/// A quad with its middle at `at` in the campus's frame, its gate on side
/// `gate` (0 toward the front, 1 toward +x, 3 toward -x), built in `year`.
#[allow(clippy::too_many_arguments)]
fn quad(solid: &mut MeshBuf, site: &Site, at: (f32, f32), gate: u8, year: i32, detail: Detail, pal: &Palette, pick: f32) {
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
