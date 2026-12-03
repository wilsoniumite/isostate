//! The same seed and settings give the same planet to the bit, whatever the
//! number of threads; and a finished planet's past is whole.

use isostate_globe::{Settings, make};

fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, ..Settings::default() }
}

fn in_threads(threads: usize, seed: u64, s: &Settings) -> u64 {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
    pool.install(|| make(seed, s).fingerprint())
}

#[test]
fn the_same_planet_whatever_the_threads() {
    let s = small();
    for seed in [1, 7] {
        let one = in_threads(1, seed, &s);
        assert_eq!(one, in_threads(5, seed, &s), "seed {seed}: one thread and five differ");
        assert_eq!(one, in_threads(16, seed, &s), "seed {seed}: one thread and sixteen differ");
    }
    assert_ne!(in_threads(4, 1, &s), in_threads(4, 2, &s), "two seeds gave one planet");
}

#[test]
fn the_past_is_whole_and_the_sea_where_it_should_be() {
    let s = small();
    let p = make(3, &s);
    assert_eq!(p.past.len(), p.grid.cells() * s.eras);
    assert_eq!(p.unset_records(), 0, "every cell's past holds a latitude for every era");
    for r in &p.past {
        assert!(r.lat.abs() <= 90);
    }
    assert!((p.land_share() - s.land_share).abs() < 0.02, "land {} against {}", p.land_share(), s.land_share);
    assert_eq!(p.frames.len(), s.eras + 1);
}
