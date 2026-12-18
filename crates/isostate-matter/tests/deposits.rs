//! The deposits by depth (docs/designs/matter-crust.md, "Readings from their sources"): every type's ores lie within its range; a
//! split by depth (`depth_share`) is well formed and moves metal between bands without changing a type's
//! total; and the land the crust's planets are made on is the game's.

use isostate_matter::deposits::{self, DepositType, DEPTHS};
use isostate_matter::{crust, Data, World};

/// A type's metal in each band of the generic endowment, t: Σ over its ores of tonnes × grade.
fn metal_by_band(d: &Data, types: &[DepositType]) -> Vec<[f64; 5]> {
    let mut m = vec![[0.0; 5]; types.len()];
    for o in deposits::ores(types, &d.mins, &d.el, &d.world) {
        if let Some(t) = o.tonnes {
            let b = DEPTHS.iter().position(|&(a, z)| o.depth_m >= a && o.depth_m < z).unwrap();
            m[o.deposit][b] += t * o.grade_frac;
        }
    }
    m
}

#[test]
fn every_ore_lies_within_its_type_s_range() {
    let d = Data::load(World::default());
    assert!(!d.ores.is_empty());
    for o in &d.ores {
        let t = &d.deposits[o.deposit];
        let (top, foot) = if t.depth_m[1] > t.depth_m[0] { (t.depth_m[0], t.depth_m[1]) } else { (t.depth_m[0], t.depth_m[0]) };
        assert!(o.depth_m >= top && o.depth_m <= foot, "{}: an ore at {} m, outside its range {:?}", t.name, o.depth_m, t.depth_m);
    }
}

#[test]
fn every_split_by_depth_in_the_table_is_well_formed_and_keeps_its_type_s_total() {
    let d = Data::load(World::default());
    for t in &d.deposits {
        deposits::check_depth_share(t).unwrap_or_else(|e| panic!("{e}"));
        if t.depth_share.is_empty() {
            continue;
        }
        let sum: f64 = t.depth_share.iter().map(|x| x.1).sum();
        assert!((sum - 1.0).abs() <= 1e-9, "{}: the split sums to {sum}", t.name);
        let even = DepositType { depth_share: Vec::new(), ..t.clone() };
        let m = metal_by_band(&d, &[t.clone(), even]);
        let (a, b): (f64, f64) = (m[0].iter().sum(), m[1].iter().sum());
        assert!((a - b).abs() <= 1e-9 * b, "{}: split {a} t, even {b} t", t.name);
    }
}

#[test]
fn a_split_by_depth_moves_metal_between_bands_and_keeps_the_total() {
    // a split of matter's own: every type the table holds with a range over three bands or more, its metal
    // put a half in its shallowest band and the rest evenly over the others
    let d = Data::load(World::default());
    let mut n = 0;
    for t in d.deposits.iter().filter(|t| deposits::bands_of(t.depth_m).len() >= 3 && t.share > 0.0) {
        let bands = deposits::bands_of(t.depth_m);
        let rest = 0.5 / (bands.len() - 1) as f64;
        let split: Vec<(f64, f64)> = bands.iter().enumerate().map(|(j, b)| (DEPTHS[b.0].0, if j == 0 { 0.5 } else { rest })).collect();
        let with = DepositType { depth_share: split.clone(), ..t.clone() };
        let without = DepositType { depth_share: Vec::new(), ..t.clone() };
        deposits::check_depth_share(&with).unwrap();
        let m = metal_by_band(&d, &[with, without]);
        let (a, b): (f64, f64) = (m[0].iter().sum(), m[1].iter().sum());
        assert!(b > 0.0 && (a - b).abs() <= 1e-9 * b, "{}: split {a} t, even {b} t", t.name);
        for (k, share) in &split {
            let band = DEPTHS.iter().position(|x| x.0 == *k).unwrap();
            assert!((m[0][band] / a - share).abs() <= 1e-9, "{}: the band from {k} m holds {} of the metal, not {share}", t.name, m[0][band] / a);
        }
        n += 1;
    }
    assert!(n > 10, "only {n} types were tried");
}

#[test]
fn a_split_that_is_not_well_formed_is_refused() {
    let d = Data::load(World::default());
    let t = d.deposits.iter().find(|t| t.depth_m == [500.0, 4000.0] || deposits::bands_of(t.depth_m).len() >= 2).unwrap().clone();
    let bands = deposits::bands_of(t.depth_m);
    let all = |s: f64| bands.iter().map(|b| (DEPTHS[b.0].0, s)).collect::<Vec<_>>();
    let n = bands.len() as f64;
    assert!(deposits::check_depth_share(&DepositType { depth_share: all(1.0 / n), ..t.clone() }).is_ok());
    assert!(deposits::check_depth_share(&DepositType { depth_share: all(1.0), ..t.clone() }).is_err(), "a split summing past 1");
    assert!(deposits::check_depth_share(&DepositType { depth_share: all(1.0 / n)[1..].to_vec(), ..t.clone() }).is_err(), "a band left out");
    let outside = DEPTHS.iter().find(|b| !bands.iter().any(|x| DEPTHS[x.0].0 == b.0)).unwrap().0;
    let mut wrong = all(1.0 / n);
    wrong[0].0 = outside;
    assert!(deposits::check_depth_share(&DepositType { depth_share: wrong, ..t.clone() }).is_err(), "a band outside the range");
    let mut odd = all(1.0 / n);
    odd[0].0 = 123.0;
    assert!(deposits::check_depth_share(&DepositType { depth_share: odd, ..t }).is_err(), "the top of no band");
}

#[test]
fn the_crust_s_planets_are_made_on_the_game_s_land() {
    // matter's copy of the lowland's six settings against the core's own (crates/isostate-core/src/globeland.rs,
    // read as text: matter does not depend on the core)
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../isostate-core/src/globeland.rs");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let start = text.find("pub const ARCSHORE").expect("the core's ARCSHORE");
    let block = &text[start..start + text[start..].find("];").unwrap()];
    let pairs: Vec<&str> = block.lines().filter(|l| l.trim_start().starts_with("(\"")).map(|l| l.trim()).collect();
    assert_eq!(pairs.len(), crust::ARCSHORE.len(), "the core lays {} settings: {pairs:?}", pairs.len());
    for (name, v) in crust::ARCSHORE {
        let line = format!("(\"{name}\", \"{v}\"),");
        assert!(pairs.contains(&line.as_str()), "the core's ARCSHORE has no {line}: {pairs:?}");
    }
    // and each one is a setting the globe knows
    let _ = crust::game_land();
}
