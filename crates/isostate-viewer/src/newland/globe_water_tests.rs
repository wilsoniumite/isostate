//! The water of a piece of a globe as the viewer draws it, measured beside the islands'
//! (docs/designs/globe.md at the tag v0.6.0, "The globe's water in the game"): the waterfalls the rivers have, how
//! high and how long, and how many stand at a river's mouth.
//!
//!     ISOSTATE_GLOBE_CACHE=DIR cargo test -p isostate-viewer --bin isostate-viewer globe_water -- --ignored --nocapture
//!
//! with DIR the folder the planets are kept in (each is made, a minute, where it is not).

use super::ground::{metres, rivers};
use super::NewLand;
use crate::rivers::{falls, River};

/// The land of piece of a globe `seed` (planet `seed`, the game's settings), or of
/// the tests' island `seed`, as the viewer's new land, with the record's class of each cell.
pub(super) fn land_of(seed: u64, globe: bool) -> (NewLand, Vec<u8>) {
    let mut p = isostate_core::default_params();
    p.seed = seed;
    // (the land is a piece of a globe as it comes; the other is the tests' frozen island)
    if !globe {
        isostate_core::params::test_island_land(&mut p);
    }
    let world = isostate_core::landcells::generate_land(seed, p.W, p.H, p.n_towns, &p.land);
    let lf = world.landform.as_deref().expect("the land's form");
    (NewLand::from_core(lf, world.W, world.H), world.terrain.clone())
}

/// What the falls of a set of rivers come to: how many, how many at a mouth (their foot within
/// half a cell of where a river that reaches the sea ends), their drops and lengths in metres.
pub(super) struct Falls {
    pub n: usize,
    pub at_mouth: usize,
    pub drop_m: Vec<f32>,
    pub len_m: Vec<f32>,
    /// the grade of each, and of the kilometre above its top and below its foot (rise over run)
    pub grade: Vec<f32>,
    pub above: Vec<f32>,
    pub below: Vec<f32>,
    /// whether each is drawn as a waterfall (else rapids), and where each is, in cells
    pub sheer: Vec<bool>,
    pub at: Vec<(f32, f32)>,
}

pub(super) fn falls_of(rv: &[River]) -> Falls {
    let mut out = Falls { n: 0, at_mouth: 0, drop_m: Vec::new(), len_m: Vec::new(), grade: Vec::new(), above: Vec::new(), below: Vec::new(), sheer: Vec::new(), at: Vec::new() };
    for r in rv {
        let n = r.pts.len();
        for (top, foot) in falls(r, 0, n) {
            out.n += 1;
            let rest: f32 = r.pts[foot..].windows(2).map(|p| p[0].distance(p[1])).sum();
            if r.mouth && rest < 0.5 {
                out.at_mouth += 1;
            }
            let mut s = vec![0.0f32; n];
            for i in 1..n {
                s[i] = s[i - 1] + r.pts[i].distance(r.pts[i - 1]) * 2000.0;
            }
            let lev = |i: usize| metres(r.level[i]);
            let drop = lev(top) - lev(foot);
            let len = s[foot] - s[top];
            out.drop_m.push(drop);
            out.len_m.push(len);
            out.grade.push(drop / len.max(1.0));
            let up = (0..top).rev().find(|&i| s[top] - s[i] >= 1000.0).unwrap_or(0);
            let down = (foot..n).find(|&i| s[i] - s[foot] >= 1000.0).unwrap_or(n - 1);
            out.above.push((lev(up) - lev(top)) / (s[top] - s[up]).max(1.0));
            out.below.push((lev(foot) - lev(down)) / (s[down] - s[foot]).max(1.0));
            out.sheer.push(crate::rivers::sheer(r, top, foot));
            out.at.push((r.pts[top].x, r.pts[top].y));
        }
    }
    out
}

fn spread(v: &[f32]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    let mut v = v.to_vec();
    v.sort_by(f32::total_cmp);
    let at = |p: f32| v[((v.len() - 1) as f32 * p).round() as usize];
    format!("{:.0}/{:.0}/{:.0}", at(0.0), at(0.5), at(1.0))
}

#[test]
#[ignore]
fn globe_water() {
    use rayon::prelude::*;
    let told: Vec<String> = [(7u64, false), (2, false), (3, false)]
        .into_iter()
        .chain((1u64..=8).map(|s| (s, true)))
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|(seed, globe)| {
            let (l, terrain) = land_of(seed, globe);
            let rv = rivers(&l, &terrain);
            let f = falls_of(&rv);
            let mouths = rv.iter().filter(|r| r.mouth).count();
            let flat_both = (0..f.n).filter(|&i| f.above[i] < 0.02 && f.below[i] < 0.02 && f.drop_m[i] >= 4.0).count();
            let steep_cut = |g: f32| (0..f.n).filter(|&i| f.drop_m[i] >= 4.0 && f.grade[i] >= g).count();
            let list: Vec<String> = if std::env::var_os("GLOBE_WATER_LIST").is_some() {
                (0..f.n).map(|i| format!("\n    {} at ({:.2}, {:.2}): {:.1} m over {:.0} m, grade {:.2}, above {:.3}, below {:.3}", if f.sheer[i] { "fall" } else { "rapids" }, f.at[i].0, f.at[i].1, f.drop_m[i], f.len_m[i], f.grade[i], f.above[i], f.below[i])).collect()
            } else {
                Vec::new()
            };
            let sheer = f.sheer.iter().filter(|&&s| s).count();
            // each lake's depth under its level at its deepest node, metres
            let deep: Vec<f32> = (1..=l.lakes.len()).map(|id| (0..l.lake.len()).filter(|&n| l.lake[n] as usize == id).map(|n| l.lakes[id - 1].level - l.height[n]).fold(0.0, f32::max)).collect();
            let list = format!("; lakes {} deep m {}{}", l.lakes.len(), spread(&deep), list.join(""));
            format!(
                "{} {seed}: rivers drawn {} ({mouths} to the sea), white water {} (falls {sheer}, rapids {}; at a mouth {}), drop m least/median/most {}, length m {}, grade {}; 4 m or more {}, of them flat a km either side {flat_both}, grade over 0.2 {}, over 0.33 {}{}",
                if globe { "planet" } else { "island" },
                rv.len(),
                f.n,
                f.n - sheer,
                f.at_mouth,
                spread(&f.drop_m),
                spread(&f.len_m),
                spread(&f.grade.iter().map(|g| g * 100.0).collect::<Vec<_>>()),
                steep_cut(0.0),
                steep_cut(0.2),
                steep_cut(0.33),
                list
            )
        })
        .collect();
    for t in &told {
        println!("{t}");
    }
}

/// The one ground's water on a piece of a globe, or on an island: its triangles whose corners
/// stand at levels more than a metre apart (a sheet of water that leans), how many and where.
///
///     ISOSTATE_GLOBE_CACHE=DIR GLOBE_WATER_SEED=8 cargo test -p isostate-viewer --bin isostate-viewer leaning_water -- --ignored --nocapture
///
/// (GLOBE_WATER_ISLAND=1 for the island of that seed)
#[test]
#[ignore]
fn leaning_water() {
    let seed: u64 = std::env::var("GLOBE_WATER_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(8);
    let globe = std::env::var_os("GLOBE_WATER_ISLAND").is_none();
    let mut p = isostate_core::default_params();
    p.seed = seed;
    // (the land is a piece of a globe as it comes; the other is the tests' frozen island)
    if !globe {
        isostate_core::params::test_island_land(&mut p);
    }
    let world = isostate_core::landcells::generate_land(seed, p.W, p.H, p.n_towns, &p.land);
    let lf = world.landform.as_deref().unwrap();
    let r = super::on_islands::bare_run(
        seed,
        world.W,
        world.H,
        world.terrain.clone(),
        isostate_core::record::elev_bytes(&world),
        isostate_core::record::river_bytes(&world),
        world.down.iter().map(|&d| d as i32).collect(),
        &world.town_sites,
        Some(NewLand::from_core(lf, world.W, world.H)),
    );
    let g = crate::world::build_ground_as(&r, true);
    let o = g.one.as_deref().expect("the one ground");
    let mesh = o.water_mesh();
    let mut lean: Vec<(f32, f32, f32, f32)> = Vec::new();
    for t in mesh.idx.chunks(3) {
        let m = [0, 1, 2].map(|k| metres(mesh.pos[t[k] as usize][1]));
        let (lo, hi) = (m.iter().copied().fold(f32::MAX, f32::min), m.iter().copied().fold(f32::MIN, f32::max));
        if hi - lo > 1.0 {
            let x = (0..3).map(|k| mesh.pos[t[k] as usize][0]).sum::<f32>() / 3.0;
            let z = (0..3).map(|k| mesh.pos[t[k] as usize][2]).sum::<f32>() / 3.0;
            lean.push((x, z, lo, hi));
        }
    }
    println!("{} {seed}: water triangles {}, leaning over a metre {}", if globe { "planet" } else { "island" }, mesh.idx.len() / 3, lean.len());
    // (GLOBE_WATER_AT=x0,z0,x1,z1 keeps those in that box, in cells)
    if let Some(b) = std::env::var("GLOBE_WATER_AT").ok().map(|s| s.split(',').map(|v| v.parse::<f32>().unwrap()).collect::<Vec<_>>()) {
        lean.retain(|l| l.0 >= b[0] && l.1 >= b[1] && l.0 <= b[2] && l.1 <= b[3]);
        println!("  in the box: {}", lean.len());
    }
    lean.sort_by(|a, b| (b.3 - b.2).total_cmp(&(a.3 - a.2)));
    for l in lean.iter().take(40) {
        println!("  at ({:.2}, {:.2}): from {:.1} m to {:.1} m", l.0, l.1, l.2, l.3);
    }
}
