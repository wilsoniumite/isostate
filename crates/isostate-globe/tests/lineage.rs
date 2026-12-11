//! The living things' history on a planet (`lineage`): its land today on a
//! coarse grid with which land each cell lay with in each era, its climate and
//! the ways from it; and lineages spread over it, each from where it began,
//! keeping off the like of them that came later.

use isostate_globe::grid::{Grid, angle};
use isostate_globe::lineage::{BAND, Beyond, CHANCE_RAD, History, Lineage, NONE, PASS, REACH_RAD, Sample, WIDE_SEA_RAD, alike, origins, spread};
use isostate_globe::plates::JOINED_M;
use isostate_globe::{Settings, make};

fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, ..Settings::default() }
}

#[test]
fn each_era_s_land_is_numbered_by_its_pieces() {
    let s = small();
    let p = make(3, &s);
    let e = s.eras;
    assert_eq!(p.mass.len(), p.grid.cells() * e);
    // today: every cell over the sea's lowest is on a piece, every other is not,
    // and two cells that share a side over it share a piece
    for c in 0..p.grid.cells() {
        let m = p.mass[c * e + e - 1];
        assert_eq!(m != NONE, p.height_m[c] > -JOINED_M, "cell {c} at {} m", p.height_m[c]);
        for &d in p.grid.neighbours(c).sides() {
            let n = p.mass[d as usize * e + e - 1];
            if m != NONE && n != NONE {
                assert_eq!(m, n, "cells {c} and {d} side by side on two pieces");
            }
        }
    }
    // the past: some land in every era
    for k in 0..e {
        assert!((0..p.grid.cells()).any(|c| p.mass[c * e + k] != NONE), "no land at era {k}");
    }
}

#[test]
fn the_history_is_the_land_today_with_its_past_and_its_ways() {
    let s = small();
    let p = make(3, &s);
    let h = History::of(&p);
    let (e, nodes) = (s.eras, h.nodes());
    assert_eq!((h.n, h.eras, h.era_myr), (48, e, s.era_myr), "the planet's own grid where it is coarser than the history's");
    assert!(nodes > 100, "{nodes} nodes");
    assert_eq!([h.area_km2.len(), h.climate.len(), h.way_at.len() - 1, h.piece.len() / e], [nodes; 4]);
    // a node of each cell of the grid half land or more, and of no other
    let g = h.grid();
    let node_of = h.node_of_cell();
    let mut land = vec![0.0f64; g.cells()];
    let mut all = vec![0.0f64; g.cells()];
    for c in 0..p.grid.cells() {
        let q = g.cell_of(p.grid.centre(c));
        all[q] += p.grid.area_km2(c);
        if p.height_m[c] > 0.0 {
            land[q] += p.grid.area_km2(c);
        }
    }
    for q in 0..g.cells() {
        assert_eq!(node_of[q] != NONE, land[q] > 0.0 && land[q] >= 0.5 * all[q], "cell {q}: {} of {} km² land", land[q], all[q]);
    }
    let land_km2: f64 = (0..p.grid.cells()).filter(|&c| p.height_m[c] > 0.0).map(|c| p.grid.area_km2(c)).sum();
    let nodes_km2: f64 = h.area_km2.iter().map(|&a| a as f64).sum();
    assert!((nodes_km2 / land_km2 - 1.0).abs() < 0.15, "the nodes hold {nodes_km2:.0} km² of the {land_km2:.0} km² of land");
    for a in 0..nodes {
        assert_ne!(h.piece[a * e + e - 1], NONE, "node {a}: land today on a piece of today's");
        let c = &h.climate[a];
        assert!(c.temp_c.iter().all(|t| (-70.0..50.0).contains(t)) && c.rain_mm.iter().all(|&x| (0.0..3000.0).contains(&x)), "node {a}: {c:?}");
        let lat = g.centre(h.cell[a] as usize)[2].asin().to_degrees() as f32;
        assert!((c.lat_deg - lat).abs() < 1e-3, "node {a}: its climate at its own latitude");
    }
    // over land to the cells beside and corner to corner, both ways; over the
    // sea to another land, no wider than the widest crossing, and none of it
    // over the sea where the low sea joins the two
    let step = std::f64::consts::FRAC_PI_2 / h.n as f64;
    let mut over_sea = 0;
    for a in 0..nodes {
        let beside: Vec<usize> = g.neighbours(h.cell[a] as usize).all().iter().map(|&d| node_of[d as usize]).filter(|&b| b != NONE).map(|b| b as usize).collect();
        for (b, len, sea) in h.ways(a) {
            let true_len = angle(g.centre(h.cell[a] as usize), g.centre(h.cell[b] as usize)) as f32;
            assert!((len - true_len).abs() < 1e-5 && len > 0.0, "way {a} to {b}: {len} long, {true_len} apart");
            if beside.contains(&b) {
                assert_eq!(sea, 0.0);
                assert!(h.ways(b).any(|(x, _, _)| x == a), "way {a} to {b} and not back");
                assert!(len as f64 <= 1.6 * step);
            } else {
                assert!(len as f64 <= WIDE_SEA_RAD + 1e-6, "way {a} to {b} over {len} of sea");
                let joined = h.piece[a * e + e - 1] == h.piece[b * e + e - 1];
                assert_eq!(sea == 0.0, joined, "way {a} to {b}: over the sea unless the low sea joins them");
                over_sea += 1;
            }
        }
        for b in beside {
            assert!(h.ways(a).any(|(x, _, _)| x == b), "nodes {a} and {b} side by side and no way");
        }
    }
    assert!(over_sea > 0, "no way over the sea on the planet");
    let _ = JOINED_M;
}

/// A history of nodes in a row, `len` apart, today's land cut where `cut`
/// says by a sea of `sea` radians; one piece of land in the first era, and
/// two today where it is cut.
fn row(nodes: usize, len: f32, cut: Option<(usize, f32)>) -> History {
    let mut h = History { n: 0, radius_km: 350.0, eras: 2, era_myr: 50.0, cell: (0..nodes as u32).collect(), area_km2: vec![1.0; nodes], climate: vec![Sample { lat_deg: 0.0, temp_c: [20.0; 12], rain_mm: [100.0; 12] }; nodes], piece: Vec::new(), way_at: vec![0], way_to: Vec::new(), way_rad: Vec::new(), way_sea: Vec::new() };
    for a in 0..nodes {
        let today = if cut.is_some_and(|(c, _)| a > c) { 2 } else { 1 };
        h.piece.extend([0, today]);
        for b in [a.wrapping_sub(1), a + 1] {
            if b < nodes {
                let sea = match cut {
                    Some((c, s)) if a.min(b) == c => s,
                    _ => 0.0,
                };
                h.way_to.push(b as u32);
                h.way_rad.push(len.max(sea));
                h.way_sea.push(sea);
            }
        }
        h.way_at.push(h.way_to.len() as u32);
    }
    h
}

fn lineage(age_myr: f64, role: u32, sea_rad: f32) -> Lineage {
    Lineage { age_myr, role, sea_rad, chance_rad: CHANCE_RAD as f32, key: 0 }
}

#[test]
fn a_lineage_spreads_over_its_piece_of_land_in_the_past_and_today_as_far_as_it_crosses() {
    let h = row(6, 0.05, Some((2, 0.2)));
    // one began in the first era, when the land was one; two today on the
    // near side, one that crosses no sea and one that crosses a wide one, and
    // another of the first's role on the far side; each of a role of its own
    // but the two, and all suited by every node
    let ls = [lineage(50.0, 0, 0.0), lineage(0.0, 1, 0.0), lineage(0.0, 2, 0.3), lineage(0.0, 1, 0.0)];
    let fit = vec![1.0f32; ls.len() * 6];
    let w = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(0), Some(0), Some(5)]));
    let at = |a: usize, l: usize| w[a * ls.len() + l];
    for a in 0..6 {
        assert_eq!(at(a, 0), 1.0, "node {a}: the old lineage over all the land that was one");
        assert_eq!(at(a, 1), if a <= 2 { 1.0 } else { 0.0 }, "node {a}: the young one on its own side of the sea");
        assert_eq!(at(a, 2), 1.0, "node {a}: the young one that crosses the sea on both sides");
        assert_eq!(at(a, 3), if a > 2 { 1.0 } else { 0.0 }, "node {a}: the other young one on its own side");
    }
    // land a role suits that none of it came to, over a sea wider than any of
    // it crosses, is found in time by the best placed of it that suits it
    let ls = [lineage(0.0, 1, 0.0), lineage(0.0, 1, 0.0)];
    let mut fit = vec![1.0f32; 12];
    fit[6..].fill(PASS);
    let w = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(0)]));
    assert_eq!(w, [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0]);
    // but not from further off than it is carried, nor by a beast
    let w = spread(&row(6, 0.05, Some((2, CHANCE_RAD as f32 + 0.05))), &ls, &fit, 7, Some(&[Some(0), Some(0)]));
    assert_eq!(w, [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let beasts = ls.map(|l| Lineage { chance_rad: 0.0, ..l });
    let w = spread(&h, &beasts, &fit, 7, Some(&[Some(0), Some(0)]));
    assert_eq!(w, [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    // today it goes no further than the land that suits it: a node it does
    // not suit is a wall to it, as a desert or a range too cold is, and
    // another of its role has the land beyond
    let mut fit = vec![1.0f32; 12];
    fit[1] = PASS - 0.01;
    fit[7] = PASS - 0.01;
    let ls = [lineage(0.0, 0, 0.0), lineage(0.0, 0, 0.0)];
    let w = spread(&row(6, 0.05, None), &ls, &fit, 7, Some(&[Some(0), Some(5)]));
    assert_eq!(w, [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
    // with none of its role beyond, it finds that land in time, over the wall
    let w = spread(&row(6, 0.05, None), &ls[..1], &fit[..6], 7, Some(&[Some(0)]));
    assert_eq!(w, [1.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
}

#[test]
fn in_the_past_a_lineage_walks_the_land_of_its_piece_that_suits_it_and_comes_to_its_drifted_parts() {
    // a row of land, one piece in the first era as today; an old lineage at
    // its one end, a node it does not suit, and another of its role today
    // beyond it, suited by that side alone: in the past as today, a wall
    let mut fit = vec![1.0f32; 12];
    fit[1] = PASS - 0.01;
    fit[6..].copy_from_slice(&[0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
    let old = [lineage(50.0, 0, 0.0), lineage(0.0, 0, 0.0)];
    let begin = [Some(0), Some(2)];
    assert_eq!(spread(&row(6, 0.05, None), &old, &fit, 7, Some(&begin)), [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
    // the same piece drifted apart since, the sea between its halves wider
    // than any way: no way left to say what lay between, so it comes to the
    // other half wherever it suits it, but not past the wall on its own
    let h = row(6, 0.05, Some((2, 0.2)));
    let mut g = History { way_at: vec![0], way_to: Vec::new(), way_rad: Vec::new(), way_sea: Vec::new(), ..h.clone() };
    for a in 0..6 {
        for (b, len, sea) in h.ways(a).filter(|&(b, _, _)| (a.min(b), a.max(b)) != (2, 3)) {
            g.way_to.push(b as u32);
            g.way_rad.push(len);
            g.way_sea.push(sea);
        }
        g.way_at.push(g.way_to.len() as u32);
    }
    let part = g.parts(0);
    assert!(part[..3].iter().all(|&p| p == part[0]) && part[3..].iter().all(|&p| p == part[5]) && part[0] != part[5], "{part:?}");
    assert_eq!(spread(&g, &old, &fit, 7, Some(&begin)), [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0]);
}

#[test]
fn two_of_one_role_that_meet_share_a_band_and_hold_each_its_own_side() {
    // a row of land in two pieces in the first era, one today, the two of one
    // role begun on either piece then, both suited by it all
    let n = 41;
    let mid = n / 2;
    let mut h = row(n, 0.01, None);
    for a in mid + 1..n {
        h.piece[a * 2] = 1;
    }
    let ls = [lineage(50.0, 0, 0.0), lineage(50.0, 0, 0.0)];
    let fit = vec![1.0f32; 2 * n];
    let w = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(n - 1)]));
    let at = |a: usize, l: usize| w[a * 2 + l];
    // each holds its own piece whole, the other fading into it over a band
    // from where they meet, and gone past it: REACH_RAD times the log of
    // 1 / (1 - BAND)
    let band = (REACH_RAD * (1.0 / (1.0 - BAND)).ln() / 0.01).floor() as usize;
    assert!(band >= 2, "a band of {band} nodes");
    for a in 0..n {
        let (own, other, off) = if a <= mid { (0, 1, mid + 1 - a) } else { (1, 0, a - mid) };
        assert_eq!(at(a, own), 1.0, "node {a}");
        if off <= band {
            assert!(at(a, other) > 0.0 && at(a, other) < 1.0, "node {a}, {off} into the other's: {}", at(a, other));
        } else {
            assert_eq!(at(a, other), 0.0, "node {a}, {off} into the other's");
        }
    }
    // of two roles, both live everywhere they reach
    let ls = [lineage(50.0, 0, 0.0), lineage(50.0, 1, 0.0)];
    let w = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(n - 1)]));
    assert!(w.iter().all(|&x| x == 1.0));
    // two that come to the land at the same time, today, share it
    let ls = [lineage(0.0, 0, 0.0), lineage(0.0, 0, 0.0)];
    let w = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(n - 1)]));
    assert!(w.iter().all(|&x| x == 1.0));
    // a newcomer is kept off by how well the holder is placed, as far as the
    // holder's climates are its own: a holder the land suits only half as well
    // (PASS) as it suits the newcomer, all over, is placed at half and has half
    // the newcomer's climates, so the newcomer gets in as far as REACH_RAD times
    // the log of 1 / ((1 - BAND) PASS PASS); the holder stays whole
    let mut fit = vec![1.0f32; 2 * n];
    fit[..n].fill(PASS);
    let ls = [lineage(50.0, 0, 0.0), lineage(0.0, 0, 0.0)];
    let w = spread(&row(n, 0.01, None), &ls, &fit, 7, Some(&[Some(0), Some(n - 1)]));
    let reach = (REACH_RAD * (1.0 / ((1.0 - BAND) * PASS * PASS)).ln() / 0.01).floor() as usize;
    for a in 0..n {
        assert_eq!(w[a * 2], 1.0, "node {a}: the holder whole");
        let off = n - 1 - a;
        assert_eq!(w[a * 2 + 1] > 0.0, off <= reach, "node {a}, {off} from the newcomer's start: {}", w[a * 2 + 1]);
    }
    assert!(reach > 2 * band && reach < n - 1, "{reach} of {n}");
}

/// Land of a node's whose own climate is not the node's (`Beyond`): what its
/// climate suits of what lives at the node, and of what the node's climate kept
/// off, what lives next to it, against what holds the land as the spread
/// weighs a newcomer; of a role none of which is left, what the seeds carry.
#[test]
fn land_whose_climate_is_not_its_node_s_has_what_its_own_suits_from_the_node_and_next_to_it() {
    // a row of six nodes: a dry forest's lineage over the first three, which
    // its climate suits, a wet forest's of the same role over the last three,
    // and one of another role over all
    let h = row(6, 0.05, None);
    let ls = [lineage(0.0, 0, 0.0), lineage(0.0, 0, 0.0), lineage(0.0, 1, 0.0)];
    let fit = [[1.0f32, 1.0, 1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, 1.0, 1.0], [1.0; 6]].concat();
    let out = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(5), Some(0)]));
    assert_eq!(out, [1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0]);
    let beyond = Beyond::of(&h, &ls, &fit, &out);
    // land whose climate is its node's has the node's
    for a in 0..6 {
        let own: Vec<f32> = (0..3).map(|l| fit[l * 6 + a]).collect();
        assert_eq!(beyond.at(a, &own), out[a * 3..a * 3 + 3], "node {a}");
    }
    // land of the dry forest's whose climate is the wet's: the wet one comes to
    // it from the node next to it, and nothing of its role holds it
    let wet = [0.0, 1.0, 1.0];
    assert_eq!(beyond.at(2, &wet), [0.0, 1.0, 1.0]);
    // two nodes off, its seeds carry it; a beast's are none
    assert_eq!(beyond.at(1, &wet), [0.0, 1.0, 1.0]);
    let beasts = ls.map(|l| Lineage { chance_rad: 0.0, ..l });
    assert_eq!(Beyond::of(&h, &beasts, &fit, &out).at(1, &wet), [0.0, 0.0, 1.0]);
    // nor over a sea it does not cross
    let cut = row(6, 0.05, Some((2, 0.2)));
    let out = spread(&cut, &beasts, &fit, 7, Some(&[Some(0), Some(5), Some(0)]));
    assert_eq!(Beyond::of(&cut, &beasts, &fit, &out).at(2, &wet), [0.0, 0.0, 1.0]);
    // an old lineage that holds all the land and a newcomer whose climates are
    // all its, kept off by it over a band, and walled off at the fourth node by
    // its climate: land of the fourth's that suits the newcomer has it as the
    // spread would have, one way on; and whole, where the holder is not suited
    let ls = [lineage(50.0, 0, 0.0), lineage(0.0, 0, 0.0)];
    let fit = [[1.0f32; 6], [0.0, 0.0, 0.0, 0.4, 1.0, 1.0]].concat();
    let out = spread(&h, &ls, &fit, 7, Some(&[Some(0), Some(5)]));
    let one_way = ((-0.05 / REACH_RAD).exp() - (1.0 - BAND)) / BAND;
    assert_eq!(out[6..], [1.0, 0.0, 1.0, one_way, 1.0, 1.0]);
    let beyond = Beyond::of(&h, &ls, &fit, &out);
    assert_eq!(beyond.at(3, &[1.0, 1.0]), [1.0, one_way]);
    assert_eq!(beyond.at(3, &[0.0, 1.0]), [0.0, 1.0]);
    // and no further than one way from where it lives
    assert_eq!(beyond.at(2, &[1.0, 1.0]), [1.0, 0.0]);
}

/// How far two lineages' climates are each other's: of a wide one's, a narrow
/// one is part; of the narrow one's, the wide one all; of another role's,
/// nothing is counted.
#[test]
fn a_lineage_s_climates_are_another_s_as_far_as_they_suit_the_same_land() {
    let ls = [lineage(0.0, 0, 0.0), lineage(0.0, 0, 0.0), lineage(0.0, 1, 0.0)];
    let fit = [[1.0f32, 1.0, 1.0, 1.0], [1.0, 0.0, 0.0, 0.0], [1.0; 4]].concat();
    let like = alike(&ls, &fit, 4);
    assert_eq!(like, [1.0, 0.25, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn a_lineage_begins_where_it_is_suited_on_the_land_of_its_era_by_the_seed() {
    let s = small();
    let p = make(3, &s);
    let h = History::of(&p);
    let nodes = h.nodes();
    // suited only by the warm half of the land
    let warm: Vec<f32> = h.climate.iter().map(|c| if c.temp_c.iter().sum::<f32>() / 12.0 > 15.0 { 1.0 } else { 0.0 }).collect();
    let ls: Vec<Lineage> = (0..20).map(|k| Lineage { key: k as u64 * 0x9e37_79b9, ..lineage([0.0, 100.0, 200.0][k % 3], 0, 0.0) }).collect();
    let fit: Vec<f32> = ls.iter().flat_map(|_| warm.clone()).collect();
    let o = origins(&h, &ls, &fit, 3);
    assert_eq!(o, origins(&h, &ls, &fit, 3), "the same planet, the same beginnings");
    let mut seen = std::collections::BTreeSet::new();
    for (l, &a) in o.iter().enumerate() {
        let a = a.expect("the warm land suits it");
        assert!(warm[a] >= PASS, "lineage {l} began where it is not suited");
        assert_ne!(h.piece[a * h.eras + h.era_of(ls[l].age_myr)], NONE, "lineage {l} began on land under the sea in its era");
        seen.insert(a);
    }
    assert!(seen.len() >= 10, "twenty lineages began on {} nodes: their keys draw apart", seen.len());
    // none where no land suits it, and nowhere to spread
    let none = [Lineage { key: 1, ..lineage(0.0, 0, 0.0) }];
    assert_eq!(origins(&h, &none, &vec![0.0; nodes], 3), [None]);
    assert!(spread(&h, &none, &vec![0.0; nodes], 3, None).iter().all(|&x| x == 0.0));
    let _ = Grid::new(1, 1.0);
}

#[test]
fn the_history_is_the_same_whatever_the_threads() {
    let s = small();
    let in_threads = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let p = make(7, &s);
            (p.mass.clone(), History::of(&p))
        })
    };
    assert_eq!(in_threads(1), in_threads(6));
}
