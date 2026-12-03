//! What is drawn where, as text, with no window (Lexi, 2 December 2026, on making the work
//! cheaper: a question about the water answered in seconds, without a picture or a build).
//!
//!     isostate-viewer --new --sandbox --seed 39 --probe 97.6,16.9      a map round a spot
//!     isostate-viewer --new --sandbox --seed 39 --probe 97.6,16.9,1.5  ... 1.5 cells either way
//!     isostate-viewer --new --sandbox --seed 39 --probe shore           the whole island's shore
//!     isostate-viewer --new --sandbox --seed 39 --probe marsh           where the island's marshes are
//!     isostate-viewer --new --sandbox --seed 39 --probe 97.6,16.9,1.2,top.png
//!                                                   ... and a picture of it from straight above
//!
//! The picture (Lexi, the same day: "looking perfectly down ... with the water drawn in blue and the
//! land drawn in red and green depending on whether it's above or below sea-level") is 600 pixels
//! across, each spot as the map has it: blue where water is drawn over ground under the tide (the
//! sea, a river, a lake), pale blue where the sea is drawn over ground above it, red where the
//! ground is under the tide and no water is drawn, green where it is dry land.
//!
//! The map is 48 spots across. Each spot is what the water's two shaders and the ground's mesh
//! make of it: the sea drawn over ground under the tide (`~`) or over ground above it, which the
//! ground paints as water (`^`); a river (`r`) or a lake (`l`); ground under the tide with no
//! water drawn over it (`#`, what Lexi 108 found); dry land (`.`). Beside it, the ground's drawn
//! height every eighth spot. Under it, the spot asked about: its drawn height, its distance from
//! the sea's smooth shore, and the simulation's nearest node, its metres and whether it is wet.
//!
//! `shore` counts, over the whole island, the spots within a tenth of a cell of the sea's shore
//! that are ground under the tide with no water drawn, and those where the sea is drawn over
//! ground above the tide, and names the cells with the most of the first.
//!
//! `marsh` finds the marshes the ground paints (Lexi, 3 December 2026), each a run of the mesh's
//! vertices at least half on marsh, and lists the largest: where, how large, and whether by the
//! sea, where it is painted as saltmarsh. Each is a place to put the camera (`--at X,Z`).

use crate::replay::Replay;
use crate::world::{self, Ground};

/// What `--probe` asks.
#[derive(Clone, Debug, PartialEq)]
pub enum Probe {
    /// a map round a spot, in cells, so far either way, and where its picture goes, if anywhere
    Around(f32, f32, f32, Option<String>),
    /// the whole island's shore, counted
    Shore,
    /// the island's marshes, the largest first
    Marsh,
}

/// How far either way a map reaches unless it is said.
const REACH: f32 = 3.0;
/// Spots across a map.
const ACROSS: usize = 48;

impl Probe {
    pub fn parse(opt: &str, s: &str) -> Result<Probe, String> {
        if s.trim().eq_ignore_ascii_case("shore") {
            return Ok(Probe::Shore);
        }
        if s.trim().eq_ignore_ascii_case("marsh") {
            return Ok(Probe::Marsh);
        }
        // a last part that names a picture
        let (s, picture) = match s.rsplit_once(',') {
            Some((head, p)) if p.trim().to_lowercase().ends_with(".png") => (head, Some(p.trim().to_string())),
            _ => (s, None),
        };
        let n: Vec<f32> = s.split(',').map(|v| crate::number(opt, v)).collect::<Result<_, _>>()?;
        match n[..] {
            [x, z] => Ok(Probe::Around(x, z, REACH, picture)),
            [x, z, r] if r > 0.0 => Ok(Probe::Around(x, z, r, picture)),
            _ => Err(format!("{opt}: {s} should be X,Z or X,Z,REACH in cells (REACH more than nought), with a picture's name after it if one is wanted (X,Z,REACH,top.png), or shore, or marsh")),
        }
    }
}

/// What is drawn at a spot, as one character (the module's head says each).
fn spot(r: &Replay, g: &Ground, x: f32, z: f32) -> char {
    spot_with(g, x, z, &|x, z| r.land.as_ref().is_some_and(|l| in_river(l, x, z)))
}

/// The same, with the rivers asked of `river` (a picture asks them of the few nearby).
fn spot_with(g: &Ground, x: f32, z: f32, river: &dyn Fn(f32, f32) -> bool) -> char {
    let h = world::height_at(g, x, z);
    let Some(laid) = g.laid.as_ref() else {
        // the old kind of island: the sea wherever the ground is under the tide
        return if h < 0.0 { '~' } else { '.' };
    };
    if laid.lake_over(h, x, z).is_some() {
        return 'l';
    }
    if river(x, z) {
        return 'r';
    }
    let sea = laid.sea_shore.w > 0 && laid.sea_shore.at(x, z) < 0.0 || laid.sea_shore.w == 0 && h < 0.0;
    match (sea, h < 0.0) {
        (true, true) => '~',
        (true, false) => '^',
        (false, true) => '#',
        (false, false) => '.',
    }
}

/// Whether a spot lies on a river's water (its width, in metres, of a cell's 2 km).
fn in_river(l: &crate::newland::NewLand, x: f32, z: f32) -> bool {
    l.lines.iter().any(|ln| ln.pts.iter().zip(&ln.width).any(|(p, w)| (p.x - x).hypot(p.y - z) < w / 2000.0 * 0.5 + 0.01))
}

/// The probe's answer, as text.
pub fn run(p: Probe, r: &Replay, g: &Ground) -> String {
    match p {
        Probe::Around(x, z, reach, picture) => {
            let mut out = around(r, g, x, z, reach);
            if let Some(path) = picture {
                out.push_str(&match from_above(r, g, x, z, reach, &path) {
                    Ok(()) => format!("from straight above: {path}\n"),
                    Err(e) => format!("the picture could not be written: {e}\n"),
                });
            }
            out
        }
        Probe::Shore => shore(r, g),
        Probe::Marsh => marsh(r, g),
    }
}

/// Pixels across the picture from straight above.
const PICTURE: usize = 600;

/// The map as a picture from straight above, `PICTURE` pixels across (the module's head).
fn from_above(r: &Replay, g: &Ground, cx: f32, cz: f32, reach: f32, path: &str) -> Result<(), String> {
    // (only the rivers' points near enough to matter are asked, once)
    let near: Vec<(f32, f32, f32)> = r.land.as_ref().map_or(Vec::new(), |l| {
        l.lines.iter().flat_map(|ln| ln.pts.iter().zip(&ln.width)).filter(|(p, _)| (p.x - cx).abs() < reach + 0.2 && (p.y - cz).abs() < reach + 0.2).map(|(p, w)| (p.x, p.y, w / 2000.0 * 0.5 + 0.01)).collect()
    });
    let river = |x: f32, z: f32| near.iter().any(|&(px, pz, rr)| (px - x).hypot(pz - z) < rr);
    let step = 2.0 * reach / PICTURE as f32;
    let mut rgb = Vec::with_capacity(PICTURE * PICTURE * 3);
    for j in 0..PICTURE {
        for i in 0..PICTURE {
            let (x, z) = (cx - reach + (i as f32 + 0.5) * step, cz - reach + (j as f32 + 0.5) * step);
            rgb.extend_from_slice(match spot_with(g, x, z, &river) {
                '~' | 'r' | 'l' => &[40, 100, 215],
                '^' => &[140, 185, 240],
                '#' => &[215, 45, 40],
                _ => &[70, 160, 70],
            });
        }
    }
    // a small cross where the probe was asked
    let mid = PICTURE / 2;
    for d in 0..9usize {
        for (i, j) in [(mid + d - 4, mid), (mid, mid + d - 4)] {
            rgb[(j * PICTURE + i) * 3..(j * PICTURE + i) * 3 + 3].copy_from_slice(&[255, 255, 255]);
        }
    }
    crate::plan::write_picture(path, PICTURE, PICTURE, &rgb)
}

fn around(r: &Replay, g: &Ground, cx: f32, cz: f32, reach: f32) -> String {
    let step = 2.0 * reach / ACROSS as f32;
    let (x0, z0) = (cx - reach + step * 0.5, cz - reach + step * 0.5);
    let mut out = format!(
        "round {cx},{cz}, {reach} cells either way, a spot every {step:.3} cells (x across from {x0:.2}, z down): ~ the sea over ground under the tide, ^ the sea over ground above it (painted as water), r a river, l a lake, # ground under the tide with no water drawn, . dry land; beside it the drawn height every eighth spot\n"
    );
    let mut count = [0usize; 6];
    for j in 0..ACROSS {
        let z = z0 + j as f32 * step;
        let mut row = String::new();
        let mut heights = String::new();
        for i in 0..ACROSS {
            let x = x0 + i as f32 * step;
            let c = spot(r, g, x, z);
            count["~^rl#.".find(c).unwrap_or(5)] += 1;
            row.push(c);
            if i % 8 == 0 {
                heights.push_str(&format!("{:>6.2}", world::height_at(g, x, z)));
            }
        }
        out.push_str(&format!("{z:7.2} {row}  {heights}\n"));
    }
    let names = ["sea over ground under the tide", "sea over ground above it", "river", "lake", "ground under the tide with no water", "dry land"];
    out.push_str(&names.iter().zip(count).map(|(n, c)| format!("{c} {n}")).collect::<Vec<_>>().join(", "));
    out.push('\n');
    // the spot asked about
    let h = world::height_at(g, cx, cz);
    let mut at = format!("at {cx},{cz}: '{}', drawn {h:.3} high", spot(r, g, cx, cz));
    if let Some(laid) = g.laid.as_ref() {
        // (the nearest vertex: its metres as laid through the core's nodes, before the rivers' beds,
        // the straits and the shore's levelling, drawn)
        let res = crate::world::VRES as f32;
        let (vi, vj) = (((cx * res).round() as usize).min(g.gw - 1), ((cz * res).round() as usize).min(g.gh - 1));
        let m = laid.metres[vj * g.gw + vi];
        at.push_str(&format!(" (laid at {m:.2} m, before the rivers' beds, the straits and the shore's levelling; {:.2} on marsh)", laid.marsh[vj * g.gw + vi]));
        if laid.sea_shore.w > 0 {
            at.push_str(&format!(", {:.3} cells from the sea's shore ({})", laid.sea_shore.at(cx, cz).abs(), if laid.sea_shore.at(cx, cz) < 0.0 { "on its sea's side" } else { "on its land's side" }));
        }
    }
    if let Some(l) = r.land.as_ref() {
        let f = l.fine as f32;
        let (i, j) = (((cx * f) as usize).min(l.fw - 1), ((cz * f) as usize).min(l.fh - 1));
        let k = j * l.fw + i;
        let wet = ["not wet", "flood plain", "marsh"].get(l.wet[k] as usize).copied().unwrap_or("wet");
        at.push_str(&format!("; the simulation's nearest node {:.1} m above the sea, {wet}", l.height[k]));
    }
    out.push_str(&at);
    out.push('\n');
    out
}

fn shore(r: &Replay, g: &Ground) -> String {
    let Some(laid) = g.laid.as_ref().filter(|l| l.sea_shore.w > 0) else {
        return "this island's sea has no smooth shore (the old kind of island, or ISOSTATE_OLD_SHORE): nothing to count".to_string();
    };
    let st = 0.0625f32;
    let (mut near, mut dry_under, mut painted) = (0usize, 0usize, 0usize);
    let mut cells = std::collections::BTreeMap::<(i32, i32), usize>::new();
    for zi in 0..((r.h as f32 / st) as usize) {
        for xi in 0..((r.w as f32 / st) as usize) {
            let (x, z) = (xi as f32 * st, zi as f32 * st);
            if laid.sea_shore.at(x, z).abs() > 0.1 {
                continue;
            }
            near += 1;
            match spot(r, g, x, z) {
                '#' => {
                    dry_under += 1;
                    *cells.entry((x as i32, z as i32)).or_default() += 1;
                }
                '^' => painted += 1,
                _ => {}
            }
        }
    }
    let mut worst: Vec<_> = cells.iter().collect();
    worst.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let most = worst.iter().take(6).map(|((x, z), n)| format!("{n} at {}.5,{}.5", x, z)).collect::<Vec<_>>().join("; ");
    let share = |n: usize| 100.0 * n as f64 / near.max(1) as f64;
    format!(
        "the sea's shore: {near} spots within a tenth of a cell of it; {dry_under} ({:.1}%) are ground under the tide with no water drawn, in {} cells (the most: {most}); {painted} ({:.1}%) are the sea over ground above the tide, painted as water by the ground",
        share(dry_under),
        cells.len(),
        share(painted)
    )
}

/// How much of a vertex is marsh for it to count as on one (`Laid::marsh`, 0 to 1).
const ON_MARSH: f32 = 0.5;
/// How near the sea's shore marsh is painted as saltmarsh, in cells (terrain.wesl `sp.salt`, which
/// is all salt to 0.1 and none past 0.4).
const SALT_REACH: f32 = 0.25;

fn marsh(r: &Replay, g: &Ground) -> String {
    let Some(laid) = g.laid.as_ref() else {
        return "this is the old kind of island, which has no marsh".to_string();
    };
    let (gw, gh) = (g.gw, g.gh);
    let res = crate::world::VRES as f32;
    let on: Vec<bool> = (0..gw * gh).map(|k| laid.marsh.get(k).is_some_and(|&m| m >= ON_MARSH) && g.hgt[k] > -0.004).collect();
    let mut seen = vec![false; gw * gh];
    // each marsh: its vertices, the sum of their places, and how many lie by the sea
    let mut found: Vec<(usize, f32, f32, usize)> = Vec::new();
    for start in 0..gw * gh {
        if !on[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![start];
        let (mut n, mut sx, mut sz, mut salt) = (0usize, 0.0f32, 0.0f32, 0usize);
        while let Some(k) = stack.pop() {
            let (i, j) = (k % gw, k / gw);
            let (x, z) = (i as f32 / res, j as f32 / res);
            n += 1;
            sx += x;
            sz += z;
            if laid.sea_shore.w > 0 && laid.sea_shore.at(x, z) < SALT_REACH {
                salt += 1;
            }
            for (a, b) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
                let (u, v) = (i as isize + a, j as isize + b);
                if u >= 0 && v >= 0 && (u as usize) < gw && (v as usize) < gh {
                    let q = v as usize * gw + u as usize;
                    if on[q] && !seen[q] {
                        seen[q] = true;
                        stack.push(q);
                    }
                }
            }
        }
        found.push((n, sx / n as f32, sz / n as f32, salt));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    let land = (0..gw * gh).filter(|&k| g.hgt[k] > -0.004).count().max(1);
    let all: usize = found.iter().map(|f| f.0).sum();
    // a vertex stands for a square of the mesh, an eighth of a cell (250 m) a side
    let km2 = |n: usize| n as f32 * (2.0 / res) * (2.0 / res);
    let mut out = String::new();
    if let Some(l) = r.land.as_deref() {
        // the simulation's marsh, and how much of what lies low by the sea is drawn (newland::marsh)
        let m = crate::newland::marsh::marsh(l);
        let node_km2 = 0.25;
        let all = l.wet.iter().filter(|&&w| w == crate::newland::WET_MARSH).count();
        let by_sea = m.by_sea.iter().filter(|&&b| b).count();
        let kept = (0..m.drawn.len()).filter(|&n| m.by_sea[n] && m.drawn[n] >= 0.5).count();
        let mut bins = [0usize; 6];
        for n in (0..m.drawn.len()).filter(|&n| m.by_sea[n]) {
            bins[((m.exposure[n] / 0.1) as usize).min(5)] += 1;
        }
        out.push_str(&format!(
            "the simulation's marsh: {all} nodes, {:.1} square km; {by_sea} of them low by the sea, of which {kept} are drawn, where the sea beside them is sheltered (its exposure under {:.2}: 0 closed in, a half an open coast)\n  the sea's exposure beside them, by tenths: {}\n",
            all as f32 * node_km2,
            0.5 * (crate::newland::marsh::EXPOSED_FROM + crate::newland::marsh::EXPOSED),
            bins.iter().enumerate().map(|(i, b)| format!("{}{}: {b}", i as f32 / 10.0, if i == 5 { "+" } else { "" })).collect::<Vec<_>>().join(", ")
        ));
        // the longest stretches of what is left out, each a run of nodes touching
        let out_of = |n: usize| m.by_sea[n] && m.drawn[n] < 0.5;
        let mut seen = vec![false; m.drawn.len()];
        let mut runs: Vec<(usize, f32, f32, f32)> = Vec::new();
        for start in (0..m.drawn.len()).filter(|&n| out_of(n)) {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            let mut stack = vec![start];
            let (mut k, mut sx, mut sy, mut se) = (0usize, 0.0f32, 0.0f32, 0.0f32);
            while let Some(n) = stack.pop() {
                let p = l.node_xy(n);
                k += 1;
                sx += p.x;
                sy += p.y;
                se += m.exposure[n];
                let (i, j) = ((n % l.fw) as isize, (n / l.fw) as isize);
                for (a, b) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let (u, v) = (i + a, j + b);
                    if u >= 0 && v >= 0 && (u as usize) < l.fw && (v as usize) < l.fh {
                        let q = v as usize * l.fw + u as usize;
                        if out_of(q) && !seen[q] {
                            seen[q] = true;
                            stack.push(q);
                        }
                    }
                }
            }
            runs.push((k, sx / k as f32, sy / k as f32, se / k as f32));
        }
        runs.sort_by(|a, b| b.0.cmp(&a.0));
        if !runs.is_empty() {
            out.push_str("  left out, by an open sea, the longest stretches (--at X,Z):\n");
        }
        for &(k, x, y, e) in runs.iter().take(5) {
            out.push_str(&format!("    {k} nodes at {x:.2},{y:.2}, the sea's exposure {e:.2}\n"));
        }
    }
    out.push_str(&format!("drawn: {} marshes, {:.1} square km in all, {:.1}% of the land's vertices", found.len(), km2(all), 100.0 * all as f32 / land as f32));
    out.push_str(if found.is_empty() { "\n" } else { "; the largest, each with where to put the camera (--at X,Z):\n" });
    for &(n, x, z, salt) in found.iter().take(12) {
        let by_sea = salt * 3 >= n;
        out.push_str(&format!("  {:.2} square km at {x:.2},{z:.2}{}\n", km2(n), if by_sea { format!(", by the sea (saltmarsh), {}% of it", 100 * salt / n) } else { ", inland (fen)".to_string() }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_is_a_spot_with_its_reach_or_the_shore() {
        assert_eq!(Probe::parse("--probe", "97.6,16.9"), Ok(Probe::Around(97.6, 16.9, REACH, None)));
        assert_eq!(Probe::parse("--probe", "97.6,16.9,1.5"), Ok(Probe::Around(97.6, 16.9, 1.5, None)));
        assert_eq!(Probe::parse("--probe", "97.6,16.9,1.5,out/top.png"), Ok(Probe::Around(97.6, 16.9, 1.5, Some("out/top.png".into()))));
        assert_eq!(Probe::parse("--probe", "97.6,16.9,top.PNG"), Ok(Probe::Around(97.6, 16.9, REACH, Some("top.PNG".into()))));
        assert_eq!(Probe::parse("--probe", "Shore"), Ok(Probe::Shore));
        assert_eq!(Probe::parse("--probe", "marsh"), Ok(Probe::Marsh));
        for bad in ["97.6", "1,2,0", "1,2,3,4", "here"] {
            assert!(Probe::parse("--probe", bad).is_err(), "{bad}");
        }
    }
}
