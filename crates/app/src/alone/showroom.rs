//! Every piece of the kit beside a house, on one sheet (design page 17: "Every asset can be
//! seen beside a house on one sheet, in each of its ages and states").
//!
//! The sheet is a drawing any browser opens, made here without a graphics card. Its light is
//! therefore only like the game's and not the same: it is for judging outline, size and how
//! fine a thing is. How it looks in the game's own light is seen with `iso-run view`.

use super::Command;
use super::args::Args;
use super::planet::save;
use base::key_of;
use glam::Vec3;
use kit::{Detail, Kit, Mesh, Piece, PieceWhat, Plain, State};
use std::fmt::Write;
use std::path::Path;

pub(crate) const SHOWROOM: Command = Command {
    name: "showroom",
    short: "draws every piece beside a house, on one sheet",
    help: "
iso-run showroom: one of every piece that can be drawn, each beside the same terraced house.

  iso-run showroom --out showroom.svg
  iso-run showroom --group works --detail all --out works.svg

  --out FILE       the sheet, for any browser (default showroom.svg)
  --group NAME     houses, works, mines, public, farms, fields, trees, animals, vehicles,
                   ways, people or sites (default: all of them)
  --detail NAME    near, usual (the default), far, or all three beside one another
  --count          writes no sheet, and lists how many triangles each piece has near, at the
                   usual height and far away
",
    run,
};

const DETAILS: [(Detail, &str); 3] = [(Detail::Near, "near"), (Detail::Usual, "usual"), (Detail::Far, "far")];
/// One picture on the sheet, in points, and what is written below it.
const CELL: [f32; 2] = [230.0, 170.0];
const FOOT: f32 = 26.0;
const ACROSS: usize = 6;

fn run(args: &mut Args) -> Result<(), String> {
    let out = args.text("out")?.unwrap_or("showroom.svg".to_string());
    let group = args.text("group")?;
    let detail = args.text("detail")?.unwrap_or("usual".to_string());
    let count = args.flag("count");
    args.done()?;
    let all = kit::showroom();
    let names: Vec<&str> = all.iter().map(|g| g.0).collect();
    if let Some(g) = group.as_deref().filter(|g| !names.contains(g)) { return Err(format!("there is no group \"{g}\"; there are {}", names.join(", "))); }
    let details: Vec<(Detail, &str)> = DETAILS.into_iter().filter(|d| detail == "all" || detail == d.1).collect();
    if details.is_empty() { return Err(format!("--detail {detail}: there is near, usual, far and all")); }
    let chosen: Vec<_> = all.into_iter().filter(|g| group.as_deref().is_none_or(|name| name == g.0)).collect();
    let beasts = beasts();
    if count { triangles(&chosen, &beasts); return Ok(()); }

    // Every drawing is a cell; a group begins a row of its own.
    let mut body = String::new();
    let (mut y, wide) = (20.0, CELL[0] * ACROSS as f32 + 40.0);
    for (name, pieces) in &chosen {
        let _ = write!(body, "<text x=\"20\" y=\"{:.0}\" class=\"h\">{name}</text>", y + 20.0);
        y += 34.0;
        let cells: Vec<(&Piece, Detail, &str)> = pieces.iter().flat_map(|p| details.iter().map(move |d| (p, d.0, d.1))).collect();
        let across = ACROSS / details.len() * details.len();
        for (i, (piece, detail, at)) in cells.iter().enumerate() {
            let x = 20.0 + CELL[0] * (i % across) as f32;
            let top = y + (CELL[1] + FOOT) * (i / across) as f32;
            let under = if details.len() > 1 { format!("{}, {at}", label(piece, &beasts)) } else { label(piece, &beasts) };
            cell(&mut body, piece, *detail, x, top, &under);
        }
        y += (CELL[1] + FOOT) * cells.len().div_ceil(across) as f32 + 14.0;
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {wide:.0} {y:.0}\" width=\"{wide:.0}\" height=\"{y:.0}\">\n<style>text{{font:11px sans-serif;fill:#4a3b30}}.h{{font-size:19px;font-weight:bold}}polygon{{stroke-width:.35;stroke-linejoin:round}}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"#efe6d2\"/>\n{body}</svg>\n"
    );
    save(Path::new(&out), svg.as_bytes())
}

/// The house at the left, the piece at the right, on one ground and to one scale. Seen from
/// the front, x runs to the left.
fn cell(body: &mut String, piece: &Piece, detail: Detail, x: f32, y: f32, under: &str) {
    let house = kit::measure();
    let (a, b) = (Plain.stands_on(&house), Plain.stands_on(piece));
    // Fronts in one line, with a door's width and a little more between them.
    let gap = 3.0 + 0.1 * b[0];
    let mut faces = Vec::new();
    project(&Plain.make(&house, detail), Vec3::new((a[0] + b[0]) / 2.0 + gap, 0.0, a[1] / 2.0), &mut faces);
    project(&Plain.make(piece, detail), Vec3::new(0.0, 0.0, b[1] / 2.0), &mut faces);
    faces.sort_by(|p, q| p.far.total_cmp(&q.far));

    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in faces.iter().flat_map(|f| &f.at) {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let scale = ((CELL[0] - 24.0) / (hi[0] - lo[0]).max(1.0)).min((CELL[1] - 20.0) / (hi[1] - lo[1]).max(1.0));
    let place = |p: [f32; 2]| [x + CELL[0] / 2.0 + (p[0] - (lo[0] + hi[0]) / 2.0) * scale, y + CELL[1] / 2.0 + (p[1] - (lo[1] + hi[1]) / 2.0) * scale];
    let _ = write!(body, "<rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"#cbb998\"/>", x + 4.0, CELL[0] - 8.0, CELL[1]);
    for f in &faces {
        let points: String = f.at.iter().map(|p| { let [px, py] = place(*p); format!("{px:.1},{py:.1} ") }).collect();
        // The edge has the ink of the face, or fine cracks of ground would show between two.
        let _ = write!(body, "<polygon points=\"{}\" fill=\"{1}\" stroke=\"{1}\"/>", points.trim_end(), f.ink);
    }
    let _ = write!(body, "<text x=\"{:.1}\" y=\"{:.1}\">{}</text>", x + 8.0, y + CELL[1] + 15.0, under.replace('&', "&amp;").replace('<', "&lt;"));
    body.push('\n');
}

struct Face { at: Vec<[f32; 2]>, far: f32, ink: String }

/// Seen from the front, a little from the right and from above, as from the usual height.
fn project(mesh: &Mesh, to: Vec3, out: &mut Vec<Face>) {
    let eye = Vec3::new(0.55, 0.8, -1.0).normalize();
    let right = Vec3::Y.cross(eye).normalize();
    let up = eye.cross(right);
    let sun = Vec3::new(-0.35, 0.85, -0.6).normalize();
    for corners in outlines(mesh) {
        let first = corners[0] as usize;
        let facing = Vec3::from_array(mesh.faces[first]);
        // What looks away is not seen.
        if facing.dot(eye) <= 0.001 { continue; }
        let points: Vec<Vec3> = corners.iter().map(|c| Vec3::from_array(mesh.points[*c as usize]) + to).collect();
        let far = points.iter().map(|p| p.dot(eye)).sum::<f32>() / points.len() as f32;
        let light = 0.66 + 0.42 * facing.dot(sun).max(0.0);
        out.push(Face { at: points.iter().map(|p| [p.dot(right), -p.dot(up)]).collect(), far, ink: shaded(draw::colour_of(mesh.dyes[first]), light) });
    }
}

/// Triangles that share a corner and follow one another are one face again.
fn outlines(mesh: &Mesh) -> Vec<Vec<u32>> {
    let mut out: Vec<Vec<u32>> = Vec::new();
    for t in mesh.corners.chunks_exact(3) {
        match out.last_mut() {
            Some(face) if face[0] == t[0] && face.last() == Some(&t[1]) => face.push(t[2]),
            _ => out.push(t.to_vec()),
        }
    }
    out
}

fn shaded(ink: [f32; 3], light: f32) -> String {
    let part = |n: usize, much: f32| (ink[n] * 255.0 * much).clamp(0.0, 255.0) as u32;
    // Shade is a little blue, as under an open sky.
    format!("#{:02x}{:02x}{:02x}", part(0, light), part(1, light), part(2, light * 0.5 + 0.5 * light.max(0.86)))
}

/// Animals are known by a scramble of their names; here are the names.
fn beasts() -> Vec<(base::Key, String)> {
    matter::earth().map_or_else(|_| Vec::new(), |earth| earth.facts.herd.iter().map(|h| &h.key).chain(earth.facts.animal.iter().map(|a| &a.key)).map(|k| (key_of(k), k.clone())).collect())
}

fn label(piece: &Piece, beasts: &[(base::Key, String)]) -> String {
    let state = |s: State| if s == State::InUse { String::new() } else { format!(", {s:?}") };
    let year = |decade: u8| u32::from(decade) * 10;
    match &piece.what {
        PieceWhat::House(h) => format!("{:?} {}{}{}", h.style, year(h.decade), if h.shop { ", with a shop" } else { "" }, state(h.state)),
        PieceWhat::Plant(p) => format!("{:?} {}{}", p.what, year(p.decade), state(p.state)),
        PieceWhat::Tree { shape, state, .. } => format!("{shape:?}, {state:?}"),
        PieceWhat::Animal { key, state } => format!("{}, {state:?}", beasts.iter().find(|b| b.0 == *key).map_or("an animal", |b| b.1.as_str())),
        PieceWhat::Vehicle(v) => format!("{:?} {}, {:?}", v.what, year(v.decade), v.load),
        PieceWhat::Person { dress, state } => format!("dress {dress}, {state:?}"),
        // What is left says enough of itself.
        PieceWhat::Mine(it) => format!("{it:?}"),
        PieceWhat::Public(it) => format!("{it:?}"),
        PieceWhat::Farm(it) => format!("{it:?}"),
        PieceWhat::Field(it) => format!("{it:?}"),
        PieceWhat::Way(it) => format!("{it:?}"),
        other => format!("{other:?}"),
    }
}

/// How fine things are, in numbers. "One level of detail" (design page 16): what stands far
/// above its neighbours in this list is drawn too finely, or is too large to be one piece.
fn triangles(groups: &[(&str, Vec<Piece>)], beasts: &[(base::Key, String)]) {
    let of = |p: &Piece, d: Detail| Plain.make(p, d).corners.len() / 3;
    let house = kit::measure();
    println!("{:<52} {:>7} {:>7} {:>7}", "triangles", "near", "usual", "far");
    println!("{:<52} {:>7} {:>7} {:>7}", "the house beside everything", of(&house, Detail::Near), of(&house, Detail::Usual), of(&house, Detail::Far));
    for (name, pieces) in groups {
        println!("\n{name}");
        for p in pieces { println!("  {:<50} {:>7} {:>7} {:>7}", label(p, beasts), of(p, Detail::Near), of(p, Detail::Usual), of(p, Detail::Far)); }
    }
}
