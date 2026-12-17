//! A tunnel's cover (docs/designs/matter-cover.md at v0.6.0), played with every switch off on Earth: every tunnel product
//! main writes keeps its price within one build when the cover-graded rows and their rings are not allowed (so
//! no price is pinned to digits saved from main, which other pieces move); the cover-graded rows and rings keep
//! their atoms; at each step, in each rock, bore and length, the cheapest price never falls as the cover grows;
//! and the build and its prices are the same to the bit at any thread count.

use isostate_matter::principles::{self, Settings};
use isostate_matter::solve::{self, Joint};
use isostate_matter::templates::{TUNNEL_BORE, TUNNEL_COVER, TUNNEL_LEN_KM};
use isostate_matter::{cover, Data, Menu};

fn fmt(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// The rows of the cover-graded tunnels and of their rings, by index.
fn cover_rows(m: &Menu, pr: &principles::Principles) -> Vec<bool> {
    let mut v: Vec<bool> = cover::rows(m, pr).iter().map(|r| r.is_some()).collect();
    let rings: std::collections::HashSet<usize> = pr.products.iter().filter(|p| p.key.starts_with("prod:tunnel_lining:")).map(|p| p.good).collect();
    for (&ri, info) in &pr.info {
        if rings.contains(&info.product) {
            v[ri] = true;
        }
    }
    v
}

#[test]
fn main_tunnels_keep_their_prices() {
    let d = Data::earth();
    let s = Settings::default();
    let (m, pr) = principles::build(&d, &s);
    let ours = cover_rows(&m, &pr);
    assert!(ours.iter().filter(|x| **x).count() > 300, "too few cover-graded rows");
    let rent = principles::rents(&m, &s);
    for cap in principles::steps() {
        let all = m.allowed(&cap);
        let without: Vec<bool> = all.iter().zip(&ours).map(|(a, o)| *a && !*o).collect();
        let p = solve::recursion(&m, &all, Joint::Whole, &rent, 50_000);
        let q = solve::recursion(&m, &without, Joint::Whole, &rent, 50_000);
        let mut n = 0;
        for (k, &g) in &m.index {
            if k.starts_with("prod:tunnel:") && k.split(':').count() == 5 {
                assert_eq!(p.p[g].to_bits(), q.p[g].to_bits(), "{}: {k} moves with the cover-graded rows", cap.name);
                n += 1;
            }
        }
        assert_eq!(n, 18, "main's tunnel products");
        // nothing outside the new products moves at all
        let new: std::collections::HashSet<usize> = m.index.iter().filter(|(k, _)| (k.starts_with("prod:tunnel:") && k.split(':').count() == 6)
            || k.starts_with("prod:tunnel_lining:")).map(|(_, &g)| g).collect();
        for g in 0..m.goods.len() {
            if !new.contains(&g) {
                assert_eq!(p.p[g].to_bits(), q.p[g].to_bits(), "{}: good {g} moves with the cover-graded rows", cap.name);
            }
        }
    }
}

#[test]
fn cover_rows_keep_their_atoms() {
    let d = Data::earth();
    let (m, pr) = principles::build(&d, &Settings::default());
    for (ri, o) in cover_rows(&m, &pr).iter().enumerate() {
        if *o {
            let x = m.imbalance(&m.rows[ri], d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs()));
            assert!(x <= 1e-9, "'{}' loses or makes {x:e} mol of some element", m.rows[ri].name);
        }
    }
}

#[test]
fn the_price_never_falls_as_the_cover_grows() {
    let d = Data::earth();
    let s = Settings::default();
    let (m, pr) = principles::build(&d, &s);
    for cap in principles::steps() {
        let p = principles::prices(&m, &s, &cap);
        for rock in ["clay", "sandstone", "granite"] {
            for bore in TUNNEL_BORE {
                for len in TUNNEL_LEN_KM {
                    let mut last = 0.0f64;
                    for cv in TUNNEL_COVER {
                        let k = format!("prod:tunnel:{rock}:{}:{}:{}", fmt(bore), fmt(len), fmt(cv));
                        let x = p.p[m.good(&k).unwrap_or_else(|| panic!("no {k}"))];
                        assert!(!x.is_nan(), "{}: {k} has a NaN price", cap.name);
                        assert!(x >= last * (1.0 - 1e-12), "{}: {k} costs {x} where the cover before cost {last}", cap.name);
                        last = x;
                    }
                }
            }
        }
        // the shallowest cover has a way in every rock at every step
        for rock in ["clay", "sandstone", "granite"] {
            let k = format!("prod:tunnel:{rock}:60:5:50");
            assert!(p.p[m.good(&k).unwrap()].is_finite(), "{}: {k} has no way", cap.name);
        }
    }
    // the shafts' rows need a shaft as deep as the cover, which the era's reach can refuse
    let rows = cover::rows(&m, &pr);
    for (ri, r) in rows.iter().enumerate() {
        if let Some(r) = r {
            assert_eq!(m.rows[ri].req.depth_m, if r.shafts { r.cover_m } else { 0.0 }, "'{}'", m.rows[ri].name);
        }
    }
}

#[test]
fn bit_identical_at_any_thread_count() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let s = Settings::default();
            let (m, pr) = principles::build(&Data::earth(), &s);
            let p = principles::prices(&m, &s, &principles::step("1900"));
            let mut v: Vec<u64> = Vec::new();
            for (ri, o) in cover_rows(&m, &pr).iter().enumerate() {
                if *o {
                    let r = &m.rows[ri];
                    v.extend(r.ins.iter().flat_map(|i| [i.0 as u64, i.1.to_bits()]));
                    v.push(r.hours().to_bits());
                }
            }
            v.extend(p.p.iter().map(|x| x.to_bits()));
            v
        })
    };
    let a = run(1);
    assert_eq!(a, run(4));
    assert_eq!(a, run(16));
}
