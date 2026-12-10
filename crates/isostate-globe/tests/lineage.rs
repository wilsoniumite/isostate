//! The realms of the living things, worked out from the planet's history
//! (`lineage`): each land cell today in one realm and one region of it, the
//! land of `REALM_MYR` ago one realm, and the planet itself not changed.

use isostate_globe::lineage::{NONE, REALM_MYR, REGION_MYR, Realms, SAMPLES};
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
fn the_realms_are_the_land_as_it_lay_long_ago() {
    let s = small();
    let p = make(3, &s);
    let e = s.eras;
    let r = Realms::of(&p, REALM_MYR, REGION_MYR);
    let k0 = e - 1 - (REALM_MYR / s.era_myr).round() as usize;
    assert!(!r.realms.is_empty());
    for c in 0..p.grid.cells() {
        let land = p.height_m[c] > 0.0;
        assert_eq!(r.realm[c] != NONE, land, "cell {c}: a realm where there is land, none where there is sea");
        assert_eq!(r.region[c] != NONE, land);
        if land {
            assert_eq!(r.regions[r.region[c] as usize].realm, r.realm[c], "cell {c}: its region is of its realm");
        }
    }
    // two cells on one piece of land then are of one realm, and on two of two
    let mut of_piece = std::collections::BTreeMap::new();
    for c in 0..p.grid.cells() {
        let m = p.mass[c * e + k0];
        if r.realm[c] != NONE && m != NONE {
            assert_eq!(*of_piece.entry(m).or_insert(r.realm[c]), r.realm[c], "piece {m} of two realms");
        }
    }
    // the largest first, each realm with land at its era, and no two of the
    // realms' era joined then
    for w in r.realms.windows(2) {
        assert!(w[0].area_km2 >= w[1].area_km2);
    }
    let total: f64 = r.realms.iter().map(|x| x.area_km2).sum();
    let land: f64 = (0..p.grid.cells()).filter(|&c| p.height_m[c] > 0.0).map(|c| p.grid.area_km2(c)).sum();
    assert!((total - land).abs() < 1e-6 * land, "the realms hold all the land: {total} against {land}");
    let total: f64 = r.regions.iter().map(|g| g.area_km2).sum();
    assert!((total - land).abs() < 1e-6 * land, "the regions hold all the land: {total} against {land}");
    // each region's climates, as many as it keeps, of its own latitudes and the planet's warmth and rain
    for (i, g) in r.regions.iter().enumerate() {
        let cells = r.region.iter().filter(|&&x| x == i as u32).count();
        assert_eq!(g.samples.len(), SAMPLES.min(cells), "region {i}");
        for s in &g.samples {
            assert!(s.temp_c.iter().all(|t| (-70.0..50.0).contains(t)) && s.rain_mm.iter().all(|&x| (0.0..3000.0).contains(&x)), "region {i}: {s:?}");
            let near = (0..p.grid.cells()).any(|c| r.region[c] == i as u32 && (p.grid.centre(c)[2].asin().to_degrees() as f32 - s.lat_deg).abs() < 1e-3);
            assert!(near, "region {i}: a climate at {}° on none of its land", s.lat_deg);
        }
    }
    for a in 0..r.realms.len() {
        assert!(r.realms[a].era.is_none_or(|k| k == k0 && r.joined_at(a, a, k)), "realm {a} has land at its own era, the realms'");
        for b in 0..r.realms.len() {
            assert_eq!(r.joined[a * r.realms.len() + b], r.joined[b * r.realms.len() + a], "realms {a} and {b}");
            if a != b {
                assert!(!r.joined_at(a, b, k0) || r.realms[a].era.is_none() || r.realms[b].era.is_none(), "realms {a} and {b} joined at the realms' era");
            }
        }
    }
}

#[test]
fn the_realms_are_the_same_whatever_the_threads() {
    let s = small();
    let in_threads = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let p = make(7, &s);
            (p.mass.clone(), Realms::of(&p, REALM_MYR, REGION_MYR))
        })
    };
    assert_eq!(in_threads(1), in_threads(6));
}
