//! Every piece of the kit beside a house, on one sheet (design page 17: "Every asset can be
//! seen beside a house on one sheet, in each of its ages and states").
//!
//! A sheet that ends in `.png` is a photograph: the pieces stand on a table in rows with a house
//! beside each, in the game's own light, in sun, in snow or at night (`sheets.rs`). One that ends
//! in `.svg` is a drawing any browser opens, made without a graphics card, one piece to a cell. Its
//! light is only like the game's: it is for judging outline and size.

use super::Command;
use super::args::Args;
use super::planet::save;
use base::key_of;
use glam::Vec3;
use super::sheets::{self, Air};
use super::small;
use kit::{AnimalState, WayPart, Detail, Kit, Mesh, Piece, PieceWhat, Plain, State, TreeState};
use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;

pub(crate) const SHOWROOM: Command = Command {
    name: "showroom",
    short: "draws every piece beside a house, on one sheet",
    help: "
iso-run showroom: one of every piece that can be drawn, each beside the same terraced house.

  iso-run showroom --group houses --out houses.png
  iso-run showroom --group houses --snow 1 --season 0.05 --out winter.png
  iso-run showroom --group works --detail all --out works.svg

  --out FILE       the sheet (default showroom.png). A .png is photographed in the game's own
                   light, with as many pages as it takes; an .svg is for any browser, and is made
                   without a graphics card
  --group NAME     houses, works, mines, public, farms, fields, trees, animals, vehicles,
                   ways, people or sites (default: all of them)
  --only TEXT      of those, the ones with this in their name. Can be given several times
  --detail NAME    near, usual or far; in an .svg also all three beside one another. In a .png
                   without it each is as fine as it would be at that distance
  --plain          the bare blocks and not what is drawn
  --season X       a share of the year, 0 to 1 (default 0.45)
  --snow X         how much snow lies, 0 to 1
  --night          with the lamps lit
  --round DEGREES  so far turned from facing the eye (default -28)
  --tip DEGREES    seen from so far above (default 38)
  --wide METRES    how much of the table one row takes (default: by what is on it)
  --dots N         how wide a .png is (default 2000)
  --pictures       the small pictures of the pages instead, three sizes of each on light and
                   on dark; says what the facts name and nobody has drawn. --only WORD takes
                   the keys with it in them
  --count          writes no sheet, and lists how many triangles each piece has near, at the
                   usual height and far away, and what each weighs on the card
",
    run,
};

const DETAILS: [(Detail, &str); 3] = [(Detail::Near, "near"), (Detail::Usual, "usual"), (Detail::Far, "far")];
/// One picture on the sheet, in points, and what is written below it.
const CELL: [f32; 2] = [230.0, 170.0];
const FOOT: f32 = 26.0;
const ACROSS: usize = 6;

fn run(args: &mut Args) -> Result<(), String> {
    let out = args.text("out")?.unwrap_or("showroom.png".to_string());
    let group = args.text("group")?;
    let only: Vec<String> = args.texts("only")?.into_iter().map(|t| t.to_lowercase()).collect();
    let painted = !out.ends_with(".svg");
    let detail = args.text("detail")?;
    let count = args.flag("count");
    let small = args.flag("pictures");
    let kit: Arc<dyn Kit> = if args.flag("plain") { Arc::new(Plain) } else { Arc::new(drawn::Drawn) };
    let air = Air {
        season: args.number("season", 0.45)?,
        snow: args.number("snow", 0.0)?,
        night: args.flag("night"),
        turn: args.number("round", -28.0f32)?.to_radians(),
        tip: args.number("tip", 38.0f32)?.to_radians(),
        ground: scene::GroundInk::Yard,
    };
    let wide = args.text("wide")?.map(|w| w.parse::<f32>().map_err(|_| format!("--wide {w}: that is no number"))).transpose()?;
    let dots = args.number("dots", 2000u32)?;
    args.done()?;
    if small { return small_ones(&only, Path::new(&out)); }
    let mut all = kit::showroom();
    living(&mut all);
    let names: Vec<&str> = all.iter().map(|g| g.0).collect();
    if let Some(g) = group.as_deref().filter(|g| !names.contains(g)) { return Err(format!("there is no group \"{g}\"; there are {}", names.join(", "))); }
    let beasts = beasts();
    let wanted = |p: &Piece| only.is_empty() || only.iter().any(|t| label(p, &beasts).to_lowercase().contains(t.as_str()));
    let mut chosen: Vec<_> = all.into_iter().filter(|g| group.as_deref().is_none_or(|name| name == g.0)).collect();
    for g in &mut chosen { g.1.retain(wanted); }
    chosen.retain(|g| !g.1.is_empty());
    if chosen.is_empty() { return Err("nothing in the showroom has that in its name".to_string()); }
    if count { triangles(&*kit, &chosen, &beasts); return Ok(()); }
    if painted {
        let detail = match detail.as_deref() {
            None => None,
            Some(name) => Some(DETAILS.into_iter().find(|d| d.1 == name).ok_or_else(|| format!("--detail {name}: there is near, usual and far"))?.0),
        };
        for (name, pieces) in &chosen {
            let named: Vec<(Piece, String)> = pieces.iter().map(|p| (p.clone(), label(p, &beasts))).collect();
            // Green things on grass, all else on the ground of a yard.
            let air = Air { ground: if matches!(*name, "trees" | "animals" | "fields") { scene::GroundInk::Meadow } else { air.ground }, ..air };
            let file = if chosen.len() == 1 { out.clone() } else { out.replace(".png", &format!("-{name}.png")) };
            sheets::photograph(&kit, &named, detail, &air, wide, dots, Path::new(&file))?;
        }
        return Ok(());
    }
    let detail = detail.unwrap_or("usual".to_string());
    let details: Vec<(Detail, &str)> = DETAILS.into_iter().filter(|d| detail == "all" || detail == d.1).collect();
    if details.is_empty() { return Err(format!("--detail {detail}: there is near, usual, far and all")); }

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
            cell(&*kit, &mut body, piece, *detail, x, top, &under);
        }
        y += (CELL[1] + FOOT) * cells.len().div_ceil(across) as f32 + 14.0;
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {wide:.0} {y:.0}\" width=\"{wide:.0}\" height=\"{y:.0}\">\n<style>text{{font:11px sans-serif;fill:#4a3b30}}.h{{font-size:19px;font-weight:bold}}polygon{{stroke-width:.35;stroke-linejoin:round}}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"#efe6d2\"/>\n{body}</svg>\n"
    );
    save(Path::new(&out), svg.as_bytes())
}

/// The small pictures of the pages on as many sheets as it takes.
fn small_ones(only: &[String], out: &Path) -> Result<(), String> {
    let physics = matter::earth().map_err(|t| format!("{t:?}"))?;
    let facts = matter::work_out(&physics, &matter::Here::default()).map_err(|t| format!("{t:?}"))?.catalogue;
    let mut keys: Vec<String> = small::asked(&facts);
    // What else the table has: branches of what is known, groups of people.
    let more: Vec<String> = scene::pictures::keys().into_iter().map(str::to_string).filter(|k| !keys.contains(k)).collect();
    keys.extend(more);
    keys.retain(|k| only.is_empty() || only.iter().any(|t| k.contains(t.as_str())));
    for (n, some) in keys.chunks(100).enumerate() {
        let (dots, size, words) = small::sheet(some);
        let stem = out.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
        let file = if keys.len() <= 100 { out.to_path_buf() } else { out.with_file_name(format!("{stem}-{}.png", n + 1)) };
        save(&file, &draw::written(&dots, size))?;
        for line in words { println!("  {line}"); }
    }
    for line in small::faults(&facts) { println!("{line}"); }
    Ok(())
}

/// The house at the left, the piece at the right, on one ground and to one scale. Seen from
/// the front, x runs to the left.
fn cell(kit: &dyn Kit, body: &mut String, piece: &Piece, detail: Detail, x: f32, y: f32, under: &str) {
    let house = kit::measure();
    let (a, b) = (kit.stands_on(&house), kit.stands_on(piece));
    // Fronts in one line, with a door's width and a little more between them.
    let gap = 3.0 + 0.1 * b[0];
    let mut faces = Vec::new();
    project(&kit.make(&house, detail), Vec3::new((a[0] + b[0]) / 2.0 + gap, 0.0, a[1] / 2.0), &mut faces);
    project(&kit.make(piece, detail), Vec3::new(0.0, 0.0, b[1] / 2.0), &mut faces);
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

/// Plants and animals are known by a scramble of their names; here are the names.
fn beasts() -> Vec<(base::Key, String)> {
    matter::earth().map_or_else(|_| Vec::new(), |earth| {
        let f = &earth.facts;
        f.herd.iter().map(|h| &h.key).chain(f.animal.iter().map(|a| &a.key)).chain(f.plant.iter().map(|p| &p.key)).map(|k| (key_of(k), k.clone())).collect()
    })
}

/// All that is on the sheets in each of its turns, and then houses, works, trains and trees of
/// whatever size, age and state comes out of a hat.
pub fn many() -> Vec<Piece> {
    let mut all = kit::showroom();
    living(&mut all);
    let shown: Vec<Piece> = all.into_iter().flat_map(|g| g.1).collect();
    let mut out: Vec<Piece> = shown.iter().flat_map(|p| [0u8, 3, 6].map(|turn| Piece { turn, ..p.clone() })).collect();
    let hat = base::Chance::new(key_of("pieces out of a hat").0);
    for n in 0..9000i64 {
        let own = hat.nth(n);
        let pick = |why: &str, from: i64, to: i64| (from + own.why(why).below((to - from + 1) as u64) as i64) as u16;
        let Some(shown) = shown.get(own.why("which").below(shown.len() as u64) as usize) else { continue };
        let mut p = shown.clone();
        p.turn = pick("turn", 0, 7) as u8;
        let state = [State::InUse, State::Empty, State::Cold, State::Broken, State::Roofless][pick("state", 0, 4) as usize];
        match &mut p.what {
            PieceWhat::House(h) => {
                (h.wide, h.deep, h.storeys, h.decade, h.state) = (pick("wide", 40, 420), pick("deep", 40, 260), pick("storeys", 0, if matches!(h.style, kit::Style::Slab | kit::Style::Tower) { 22 } else { 6 }) as u8, pick("decade", 170, 206) as u8, state);
                // A tower stands on a square, and a slab is long.
                if h.style == kit::Style::Tower { h.deep = h.wide.clamp(140, 300); h.wide = h.deep; }
                if h.style == kit::Style::Slab { h.wide = h.wide.max(240); }
                h.joined = [pick("left", 0, 1) == 1, pick("right", 0, 1) == 1];
                h.shop = pick("shop", 0, 3) == 0;
            }
            PieceWhat::Plant(w) => {
                use kit::PlantWhat::*;
                // What stands about its middle is as deep as it is wide, and what is laid out is not
                // much longer one way than the other.
                let round = matches!(w.what, ArcFurnace | BlastFurnace | BottleKiln | RoundKiln | Chimney | Column | Converter | CoolingTower | Flare | Furnace | Gasholder | Reactor | Silo | Tank | Vat | WaterTower | Windmill | Turbine);
                let wide = pick("wide", 15, if round { 500 } else { 1600 });
                let deep = if round { wide } else if matches!(w.what, Wall | Gate | Conveyor | PipeBridge) { pick("thick", 3, 40) } else { pick("deep", i64::from(wide) * 3 / 10, i64::from(wide) * 13 / 10).max(12) };
                (w.wide, w.deep, w.tall, w.decade, w.state) = (wide, deep, pick("tall", 20, 400), pick("decade", 170, 206) as u8, state);
            }
            PieceWhat::Tree { tall, .. } => *tall = pick("tall", 1, 800),
            PieceWhat::Vehicle(v) => v.decade = pick("decade", 170, 206) as u8,
            PieceWhat::Heap { wide, .. } => *wide = pick("wide", 5, 700),
            PieceWhat::Ruin { wide, deep, tall } => (*wide, *deep, *tall) = (pick("wide", 20, 700), pick("deep", 20, 500), pick("tall", 10, 200)),
            PieceWhat::Way(WayPart::StoneArch { long, high, .. }) => (*long, *high) = (pick("long", 5, 520), pick("high", 5, 700)),
            PieceWhat::Mine(kit::MinePart::Tip { wide, tall, .. }) => (*wide, *tall) = (pick("wide", 20, 3000), pick("tall", 10, 900)),
            PieceWhat::Farm(kit::FarmPart::Barn { wide, .. } | kit::FarmPart::SteelShed { wide }) => *wide = pick("wide", 30, 900),
            PieceWhat::Public(kit::Public::Church { wide, .. }) => *wide = pick("wide", 30, 260),
            _ => {}
        }
        out.push(p);
    }
    out
}

/// Every plant and every animal of the facts, as tall as a grown one usually is, and then the few
/// that stand for all in their states.
fn living(all: &mut [(&'static str, Vec<Piece>)]) {
    let Ok(earth) = matter::earth() else { return };
    let f = &earth.facts;
    let dm = |m: f64| (m * 7.4).round().clamp(1.0, 9999.0) as u16;
    for (name, pieces) in all {
        let named: Vec<Piece> = match *name {
            "trees" => f.plant.iter().enumerate().map(|(n, p)| Piece { what: PieceWhat::Tree { key: key_of(&p.key), shape: p.shape, tall: dm(p.tall_m), hard: p.hard, state: TreeState::Leaf }, turn: (n % 8) as u8 }).collect(),
            "animals" => {
                let keys = f.herd.iter().map(|h| &h.key).chain(f.animal.iter().map(|a| &a.key));
                keys.enumerate().map(|(n, k)| Piece { what: PieceWhat::Animal { key: key_of(k), male: n % 2 == 0 && n >= f.herd.len(), state: AnimalState::Standing }, turn: (n % 8) as u8 }).collect()
            }
            _ => continue,
        };
        // The trees of the kit's own list have no names, so its states are shown on an oak.
        for p in pieces.iter_mut() { if let PieceWhat::Tree { key, .. } = &mut p.what { *key = key_of("oak"); } }
        pieces.retain(|p| !matches!(&p.what, PieceWhat::Tree { state: TreeState::Leaf, .. } | PieceWhat::Animal { state: AnimalState::Standing, .. }));
        let states = std::mem::replace(pieces, named);
        pieces.extend(states);
    }
}

fn label(piece: &Piece, beasts: &[(base::Key, String)]) -> String {
    let state = |s: State| if s == State::InUse { String::new() } else { format!(", {s:?}") };
    let year = |decade: u8| u32::from(decade) * 10;
    match &piece.what {
        PieceWhat::House(h) => format!("{:?} {}{}{}", h.style, year(h.decade), if h.shop { ", with a shop" } else { "" }, state(h.state)),
        PieceWhat::Plant(p) => format!("{:?} {}{}", p.what, year(p.decade), state(p.state)),
        PieceWhat::Tree { key, shape, state, .. } => format!("{}, {state:?}", beasts.iter().find(|b| b.0 == *key).map_or(format!("{shape:?}"), |b| b.1.clone())),
        PieceWhat::Animal { key, male, state } => format!("{}{}, {state:?}", beasts.iter().find(|b| b.0 == *key).map_or("an animal", |b| b.1.as_str()), if *male { ", male" } else { "" }),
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
fn triangles(kit: &dyn Kit, groups: &[(&str, Vec<Piece>)], beasts: &[(base::Key, String)]) {
    let of = |p: &Piece| [Detail::Near, Detail::Usual, Detail::Far].map(|d| { let m = kit.make(p, d); (m.corners.len() / 3, m.points.len() * 20 + m.corners.len() * 4, sheets::bounds(&m)) });
    let line = |name: &str, p: &Piece| {
        let [near, usual, far] = of(p);
        let (lo, hi) = near.2;
        let on = kit.stands_on(p);
        println!(
            "{name:<52} {:>7} {:>7} {:>7} {:>7.0} {:>7.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1}",
            near.0, usual.0, far.0, (near.1 + usual.1 + far.1) as f64 / 1024.0, hi.x - lo.x, hi.z - lo.z, hi.y, on[0], on[1]
        );
    };
    println!("{:<52} {:>7} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6} {:>6} {:>6}", "", "near", "usual", "far", "kB", "wide", "deep", "high", "stands", "on");
    line("the house beside everything", &kit::measure());
    for (name, pieces) in groups {
        println!("\n{name}");
        for p in pieces { line(&format!("  {}", label(p, beasts)), p); }
    }
}
