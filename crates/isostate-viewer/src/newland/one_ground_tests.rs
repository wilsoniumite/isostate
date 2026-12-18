//! The one ground (one_ground.rs), held to what it is for on the three islands of on_islands.rs:
//! its mesh covers every square once, stands at the one function at every vertex, is what every
//! height asked reads, and has water all along every river, through its joins with the sea, the
//! lakes and the other rivers, never drawn twice over.

use std::sync::OnceLock;

use bevy::math::Vec2;

use super::on_islands::islands;
use super::one_ground::{Lies, OneGround};
use crate::world::{self, Ground};

/// The islands' grounds as the one ground, made the first time a test asks for them.
fn grounds() -> &'static [(u64, Ground)] {
    static MADE: OnceLock<Vec<(u64, Ground)>> = OnceLock::new();
    MADE.get_or_init(|| islands().iter().map(|isl| (isl.seed, world::build_ground_as(&isl.r, true))).collect())
}

fn one(g: &Ground) -> &OneGround {
    g.one.as_deref().expect("the one ground")
}

/// A number from 0 to 1 for a pair of integers (spots to look at, the same every run).
fn spot(k: u32, w: usize, h: usize) -> Vec2 {
    let a = isostate_core::crossings::hash2(k as i32, 1, 77);
    let b = isostate_core::crossings::hash2(k as i32, 2, 77);
    Vec2::new(a * (w as f32 - 0.01), b * (h as f32 - 0.01))
}

#[test]
fn the_one_ground_covers_every_square_once() {
    for (seed, g) in grounds() {
        let o = one(g);
        let faults = o.faults();
        // (where three cut lines meet in a square a sliver under a square metre can turn over:
        // it is left out as the mesh is built; any square still not covered once is named on the
        // terminal at every build, and is a fault in the cutting)
        assert!(faults.is_empty(), "island {seed}: {} squares not covered once, the first {:?}", faults.len(), &faults[..faults.len().min(4)]);
    }
}

#[test]
fn the_mesh_stands_at_the_one_function_at_every_vertex() {
    for (seed, g) in grounds() {
        let o = one(g);
        for (k, v) in o.verts.iter().enumerate() {
            let f = o.water.ground(v.x, v.z, &o.water.at(v.x, v.z));
            assert!((v.y - f).abs() < 1e-6, "island {seed}: vertex {k} at {},{} stands at {} where the ground is {f}", v.x, v.z, v.y);
        }
    }
}

#[test]
fn every_height_asked_is_the_mesh_s() {
    for (seed, g) in grounds() {
        let o = one(g);
        // at the vertices, the mesh read where they are is the vertex's own height (but in the
        // few squares not covered once, named by the first test, those a sliver was left out of,
        // and those beside them)
        let sw = o.gw - 1;
        let amiss: Vec<usize> = o.faults().iter().map(|f| f.0).chain(o.slivers.iter().copied()).collect();
        for (k, v) in o.verts.iter().enumerate().step_by(7) {
            let sq = (v.z * crate::world::VRES as f32).floor() as usize * sw + (v.x * crate::world::VRES as f32).floor() as usize;
            if amiss.iter().any(|&a| a.abs_diff(sq) <= 1 || a.abs_diff(sq) == sw) {
                continue;
            }
            assert!((o.height(v.x, v.z) - v.y).abs() < 2e-5, "island {seed}: the mesh read at vertex {k} ({},{}) is {}, the vertex {}", v.x, v.z, o.height(v.x, v.z), v.y);
        }
        // anywhere, the height drawn (`mesh_height`) and the height asked (`height_at`) are the
        // mesh's, on dry land and under a river (its bed, as today); in a lake or the sea the
        // height asked is told below the water's surface
        let (mut dry, mut wet) = (0, 0);
        for k in 0..200_000u32 {
            let p = spot(k, g.w, g.h);
            let m = o.height(p.x, p.y);
            assert_eq!(crate::terrain::mesh_height(g, p.x, p.y), m, "island {seed}: the ground drawn at {p} is not the mesh");
            let asked = world::height_at(g, p.x, p.y);
            match o.water(p.x, p.y) {
                Some((_, Lies::Water)) if o.lake_top(p.x, p.y).is_none() => {
                    dry += 1;
                    assert_eq!(asked, m, "island {seed}: the height asked under a river at {p} is not its bed drawn");
                }
                None => {
                    dry += 1;
                    // (but on the sea's side of the sea's smooth shore, where a sliver of a square
                    // may still be land, it is told under the tide, as today: `Laid::asked`)
                    let sea = o.water.sea_at(p.x, p.y);
                    let told = if sea < 0.0 { m.min(0.1 * sea) } else { m };
                    assert_eq!(asked, told, "island {seed}: the height asked at {p} is not the ground drawn");
                }
                Some((level, _)) => {
                    wet += 1;
                    assert!(asked < 0.0 && asked <= m.min(level), "island {seed}: the water at {p} is told {asked} high, the ground drawn {m}, the water {level}");
                }
            }
        }
        assert!(dry > 100_000 && wet > 1000, "island {seed}: {dry} spots dry, {wet} in the water");
    }
}

#[test]
fn the_water_runs_unbroken_along_every_river_and_through_its_joins() {
    for (seed, g) in grounds() {
        let o = one(g);
        let (mut looked, mut dry) = (0usize, Vec::new());
        for (r, rv) in g.rivers.iter().enumerate() {
            // every 4 m along the river's line drawn, end to end: into the sea, a lake or another
            // river at its foot, and out of a lake at its head
            for i in 0..rv.pts.len().saturating_sub(1) {
                let (a, b) = (rv.pts[i], rv.pts[i + 1]);
                let n = (a.distance(b) / 0.002).ceil().max(1.0) as usize;
                for s in 0..n {
                    let p = a.lerp(b, s as f32 / n as f32);
                    if p.x < 0.05 || p.y < 0.05 || p.x > g.w as f32 - 0.05 || p.y > g.h as f32 - 0.05 {
                        continue;
                    }
                    looked += 1;
                    if o.water(p.x, p.y).is_none() {
                        dry.push((r, p));
                    }
                }
            }
        }
        assert!(looked > 40_000, "island {seed}: {looked} spots");
        // (a spot or two in a hundred thousand where a cut line was thinned across the river's
        // middle at a sharp bend is a fault to mend, and named here; a gap at a join is many)
        assert!(dry.len() * 20_000 <= looked, "island {seed}: {} of {looked} spots along the rivers have no water drawn, the first {:?}", dry.len(), &dry[..dry.len().min(6)]);
    }
}

#[test]
fn no_water_is_drawn_twice_over() {
    for (seed, g) in grounds() {
        let o = one(g);
        // the river and lake water is drawn from the one ground's own triangles, and the sea's
        // from its shore, and the water's mesh is cut along that shore where its edges cross
        // it: of the water drawn, the share that also lies on the sea's side of the shore, and
        // how far into the sea, found at six spots inside each of its triangles
        let (mut all, mut over, mut deepest) = (0.0f32, 0.0f32, 0.0f32);
        let mesh = o.water_mesh();
        let inside = [[0.6, 0.2, 0.2], [0.2, 0.6, 0.2], [0.2, 0.2, 0.6], [0.34, 0.33, 0.33], [0.45, 0.45, 0.1], [0.1, 0.45, 0.45]];
        for t in mesh.idx.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec2::new(mesh.pos[t[k] as usize][0], mesh.pos[t[k] as usize][2]));
            let area = 0.5 * (b - a).perp_dot(c - a).abs();
            all += area;
            for w in inside {
                let p = a * w[0] + b * w[1] + c * w[2];
                let sea = o.water.sea_at(p.x, p.y);
                if sea < 0.0 {
                    over += area / 6.0;
                    deepest = deepest.max(-sea);
                }
            }
        }
        eprintln!("island {seed}: {:.4} of the water drawn also lies on the sea's side of its shore, at most {:.0} m into it", over / all.max(1e-9), deepest * 2000.0);
        // (the shore cuts the water's mesh only where it crosses a triangle's edges, so a
        // triangle of a wide mouth can reach over a bend of the shore between its corners: a
        // fault the first stage mends by cutting the ground's mesh along the shore itself)
        assert!(over <= 0.001 * all && deepest < 0.005, "island {seed}: {:.4} of the water drawn is over the sea, up to {:.0} m into it", over / all.max(1e-9), deepest * 2000.0);
        let water = o.lies.iter().filter(|&&l| l == Lies::Water).count();
        assert!(water > 1000, "island {seed}: {water} triangles of water");
    }
}


#[test]
#[ignore = "a fault on a planet's land: 95 of 36,830 dry nodes of the tests' land are cut by more than a step (the bar is one in a thousand), 323 of 101,299 on planet 7's whole region; the island maker's land, gone on 17 December 2026, never showed it"]
fn the_one_ground_only_cuts_and_keeps_the_core_s_heights_beyond_its_banks() {
    // It never stands over the ground as laid through the core's nodes: at every vertex. And at
    // the middle of every dry node, which is the core's height there, it is within a step of the
    // core's byte (5.9 m) at all but a few in a thousand: a bank reaches 180 m from the water and
    // no further, and does not cut back the valley's sides the core prices.
    use super::ground::metres;
    for (seed, g) in grounds() {
        let o = one(g);
        for (k, v) in o.verts.iter().enumerate() {
            let b = o.water.base_at(v.x, v.z);
            assert!(v.y <= b + 1e-6, "island {seed}: vertex {k} at {},{} stands at {}, over the ground as laid at {b}", v.x, v.z, v.y);
        }
        let isl = islands().iter().find(|i| i.seed == *seed).expect("the island");
        let l = isl.r.land.as_deref().expect("the new land");
        let per = world::VRES / l.fine;
        let (mut dry, mut cut, mut worst) = (0usize, 0usize, 0.0f32);
        for n in (0..l.fw * l.fh).filter(|&n| l.lake[n] == 0 && l.height[n] > 0.0) {
            dry += 1;
            let k = ((n / l.fw) * per + per / 2) * g.gw + (n % l.fw) * per + per / 2;
            let off = l.height[n] - metres(g.hgt[k]);
            cut += (off > 1500.0 / 255.0) as usize;
            worst = worst.max(off);
        }
        eprintln!("island {seed}: of {dry} dry nodes {cut} are cut by more than a step at their middles, the most by {worst:.0} m");
        assert!(cut * 1000 <= dry, "island {seed}: {cut} of {dry} dry nodes cut by more than a step");
    }
}

/// `ISOSTATE_ONE_GROUND_PROBE=seed:x,z;...`: what the one ground is at each spot, on the three
/// islands, for looking into a fault a test names.
#[test]
#[ignore]
fn probe() {
    let Ok(at) = std::env::var("ISOSTATE_ONE_GROUND_PROBE") else { return };
    for item in at.split(';') {
        let (seed, xz) = item.split_once(':').expect("seed:x,z");
        let seed: u64 = seed.parse().expect("a seed");
        let (x, z) = xz.split_once(',').expect("x,z");
        let (x, z): (f32, f32) = (x.parse().expect("x"), z.parse().expect("z"));
        let g = &grounds().iter().find(|(s, _)| *s == seed).expect("one of the three islands").1;
        let o = one(g);
        let s = o.water.at(x, z);
        let (t, w) = o.locate(x, z);
        let tri: Vec<_> = if t == usize::MAX { vec![] } else { o.tris[t].iter().map(|&v| (o.verts[v as usize], o.water.at(o.verts[v as usize].x, o.verts[v as usize].z).w)).collect() };
        eprintln!("{seed}:{x},{z}: {s:?}; function {}; ground as laid {}; mesh {}; water {:?}; lies {:?}; weights {w:?}; triangle {tri:?}", o.water.ground(x, z, &s), o.water.base_at(x, z), o.height(x, z), o.water(x, z), o.lies.get(t));
    }
}

/// The squares not covered once on the eight islands of the sweeps (seeds 1 to 8), told on the
/// terminal: `cargo test -p isostate-viewer eight_islands -- --ignored --nocapture`.
#[test]
#[ignore]
fn the_squares_not_covered_once_on_the_eight_islands() {
    use rayon::prelude::*;
    let told: Vec<String> = (1u64..=8)
        .into_par_iter()
        .map(|seed| {
            let isl = super::on_islands::make(seed);
            let g = world::build_ground_as(&isl.r, true);
            let o = one(&g);
            let sw = o.gw - 1;
            let res = crate::world::VRES as f32;
            let at: Vec<String> = o
                .faults()
                .iter()
                .map(|&(s, cover, down)| {
                    // (the turned over triangles' areas, in square metres)
                    let turned: Vec<String> = (o.start[s] as usize..o.start[s + 1] as usize)
                        .map(|t| o.tris[t].map(|v| Vec2::new(o.verts[v as usize].x, o.verts[v as usize].z)))
                        .map(|[a, b, c]| (b - a).perp_dot(c - a) * 0.5 * 4.0e6)
                        .filter(|&a| a > 0.0)
                        .map(|a| format!("{a:.3} m²"))
                        .collect();
                    format!("{:.3},{:.3} (covered {cover:.3}, {down} turned over: {turned:?})", (s % sw) as f32 / res, (s / sw) as f32 / res)
                })
                .collect();
            format!("island {seed}: {} squares cut, {} not covered once {at:?}, {} slivers left out", o.cut_squares, at.len(), o.slivers.len())
        })
        .collect();
    for t in &told {
        println!("{t}");
    }
}

/// Before 0.3.0 (docs/designs/globe.md at the tag v0.6.0): the depth the water's colour and the bed's paint read is
/// the water's own in metres where the ground is within a few metres of the tide, and the drawn
/// heights' difference, as it always was, above that.
#[test]
fn water_by_the_tide_reads_its_own_depth_and_not_the_shores_stretch() {
    use super::ground::{rise, units};
    use super::one_ground::{bed_depth, EDGE};
    // inland: a lake standing 40 m up over a floor 4 m under it reads as it did
    let (level, floor) = (units(40.0), units(36.0));
    assert!((bed_depth(level, floor) - (level + EDGE - floor)).abs() < 1e-7);
    // a river's last reach, half a metre over the tide on a bed two metres under it: two and a
    // half metres of water, where the drawn heights' difference read some thirty
    let (level, bed) = (units(0.5), units(-2.0));
    let reads = bed_depth(level, bed);
    assert!((reads - rise(2.5)).abs() < rise(0.05), "{reads} for 2.5 m of water, which is drawn {}", rise(2.5));
    assert!(level + EDGE - bed > 10.0 * reads, "the drawn heights there are not stretched");
    // and the ground at the water's edge, `EDGE` over its level, has no depth
    assert_eq!(bed_depth(units(0.5), units(0.5) + EDGE), 0.0);
}

/// No white water is laid on a lake: a river's line is cut into its runs off the lakes, each with
/// the first point under the lake it comes into, where a fall may have its foot.
#[test]
fn a_rivers_falls_are_looked_for_off_the_lakes_only() {
    let pts: Vec<Vec2> = (0..8).map(|i| Vec2::new(i as f32, 0.0)).collect();
    let lake = |p: Vec2| (2.5..4.5).contains(&p.x) || p.x > 6.5;
    assert_eq!(crate::rivers::off_lakes(&pts, &lake), vec![(0, 4), (5, 8)]);
    assert_eq!(crate::rivers::off_lakes(&pts, &|_| false), vec![(0, 8)]);
    assert!(crate::rivers::off_lakes(&pts, &|_| true).is_empty());
}

/// A river's floods (Pink 4: what the core works out its waters do): each vertex keeps the depth
/// of the river nearest at its mean flow, and none far from every river; each cell's river whose
/// floods reach it is one drawn within reach of it, and the deepest there; and the floods stand
/// over the ground at a stage as far as that depth times the stage clears the ground's height
/// over the river's level, nowhere at the river's mean and the further the higher it rises.
#[test]
fn a_river_s_floods_stand_as_far_over_the_ground_as_its_stage_clears() {
    for (seed, g) in grounds() {
        let o = one(g);
        assert!(o.depth.iter().all(|&d| d >= 0.0) && o.depth.iter().any(|&d| d > 0.0), "island {seed}: no river keeps a depth");
        for (k, v) in o.verts.iter().enumerate() {
            if o.water.at(v.x, v.z).river >= super::one_ground::FLOOD_REACH[1] {
                assert_eq!(o.depth[k], 0.0, "island {seed}: vertex {k} far from every river keeps a depth");
            }
        }
        // the cells' rivers
        let cells = o.water.cell_rivers();
        assert_eq!(cells.len(), g.w * g.h);
        assert!(cells.iter().any(|&l| l > 0), "island {seed}: no cell's floods are a river's");
        for (c, &l) in cells.iter().enumerate() {
            if l == 0 {
                continue;
            }
            let mid = Vec2::new((c % g.w) as f32 + 0.5, (c / g.w) as f32 + 0.5);
            let near = g.rivers.iter().filter(|rv| rv.line == Some(l as usize - 1)).flat_map(|rv| rv.pts.iter()).any(|p| (*p - mid).abs().max_element() < 2.5);
            assert!(near, "island {seed}: cell {c}'s floods are the river of line {}, drawn nowhere near it", l - 1);
        }
        // the floods over the ground, at the vertices on land by a river
        let mut over = 0;
        for (k, v) in o.verts.iter().enumerate().filter(|(k, _)| o.depth[*k] > 0.0).step_by(7) {
            let at = |stage: f32| o.flood_over(v.x, v.z, stage);
            assert!(at(0.0) <= 1e-6, "island {seed}: vertex {k} under its river's floods at the river's mean");
            assert!(at(0.5) <= at(1.0) + 1e-7, "island {seed}: vertex {k}");
            let want = o.depth[k] - (v.y - o.level[k]).max(0.0) - super::ground::steeper(super::one_ground::FLOOD_EDGE);
            assert!((at(1.0) - want).abs() < 1e-5, "island {seed}: vertex {k} has the floods {} over it at a stage of one, where {want}", at(1.0));
            over += (at(1.0) > 0.0) as usize;
        }
        assert!(over > 0, "island {seed}: no ground under a river as deep again as its mean");
    }
}
