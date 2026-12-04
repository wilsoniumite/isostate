//! The players' knobs: each at both ends of its range makes a planet and its
//! climate, with every field finite; and each at its default changes nothing.

use isostate_globe::knobs::{KNOBS, faults, knob, worn_faults};
use isostate_globe::{Settings, Wear, make, wear};

/// A small grid and a short past, so that thirty planets are made and worn in
/// seconds: the wear on grids of 40, 60 and 80.
fn small() -> Settings {
    Settings { n: 40, eras: 4, steps: 3, wear: Wear { n_mid: 60, n_fine: 80, steps_coarse: 8, steps_mid: 3, steps_fine: 2, ..Wear::default() }, ..Settings::default() }
}

#[test]
fn every_knob_at_both_ends_makes_a_whole_planet() {
    for k in KNOBS.iter() {
        for v in [k.low, k.high] {
            let mut s = small();
            k.set(&mut s, v);
            // the planet's size sets the plates' grid: keep the test's small one
            s.n = s.n.min(small().n);
            let p = make(5, &s);
            let bad = faults(&p);
            assert!(bad.is_empty(), "{} at {}: {}", k.key, v, bad.join("; "));
            // stage 4a: the planet worn, its water lined up
            let w = wear(&p);
            let bad = worn_faults(&w);
            assert!(bad.is_empty(), "{} at {}, worn: {}", k.key, v, bad.join("; "));
            assert!(p.climate.land.iter().any(|&l| l), "{} at {}: no land on the climate's grid", k.key, v);
            assert_eq!(p.era_climates.len(), s.eras, "{} at {}", k.key, v);
        }
    }
}

#[test]
fn every_knob_at_its_default_leaves_the_settings_as_they_were() {
    let d = Settings::default();
    for k in KNOBS.iter() {
        assert_eq!(k.get(&d), k.default, "{}: the default settings read {} on it", k.key, k.get(&d));
        let mut s = Settings::default();
        k.set(&mut s, k.default);
        assert_eq!(s, d, "{} at its default moved a setting", k.key);
        assert!(k.low <= k.default && k.default <= k.high, "{}: default outside its range", k.key);
        assert_eq!(knob(k.key).map(|o| o.name), Some(k.name), "{}: two knobs share a key", k.key);
    }
}

#[test]
fn a_knob_clamps_what_is_out_of_its_range() {
    let plates = knob("plates").unwrap();
    let mut s = Settings::default();
    assert_eq!(plates.set(&mut s, 1000.0), plates.high);
    assert_eq!(s.plates, plates.high as usize);
    assert_eq!(plates.set(&mut s, -3.0), plates.low);
    assert_eq!(plates.set(&mut s, 6.6), 7.0, "a whole knob rounds");
    let rain = knob("rain").unwrap();
    assert_eq!(rain.set(&mut s, f64::NAN), rain.default, "not a number gives the default");
    assert_eq!(rain.set(&mut s, f64::INFINITY), rain.high);
}

#[test]
fn every_setting_can_be_set_by_name() {
    let mut s = Settings::default();
    s.set("climate.rain", "2.5").unwrap();
    s.set("hotspot_width_km", "35").unwrap();
    s.set("eras", "3").unwrap();
    assert_eq!((s.climate.rain, s.hotspot_width_km, s.eras), (2.5, 35.0, 3));
    assert!(s.set("climate.nothing", "1").is_err());
    assert!(s.set("eras", "2.5").is_err(), "a whole setting takes a whole number");
}
