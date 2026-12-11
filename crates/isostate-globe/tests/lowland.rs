//! The plates' three settings of 10 December 2026 (docs/designs/globe.md,
//! "The lowland's rulers"): the arcs' lift (`arc_bump_m`), the roughness
//! (`rough_m`) and the first crust's spread (`crust_noise_km`). At the values
//! the code had before they were settings they leave a planet as it was, to
//! the bit; turned, each moves it.

use isostate_globe::{Settings, Wear, make, wear};

/// The small planet of the globe's tests, worn small: seconds where the full one takes a minute.
fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Wear::default() }, ..Settings::default() }
}

/// The plates' fingerprint, the rock's and the worn land's.
fn prints(s: &Settings) -> [u64; 3] {
    let p = make(3, s);
    [p.fingerprint(), p.rock_fingerprint(), wear(&p).fingerprint()]
}

/// Taken from main before the three were settings (10 December 2026, at
/// main's da98fe69): a change to how a planet is made moves them, and must
/// say so here.
const BEFORE: [u64; 3] = [0x5d06_4858_ac81_d2b3, 0x4925_8e23_0085_57a0, 0x4ac4_328a_7794_6560];

#[test]
fn the_three_at_todays_values_leave_the_planet_as_it_was() {
    let s = small();
    assert_eq!((s.arc_bump_m, s.rough_m, s.crust_noise_km), (1200.0, 350.0, 5.0));
    assert_eq!(prints(&s), BEFORE, "the small planet moved");
}

#[test]
fn each_of_the_three_turned_moves_the_planet() {
    let s = small();
    let base = prints(&s);
    for (name, value) in [("arc_bump_m", "0"), ("rough_m", "0"), ("crust_noise_km", "0")] {
        let mut t = s.clone();
        t.set(name, value).unwrap();
        assert_ne!(prints(&t)[0], base[0], "{name} at {value} moved nothing");
    }
}
