//! Stage 2s: the sparse simplex against stage 1's dense one on random programmes of the menu's
//! shape, and (in later tests) the crust's and the sites' invariants.

use isostate_matter::lp::{self, Problem, Status};
use isostate_matter::sites_lp;

/// A small generator of numbers, so that the test needs no crate.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// A random menu: goods, rows that each take a few goods and give one or two (joint products), a
/// few rows from nature with a site, a demand for a few goods.
fn random_problem(seed: u64, ng: usize, nr: usize, ns: usize) -> Problem {
    let mut r = Rng(seed);
    let mut cols = Vec::new();
    let mut site_cols = Vec::new();
    let mut cost = Vec::new();
    for j in 0..nr {
        let mut c: Vec<(usize, f64)> = Vec::new();
        let out = if j < ng { j } else { (r.next() * ng as f64) as usize };
        c.push((out, 1.0));
        if r.next() < 0.3 {
            let o2 = (r.next() * ng as f64) as usize;
            if o2 != out {
                c.push((o2, 0.2 + r.next()));
            }
        }
        let mut sc = Vec::new();
        if j < ng || r.next() < 0.2 {
            // from nature: a site
            let s = (r.next() * ns as f64) as usize;
            sc.push((s, 0.5 + r.next()));
        } else {
            for _ in 0..(1 + (r.next() * 3.0) as usize) {
                let g = (r.next() * ng as f64) as usize;
                if !c.iter().any(|x| x.0 == g) {
                    c.push((g, -(0.1 + r.next() * 0.8)));
                }
            }
        }
        c.sort_by_key(|x| x.0);
        cols.push(c);
        site_cols.push(sc);
        cost.push(0.1 + r.next() * 3.0);
    }
    let demand: Vec<f64> = (0..ng).map(|_| if r.next() < 0.15 { 1.0 + r.next() * 5.0 } else { 0.0 }).collect();
    let cap: Vec<f64> = (0..ns).map(|_| 50.0 + r.next() * 500.0).collect();
    Problem { cols, site_cols, cost, demand, cap }
}

#[test]
fn the_sparse_simplex_agrees_with_the_dense_one() {
    let mut met = 0;
    for seed in 1..=20u64 {
        let p = random_problem(seed, 300, 900, 30);
        let a = lp::solve(&p);
        let (b, rep) = sites_lp::solve(&p);
        assert_eq!(a.status == Status::Optimal, b.status == Status::Optimal, "seed {seed}: dense {:?}, sparse {:?}", a.status, b.status);
        if a.status != Status::Optimal {
            continue;
        }
        met += 1;
        let rel = (b.objective / a.objective - 1.0).abs();
        assert!(rel < 1e-7, "seed {seed}: dense {} sparse {} ({rel:e}); {rep:?}", a.objective, b.objective);
        assert!(rep.short < 1e-6, "seed {seed}: short {}", rep.short);
    }
    assert!(met >= 10, "only {met} random programmes were feasible");
}

/// A small island of 40 by 30 cells of 2 km: a hill of 600 m in the middle, iron ore in the west,
/// coal in the east, limestone in the south, temperate and wet.
fn island() -> isostate_matter::sites_land::Land {
    use isostate_matter::sites_land::{CellDeposit, Land};
    let (w, h) = (40usize, 30usize);
    let n = w * h;
    let cfb = isostate_globe::Koppen::ALL.iter().position(|k| *k == isostate_globe::Koppen::Cfb).unwrap() as u8;
    let d = isostate_matter::Data::earth();
    let ty = |name: &str| d.deposits.iter().position(|t| t.name == name).unwrap() as u16;
    let mut land = Land {
        seed: 0,
        radius_km: 350.0,
        lat: 50.0,
        lon: 0.0,
        w,
        h,
        cell_km: 2.0,
        ground_m: vec![0.0; n],
        sea: vec![0.0; n],
        lake: vec![0.0; n],
        koppen: vec![cfb; n],
        t_ann_c: vec![10.0; n],
        rain_mm: vec![900.0; n],
        runoff_mm: vec![400.0; n],
        qh: vec![0.0; n],
        q_max: vec![0.0; n],
        river_w_m: vec![0.0; n],
        deposits: vec![Vec::new(); n],
    };
    for c in 0..n {
        let (x, y) = ((c % w) as f64, (c / w) as f64);
        let r = ((x - 19.5) / 17.0).powi(2) + ((y - 14.5) / 12.0).powi(2);
        if r >= 1.0 {
            land.sea[c] = 1.0;
        } else {
            land.ground_m[c] = (600.0 * (1.0 - r)) as f32;
            land.qh[c] = (20.0 * (1.0 - r)) as f32;
        }
    }
    let mut put = |x: usize, y: usize, t: u16, band: u8, depth: f32, xvol: f64| {
        land.deposits[y * w + x].push(CellDeposit { ty: t, band, depth_m: depth, xvol_t: xvol, perm: 0.3 });
    };
    for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
        put(8 + dx, 14 + dy, ty("banded iron formation"), 0, 60.0, 3e12);
        put(8 + dx, 14 + dy, ty("banded iron formation"), 1, 300.0, 3e12);
        put(30 + dx, 12 + dy, ty("sub-bituminous coal field"), 1, 250.0, 3e12);
        put(19 + dx, 23 + dy, ty("limestone"), 0, 30.0, 3e12);
    }
    land
}

#[test]
fn the_sites_programme_keeps_its_books_and_moves_goods_whole() {
    use isostate_matter::haul::{Haulage, Mode};
    use isostate_matter::sites;
    use isostate_matter::sites_solve::{Ask, Col, Spatial};
    use isostate_matter::{ages, crust, Data};
    let d = Data::earth();
    let ks = crust::ks(&d);
    let land = island();
    let haul = Haulage { g: d.world.g, climb: true, modes: Mode::ALL.to_vec() };
    let a = sites::place(&d, &land, &ks, 12, &haul);
    let b = sites::place(&d, &land, &ks, 12, &haul);
    // the same land gives the same sites, districts and links
    assert_eq!(a.sites.iter().map(|s| s.cell).collect::<Vec<_>>(), b.sites.iter().map(|s| s.cell).collect::<Vec<_>>());
    assert_eq!(a.owner, b.owner);
    assert_eq!(a.links.len(), b.links.len());
    assert_eq!(a.sites.len(), 12);
    assert!(a.links.iter().any(|l| !l.course.by_sea), "no links by land");
    // every land cell has a district, and the people add up
    assert!((0..land.w * land.h).all(|c| !land.is_land(c) || a.owner[c] != u32::MAX));
    let people: f64 = a.sites.iter().map(|s| s.people).sum();
    assert!((people / 135_000.0 - 1.0).abs() < 1e-9, "people {people}");
    let cap = ages::ladder().into_iter().find(|c| c.name == "+ chemistry").unwrap();
    let ask = Ask { cap, basket: vec![("Fe".into(), 150.0)], haul: haul.clone(), deepest_band: 2 };
    let sp = Spatial::build(&d, &a, &ks, &ask);
    assert!(sp.cannot.is_empty(), "the island cannot make {:?}", sp.cannot);
    let (sol, rep) = sp.solve();
    assert_eq!(sol.status, Status::Optimal, "{rep:?}");
    assert!(rep.short < 1e-6, "short {}", rep.short);
    let (worst, active) = sp.books(&sol);
    let bal = sp.balance(&sol);
    assert!(bal < 1e-8, "a good at a site comes from nothing: shortfall {bal:e}");
    assert!(worst < 1e-8 && active < 1e-8, "books: worst {worst:e}, of those that run {active:e}");
    // haulage takes from one site's copy of a good what it gives to another's
    for (j, c) in sp.cols.iter().enumerate() {
        if let Col::Haul { good, from, to, .. } = *c {
            let col = &sp.problem.cols[j];
            assert_eq!(col.len(), 2);
            let q: f64 = col.iter().map(|x| x.1).sum();
            assert_eq!(q, 0.0);
            for &(k, v) in col {
                assert_eq!(sp.goods[k].0, good);
                assert_eq!(sp.goods[k].1, if v > 0.0 { to } else { from });
            }
        }
    }
    // nothing comes from abroad while the island can make it
    let abroad: f64 = sp.cols.iter().enumerate().filter(|(_, c)| matches!(c, Col::Abroad { .. })).map(|(j, _)| sol.x[j]).sum();
    assert!(abroad < 1e-6 * 150.0 * people, "abroad {abroad}");
}

#[test]
fn climbing_costs_less_on_a_lighter_world_and_nothing_when_switched_off() {
    use isostate_matter::haul::{Course, Haulage, Mode};
    let up = Course { length_km: 20.0, up_m: 400.0, down_m: 0.0, ..Default::default() };
    let flat = Course { length_km: 20.0, ..Default::default() };
    let earth = Haulage { g: 9.81, climb: true, modes: Mode::ALL.to_vec() };
    let half = Haulage { g: 4.905, ..earth.clone() };
    let off = Haulage { climb: false, ..earth.clone() };
    for m in [Mode::Pack, Mode::Cart, Mode::Rail, Mode::Canal] {
        let (e, h, o, f) = (earth.price(&up, m).unwrap(), half.price(&up, m).unwrap(), off.price(&up, m).unwrap(), earth.price(&flat, m).unwrap());
        // (a canal's locks cost the time of passing them, which gravity does not change: the water
        // that lifts the boat falls as rain)
        if m == Mode::Canal {
            assert_eq!(h, e);
        } else {
            assert!(h < e, "{m:?}: half gravity {h} not below {e}");
        }
        assert!((o - f).abs() < 1e-12, "{m:?}: switched off {o} against level {f}");
        assert!(e > f, "{m:?}: a climb costs nothing");
    }
    assert!(earth.price(&up, Mode::Sea).is_none());
}
