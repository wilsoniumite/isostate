//! Pieces of the kit on a table, in rows with a house beside each, photographed in the game's
//! own light: in sun, under snow, at night. This is where a new asset is judged.

use super::planet::{fine, save};
use base::{Day, TractId};
use board::Thing;
use draw::{Frame, Painter, Sheet, Shown, Sun};
use glam::Vec3;
use kit::{Detail, Kit, Mesh, Piece};
use scene::{Eye, GroundInk, GroundMesh, LARGER, Label, Lit, Patch, PatchKey, Placed, Season, Stage, When};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// How the sheet is lit and what lies on it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Air { pub season: f32, pub snow: f32, pub night: bool, pub turn: f32, pub tip: f32, pub ground: GroundInk }

/// Whatever is asked for, in one detail only.
struct Only { kit: Arc<dyn Kit>, detail: Detail }
impl Kit for Only {
    fn make(&self, piece: &Piece, _: Detail) -> Mesh { self.kit.make(piece, self.detail) }
    fn stands_on(&self, piece: &Piece) -> [f32; 2] { self.kit.stands_on(piece) }
}

/// One thing on the table: which row of the pieces, where its middle is, what is written before it.
struct Put { row: u32, at: [f32; 2], front: f32, name: String }
struct Page { puts: Vec<Put>, wide: f32, deep: f32, high: f32 }

/// How far a mesh reaches from its middle, as it stands turned to the eye, and how high.
fn reach(mesh: &Mesh, turn: f32) -> ([f32; 2], [f32; 2], f32) {
    let (mut lo, mut hi, mut high) = ([0.0f32; 2], [0.0f32; 2], 0.0f32);
    let (s, c) = turn.sin_cos();
    for p in &mesh.points {
        let q = [p[0] * c + p[2] * s, p[2] * c - p[0] * s];
        for i in 0..2 { lo[i] = lo[i].min(q[i]); hi[i] = hi[i].max(q[i]); }
        high = high.max(p[1]);
    }
    (lo, hi, high)
}

/// Rows of a like width, the house first in each, and as many rows to a page as stay in shape.
fn lay(kit: &dyn Kit, pieces: &[(Piece, String)], house: &Piece, turn: f32, tip: f32, wide: Option<f32>) -> (Vec<Piece>, Vec<Page>) {
    let mut rows = vec![house.clone()];
    let of = |p: &Piece| reach(&kit.make(p, Detail::Usual), turn);
    let measured: Vec<_> = pieces.iter().map(|(p, _)| of(p)).collect();
    let own = of(house);
    let across = |r: &([f32; 2], [f32; 2], f32)| r.1[0] - r.0[0];
    let widest = measured.iter().map(across).fold(across(&own), f32::max);
    let all: f32 = measured.iter().map(|r| across(r) * 1.25 + 2.0).sum();
    // About three times as wide as it is deep, whatever is on it.
    let wide = wide.unwrap_or((all * widest * 1.9).sqrt()).max(widest * 1.15 + across(&own) * 1.1);
    let mut pages: Vec<Page> = Vec::new();
    let mut page = Page { puts: Vec::new(), wide, deep: 0.0, high: 0.0 };
    let mut n = 0;
    while n < pieces.len() {
        let mut x = across(&own) * 1.1;
        let mut row = Vec::new();
        while n + row.len() < pieces.len() {
            let r = &measured[n + row.len()];
            // Room for its name as well.
            let gap = (0.16 * across(r)).max(wide * 0.085 - across(r));
            if !row.is_empty() && x + across(r) + gap > wide { break; }
            row.push(x + gap - r.0[0]);
            x += gap + across(r);
        }
        let used = &measured[n..n + row.len()];
        let high = used.iter().map(|r| r.2).fold(own.2, f32::max);
        let back = used.iter().map(|r| -r.0[1]).fold(-own.0[1], f32::max);
        let front = used.iter().map(|r| r.1[1]).fold(own.1[1], f32::max);
        // Nothing of a row hides what stands behind it.
        let behind = back + high / tip.tan() * 0.8;
        if !page.puts.is_empty() && page.deep + behind + front > wide * 0.95 {
            pages.push(std::mem::replace(&mut page, Page { puts: Vec::new(), wide, deep: 0.0, high: 0.0 }));
        }
        let z = page.deep + behind;
        page.puts.push(Put { row: 0, at: [-own.0[0], z], front: own.1[1], name: String::new() });
        for (k, x) in row.iter().enumerate() {
            let (piece, name) = &pieces[n + k];
            let at = rows.iter().position(|p| p == piece).unwrap_or_else(|| { rows.push(piece.clone()); rows.len() - 1 });
            page.puts.push(Put { row: at as u32, at: [*x, z], front: measured[n + k].1[1], name: name.clone() });
        }
        page.deep = z + front + wide * 0.055;
        page.high = page.high.max(high);
        n += row.len();
    }
    if !page.puts.is_empty() { pages.push(page); }
    (rows, pages)
}

fn table(page: &Page, turn: f32, air: &Air) -> Patch {
    let side = page.wide.max(page.deep) * 4.0 * LARGER;
    let inset = (side - page.wide * LARGER) / 2.0;
    let points = vec![[0.0, 0.0, 0.0], [side, 0.0, 0.0], [side, 0.0, side], [0.0, 0.0, side]];
    let ground = GroundMesh { faces: vec![[0.0, 1.0, 0.0]; 4], inks: vec![air.ground; 4], tract: vec![u32::MAX; 4], wears: Vec::new(), tone: Vec::new(), corners: vec![0, 3, 1, 1, 3, 2], points };
    let placed = page
        .puts
        .iter()
        .map(|p| Placed { piece: p.row, at: [inset + p.at[0] * LARGER, 0.0, inset + p.at[1] * LARGER], turn, size: [LARGER; 3], of: Thing::Region, risen: 1.0, lit: Lit::Electric, climbs: 0.0 })
        .collect();
    Patch {
        key: PatchKey { x: 0, y: 0, detail: Detail::Near, size: 0 },
        from: [-f64::from(inset), f64::from(inset)],
        ground,
        water: GroundMesh::default(),
        placed,
        movers: Vec::new(),
        smoke: Vec::new(),
        wide_m: side,
        tall_m: [0.0, page.high * LARGER],
    }
}

/// Writes one picture for each page, and gives back their names.
pub(crate) fn photograph(kit: &Arc<dyn Kit>, pieces: &[(Piece, String)], detail: Option<Detail>, air: &Air, wide: Option<f32>, dots: u32, out: &Path) -> Result<Vec<PathBuf>, String> {
    let kit: Arc<dyn Kit> = match detail { Some(detail) => Arc::new(Only { kit: kit.clone(), detail }), None => kit.clone() };
    // Fronts look away from the eye until they are turned round.
    let turn = std::f32::consts::PI + air.turn;
    // What is of a like size stands together: a cooling tower on the sheet of a wall would leave
    // nothing of the wall to look at. Within a size everything keeps its order.
    let size = |p: &Piece| { let (lo, hi, high) = reach(&kit.make(p, Detail::Far), turn); (hi[0] - lo[0]).max(high) };
    let mut sizes: Vec<f32> = pieces.iter().map(|p| size(&p.0)).collect();
    sizes.sort_by(f32::total_cmp);
    let mut ends: Vec<f32> = Vec::new();
    for s in sizes { if wide.is_none() && ends.last().is_none_or(|e| s > *e) { ends.push(s * 2.7); } }
    if ends.is_empty() { ends.push(f32::MAX); }
    let mut sheets = Vec::new();
    let mut from = 0.0;
    for end in ends {
        let like: Vec<(Piece, String)> = pieces.iter().filter(|p| { let s = size(&p.0); s > from && s <= end || (from == 0.0 && s <= 0.0) }).cloned().collect();
        from = end;
        if !like.is_empty() { sheets.push(lay(&*kit, &like, &kit::measure(), turn, air.tip, wide)); }
    }
    let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
    let many: usize = sheets.iter().map(|s| s.1.len()).sum();
    let mut files = Vec::new();
    for (n, (rows, page)) in sheets.iter().flat_map(|(rows, pages)| pages.iter().map(move |p| (rows, p))).enumerate() {
        let patch = table(page, turn, air);
        let stage = Stage::showing(kit.clone(), rows.clone(), vec![Arc::new(patch)], Season::even(air.snow, air.season));
        // As much of the table as the page needs, seen from above and before. The front of the
        // table is nearer than its middle, and has to be in the picture from end to end as well.
        let nearer = page.deep * air.tip.cos() / 2.0;
        let seen = (page.deep * air.tip.sin() + page.high * air.tip.cos() * 0.3).max(page.wide * 0.40);
        let shape = (page.wide * 1.05 / seen).min(2.5);
        let far = (page.wide * 1.04 / shape).max(seen) / 2.0 / (Eye::FIELD / 2.0).tan() + nearer;
        let eye = Eye {
            at: [f64::from(page.wide * LARGER / 2.0), -f64::from(page.deep * LARGER / 2.0)],
            far: f64::from(far * LARGER),
            turn: 0.0,
            tip: air.tip,
            shape,
        };
        let labels: Vec<Label> = page
            .puts
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.name.is_empty())
            .map(|(k, p)| Label {
                at: [f64::from(p.at[0] * LARGER), -f64::from((p.at[1] + p.front + page.wide * 0.03) * LARGER), 0.0],
                text: p.name.replace('_', " ").replace([ '{', '}' ], ""),
                of: Thing::Tract(TractId(k as u32)),
                weight: 1.0,
                under: None,
                lie: None,
            })
            .collect();
        let frame = Frame {
            what: Shown::Region {
                stage: &stage,
                eye,
                when: When { day: Day::FIRST, season: air.season, fields: air.season, held: true, hour: air.night.then_some(screens::EVENING) },
                sun: Sun::over(50.0, air.season, air.night.then_some(screens::EVENING)),
                hills: 1.0,
                layers: &[],
                labels: &labels,
                slice: None,
                chosen: None,
            },
            seconds: 0.0,
            air: 0.0,
            sheet: &Sheet { scale: 1.0, ..Default::default() },
        };
        let picture = painter.picture(&frame, dots, (dots as f32 / shape) as u32);
        let file = if many == 1 { out.to_path_buf() } else {
            let stem = out.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
            out.with_file_name(format!("{stem}-{}.png", n + 1))
        };
        save(&file, &picture)?;
        files.push(file);
    }
    Ok(files)
}

/// The least and the greatest corner of a mesh, for whoever wants to know how large it came out.
pub(crate) fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
    mesh.points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p))))
}
