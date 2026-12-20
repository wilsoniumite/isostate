//! Ways on made-up land small enough to say what the right answer is: a road
//! round a lake or over it, and a railway drawn from a rail log written as the
//! simulation writes one (rails.rs), over a valley and under a hill, with no
//! log at all, and at a junction. (Until roads stage 5c, 11 December 2026,
//! this file tested the railway's own way by the ground, newland/passing.rs,
//! which is gone: the simulation lays the railway's course now.)

use bevy::math::Vec2;

use super::on_islands::bare_run;
use super::{Lake, NewLand};
use crate::rails::{self, Kind};
use crate::replay::Replay;
use crate::world::{self, Ground};

const W: usize = 16;
const H: usize = 8;
const FINE: usize = 4;

/// A map of 16 by 8 cells, all land, whose nodes stand `height` metres high
/// (given the node's middle in cells) and lie under one lake where `lake`
/// says so, with track laid along `track` (cells as x, y).
fn made_up(height: impl Fn(Vec2) -> f32, lake: impl Fn(Vec2) -> bool, level: f32, track: &[(usize, usize)]) -> (Replay, Ground, Vec<(f32, f32)>) {
    let (fw, fh) = (W * FINE, H * FINE);
    let at = |n: usize| Vec2::new(((n % fw) as f32 + 0.5) / FINE as f32, ((n / fw) as f32 + 0.5) / FINE as f32);
    let under: Vec<u8> = (0..fw * fh).map(|n| lake(at(n)) as u8).collect();
    let land = NewLand {
        w: W,
        h: H,
        fine: FINE,
        fw,
        fh,
        // (a lake's bed lies 4 m under its water)
        height: (0..fw * fh).map(|n| if under[n] > 0 { level - 4.0 } else { height(at(n)) }).collect(),
        rock: vec![0; fw * fh],
        lake: under,
        wet: vec![0; fw * fh],
        flow: vec![0.0; fw * fh],
        lines: Vec::new(),
        oxbows: Vec::new(),
        lakes: vec![Lake { level, area_km2: 1.0, depth: 4.0, x: 0.0, y: 0.0, outlet: (0.0, 0.0), outflow: 0.0 }],
        drowned: 0.0,
        lake_cell: vec![false; W * H],
        shore: vec![false; W * H],
        estuary: vec![false; W * H],
        middles: Default::default(),
        living: None,
        deposits: Default::default(),
        year: None,
    };
    let mut r = bare_run(1, W, H, vec![1; W * H], vec![0; W * H], vec![0; W * H], vec![-1; W * H], &[], Some(land));
    for &(x, y) in track {
        r.trans[y * W + x] |= 4;
    }
    let g = world::build_ground(&r);
    let cen = crate::network::centres(&r);
    (r, g, cen)
}

/// The cells of a row from x0 to x1.
fn row(y: usize, x0: usize, x1: usize) -> Vec<(usize, usize)> {
    (x0..=x1).map(|x| (x, y)).collect()
}

#[test]
fn a_road_goes_round_a_lake_where_its_cells_have_ground_and_over_it_on_a_causeway_where_not() {
    use crate::network::{causeways, route, OnWater};
    let v = |x: f32, y: f32| Vec2::new(x, y);
    // every point of a way: on dry ground, or on a causeway's length
    let carried = |g: &Ground, way: &crate::network::Way| {
        let runs = causeways(g, way);
        way.pts.windows(2).all(|w| {
            (0..=100).all(|i| {
                let p = w[0].lerp(w[1], i as f32 / 100.0);
                world::height_at(g, p.x, p.y) >= 0.0
                    || runs.iter().any(|&(s, e, _)| {
                        let u = ((p - s).dot(e - s) / s.distance_squared(e).max(1e-12)).clamp(0.0, 1.0);
                        p.distance(s.lerp(e, u)) < 1e-3
                    })
            })
        })
    };
    // a lake in the middle of the cells 5,2 and 6,2, with dry ground north and south of it in them
    let (_, g, _) = made_up(|_| 60.0, |p| (5.3..6.7).contains(&p.x) && (2.25..2.75).contains(&p.y), 58.0, &[]);
    let (a, b) = (v(5.15, 2.5), v(6.85, 2.5));
    let way = route(&g, a, b, true);
    assert_eq!(way.water, OnWater::Round, "{way:?}");
    assert!(way.pts.len() > 2 && way.pts[0] == a && *way.pts.last().unwrap() == b, "{way:?}");
    assert!(causeways(&g, &way).is_empty() && carried(&g, &way), "{way:?}");
    // inside the two cells, and no further than round the lake's end (some 0.6 of a cell)
    assert!(way.pts.iter().all(|p| (5.0..7.0).contains(&p.x) && (2.0..3.0).contains(&p.y)), "{way:?}");
    let len: f32 = way.pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    assert!(len < a.distance(b) + 0.9, "{len} against {}", a.distance(b));
    // a lake across the cells 5 and 6 and the rows beside them: nothing dry to go round by, so a causeway
    let (_, g, _) = made_up(|_| 60.0, |p| (5.3..6.7).contains(&p.x) && (0.5..4.5).contains(&p.y), 58.0, &[]);
    let way = route(&g, a, b, true);
    assert_eq!(way.water, OnWater::Causeway, "{way:?}");
    let runs = causeways(&g, &way);
    assert!(!runs.is_empty() && carried(&g, &way), "{way:?} {runs:?}");
    // its top stands over the lake's water, which is above the sea's
    assert!(runs.iter().all(|r| r.2 > crate::network::CAUSEWAY_TOP + 0.01), "{runs:?}");
    // and on the old island the way is as it always was, straight
    let old_island = world::build_ground(&bare_run(1, W, H, vec![0; W * H], vec![0; W * H], vec![0; W * H], vec![-1; W * H], &[], None));
    assert!(route(&old_island, a, b, true).straight());
}

#[test]
fn a_road_is_carried_over_water_as_far_as_its_years_builders_went_and_ferried_over_more() {
    use crate::network::{causeways, dry_lengths, ferries, ferry_landings, kept_way, water_span, OnWater};
    use crate::newland::CELL_M;
    let v = |x: f32, y: f32| Vec2::new(x, y);
    let water_of = |f: &crate::network::Ferry| f.path.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() * CELL_M;
    // the lengths of history: Westminster's bridge to 1792, the West Boston Bridge from 1793, any from 1878
    assert_eq!((water_span(1750), water_span(1792), water_span(1793), water_span(1877)), (373.0, 373.0, 1062.0, 1062.0));
    assert_eq!(water_span(1878), f32::INFINITY);
    let (a, b) = (v(5.15, 2.5), v(6.85, 2.5));
    // a lake a node wide (500 m) across the way, with no ground to go round by
    let (_, g, _) = made_up(|_| 60.0, |p| (5.8..5.95).contains(&p.x) && (0.5..4.5).contains(&p.y), 58.0, &[]);
    let mut way = kept_way(&g, vec![a, v(6.0, 2.5), b]);
    assert_eq!(way.water, OnWater::Causeway);
    // drawn without a year it is carried over, as every road was
    assert!(!causeways(&g, &way).is_empty() && ferries(&g, &way).is_empty() && dry_lengths(&g, &way).len() == 1);
    // in 1750 nobody had bridged as much: a ferry, the road ending at either shore
    way.span = water_span(1750) / CELL_M;
    let fs = ferries(&g, &way);
    assert!(causeways(&g, &way).is_empty() && fs.len() == 1, "{fs:?}");
    // (a node of lake is some 700 m of water as its smooth shore is drawn)
    assert!((500.0..800.0).contains(&water_of(&fs[0])), "{} m of water", water_of(&fs[0]));
    let dry = dry_lengths(&g, &way);
    assert_eq!(dry.len(), 2, "{dry:?}");
    assert!(dry[0][0] == a && *dry[1].last().unwrap() == b);
    // (each length ends where the ferry's water begins, and none of it stands in the water)
    assert!(dry[0].last().unwrap().distance(fs[0].path[0]) < 1e-6 && dry[1][0].distance(*fs[0].path.last().unwrap()) < 1e-6);
    for p in dry.iter().flat_map(|d| d.windows(2)).flat_map(|w| (1..10).map(move |i| w[0].lerp(w[1], i as f32 / 10.0))) {
        assert!(world::height_at(&g, p.x, p.y) >= 0.0, "the road's ribbon stands in the lake at {p:?}");
    }
    // with a landing on each shore and the boat
    let mut b_ = crate::meshkit::Builder::default();
    ferry_landings(&mut b_, &crate::look::Look::standard(), &g, &way, true);
    assert!(!b_.pos.is_empty());
    // from 1793 it is bridged
    way.span = water_span(1793) / CELL_M;
    assert!(!causeways(&g, &way).is_empty() && ferries(&g, &way).is_empty());
    // a lake of 2.8 km is a ferry's until the long bridges of iron
    let (_, g, _) = made_up(|_| 60.0, |p| (5.3..6.7).contains(&p.x) && (0.5..4.5).contains(&p.y), 58.0, &[]);
    let mut way = kept_way(&g, vec![a, v(6.0, 2.5), b]);
    way.span = water_span(1877) / CELL_M;
    let fs = ferries(&g, &way);
    assert!(causeways(&g, &way).is_empty() && fs.len() == 1 && (2600.0..3300.0).contains(&water_of(&fs[0])), "{fs:?}");
    way.span = water_span(1878) / CELL_M;
    assert!(!causeways(&g, &way).is_empty() && ferries(&g, &way).is_empty());
}

/// The middle of cell `x, y` of the made-up map.
fn middle(x: usize, y: usize) -> Vec2 {
    Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
}

/// A rail log for year 0 of a made-up run, as the simulation writes one
/// (`rail_course`): each cell of `links` given its point at its middle, and
/// each link a straight course from the point of its own cell to its
/// neighbour's, a sample every sixteenth of a cell (125 m), its level at each
/// in metres by `level`.
fn rail_log(r: &mut Replay, links: &[(usize, usize)], level: impl Fn(Vec2) -> f32) {
    use isostate_core::courses::{encode_year, Course, WaysYear, UNIT};
    let q = |p: Vec2| [(p.x * UNIT).round() as u16, (p.y * UNIT).round() as u16];
    let at = |c: usize| middle(c % W, c / W);
    let mut cells: Vec<usize> = links.iter().flat_map(|&(a, b)| [a, b]).collect();
    cells.sort_unstable();
    cells.dedup();
    let places = cells.iter().map(|&c| (c as u32, q(at(c)), 1830i16)).collect();
    let mut told: Vec<(u32, bool, Option<Course>)> = links
        .iter()
        .map(|&(a, b)| {
            let (owner, slot) = isostate_core::traffic::link(W, a.min(b), a.max(b)).expect("neighbours");
            let other = if owner == a { b } else { a };
            let n = (at(owner).distance(at(other)) * 16.0).ceil() as usize;
            let pts: Vec<Vec2> = (0..=n).map(|i| at(owner).lerp(at(other), i as f32 / n as f32)).collect();
            let course = Course { year: 1830, kind: 0, pts: pts.iter().map(|&p| q(p)).collect(), levels: pts.iter().map(|&p| (level(p) * 10.0).round() as i16).collect() };
            ((owner * 4 + slot) as u32, true, Some(course))
        })
        .collect();
    told.sort_by_key(|t| t.0);
    let bytes = encode_year(&WaysYear { places, links: told });
    let ny = r.ny;
    r.traffic.rails.take_year(ny, 0, false, &bytes);
}

/// The links of a row of cells from x0 to x1, as (cell, cell).
fn row_links(y: usize, x0: usize, x1: usize) -> Vec<(usize, usize)> {
    (x0..x1).map(|x| (y * W + x, y * W + x + 1)).collect()
}

/// Roads stage 5c: the line is the simulation's. A plain 100 m up, a valley
/// 80 m deep across it and a hill 150 m high, and a line laid along row 4 by
/// a rail log whose formation keeps level at 100 m. It is drawn through the
/// simulation's points at the simulation's level, as the ground is drawn
/// (`newland::units`), and stands on what the simulation priced it as (the
/// price list's crossovers: a viaduct from about 60 m of bank, a tunnel from
/// about 37 m of cover): on the ground over the plain, on a viaduct over the
/// valley's floor, in a tunnel under the hill's top, and in a cutting where
/// it goes in, which is drawn on the ground with the simulation's level under it.
#[test]
fn a_line_is_drawn_on_the_simulations_formation_and_stands_on_what_it_was_priced_as() {
    let bump = |x: f32, at: f32| (1.0 - ((x - at).abs() / 0.45).min(1.0)).powi(2) * (3.0 - 2.0 * (1.0 - ((x - at).abs() / 0.45).min(1.0)));
    let land = move |p: Vec2| 100.0 - 80.0 * bump(p.x, 5.5) + 150.0 * bump(p.x, 8.5);
    let (mut r, g, cen) = made_up(land, |_| false, 0.0, &row(4, 2, 12));
    rail_log(&mut r, &row_links(4, 2, 12), |_| 100.0);
    assert!(rails::logged(&r));
    let ry = rails::year(&r, &g, &cen, 0);
    assert_eq!(ry.lines.len(), 1);
    let line = &ry.lines[0];
    let n = line.pts.len();
    // through every cell's point, a stop at each, every 40 m or closer
    assert_eq!(ry.stops.len(), 11);
    for x in 2..=12 {
        let stop = ry.stops[&(4 * W + x)];
        assert!(stop.at.distance(middle(x, 4)) < 0.01, "cell {x} is passed at {}", stop.at);
    }
    assert!(line.pts.windows(2).all(|w| Vec2::new(w[0].x - w[1].x, w[0].z - w[1].z).length() < 0.021));
    // at the simulation's level, drawn as the ground is: on the plain on the ground
    let level = super::ground::units(100.0);
    for q in 0..n {
        let p = line.pts[q];
        let what = format!("point {q} at {:.3}: {:?}, drawn at {:.4} over ground at {:.4}", p.x, line.kind[q], p.y, line.ground[q]);
        if !(4.8..9.2).contains(&p.x) {
            assert!(line.kind[q] == Kind::Grade && (p.y - level).abs() < 0.002, "{what}");
        }
        if line.kind[q] != Kind::Tunnel {
            assert!((p.y - line.lifted[q] - level).abs() < 1e-3, "{what}: the simulation's level is not under it");
        }
        // over the valley's floor on arches, under the hill's top in a tunnel
        if (5.4..5.6).contains(&p.x) {
            assert_eq!(line.kind[q], Kind::Viaduct, "{what}");
        }
        if (8.4..8.6).contains(&p.x) {
            assert_eq!(line.kind[q], Kind::Tunnel, "{what}");
        }
        // structures only where the simulation priced them
        if line.kind[q] == Kind::Viaduct {
            assert!((5.0..6.0).contains(&p.x), "{what}");
        }
        if line.kind[q] == Kind::Tunnel {
            assert!((8.0..9.0).contains(&p.x), "{what}");
        }
        // a cutting on the ground
        if line.kind[q] == Kind::Cutting {
            assert!((8.0..9.0).contains(&p.x) && line.lifted[q] > 0.0 && (p.y - line.ground[q]).abs() < 1e-3, "{what}");
        }
    }
    // a cutting each side of the tunnel, and one tunnel, one viaduct
    let runs = |k: Kind| rails::runs_of(n, |q| line.kind[q] == k).len();
    assert_eq!((runs(Kind::Viaduct), runs(Kind::Tunnel), runs(Kind::Cutting)), (1, 1, 2));
    let c = rails::check(&ry, &g);
    assert!(c.step.0 < 1e-4 && c.meet.0 < 1e-4 && c.steepest_core.0 < 1e-4, "{c:?}");
    // the trains on the track where it can be seen, and inside the hill under the tunnel
    assert!(c.train_off.0 < 0.01, "{c:?}");
    // and its works are built
    assert!(!rails::structures(&ry, &g, &crate::look::Look::standard()).pos.is_empty());
}

/// A record that keeps no rail log (made before roads stage 5c): each line
/// straight between its cells' places, on the ground, with no structure.
#[test]
fn a_record_with_no_rail_log_draws_its_lines_straight_on_the_ground() {
    let land = |p: Vec2| 101.0 + 150.0 * (1.0 - ((p.x - 8.5).abs() / 0.45).min(1.0));
    let (r, g, cen) = made_up(land, |_| false, 0.0, &row(4, 2, 12));
    assert!(!rails::logged(&r));
    let ry = rails::year(&r, &g, &cen, 0);
    assert_eq!(ry.lines.len(), 1);
    let line = &ry.lines[0];
    assert!(line.kind.iter().all(|&k| k == Kind::Grade), "a structure where no level is kept");
    assert!(line.pts.iter().zip(&line.ground).all(|(p, &gd)| (p.y - gd).abs() < 1e-6), "off the ground");
    // straight from each cell's place to the next
    for x in 2..12 {
        let (a, b) = (ry.stops[&(4 * W + x)].at, ry.stops[&(4 * W + x + 1)].at);
        let between = line.pts.iter().map(|p| Vec2::new(p.x, p.z)).filter(|p| p.x > a.x + 1e-3 && p.x < b.x - 1e-3);
        for p in between {
            let u = ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0);
            assert!(p.distance(a.lerp(b, u)) < 1e-4, "{p} is off the straight way from {a} to {b}");
        }
    }
}

/// Lexi 76: a train goes on at a junction. Three lines meet where a branch leaves the row: the
/// trains' lines each end there, and each end there meets the other two.
#[test]
fn the_lines_at_a_junction_meet_for_the_trains() {
    let mut track = row(4, 1, 14);
    track.extend((0..4).map(|y| (7, y)));
    let (mut r, g, cen) = made_up(|p| 2.0 + 0.3 * p.x, |_| false, 0.0, &track);
    let mut links = row_links(4, 1, 14);
    links.extend((0..4).map(|y| (y * W + 7, (y + 1) * W + 7)));
    rail_log(&mut r, &links, |p| 2.0 + 0.3 * p.x);
    let ry = rails::year(&r, &g, &cen, 0);
    let paths = crate::trains::rail_paths_of(&ry);
    let joins = crate::trains::joins(&paths);
    let ends: Vec<_> = (0..paths.len()).flat_map(|p| [0, 1].map(move |e| (p, e))).collect();
    let met: Vec<_> = ends.iter().filter(|&&(p, e)| !joins[p][e].is_empty()).collect();
    for (p, path) in paths.iter().enumerate() {
        eprintln!("line {p}: from {:.2},{:.2} to {:.2},{:.2}, {:.1} long; meets {:?} at its start and {:?} at its end", path.pts[0].x, path.pts[0].z, path.pts[path.pts.len() - 1].x, path.pts[path.pts.len() - 1].z, path.len, joins[p][0], joins[p][1]);
    }
    assert_eq!(paths.len(), 3, "the row and the branch make three lines");
    assert_eq!(met.len(), 3, "one end of each line is at the junction");
    assert!(met.iter().all(|&&(p, e)| joins[p][e].len() == 2), "each end at the junction meets the other two");
}
