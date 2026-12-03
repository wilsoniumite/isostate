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
    // stage 2: every record of the past holds a climate, the sea's mark agrees
    // with the record's height, and each era has its climate and its warmth
    assert_eq!(p.unset_climates(), 0, "every cell's past holds a climate for every era");
    for r in &p.past {
        if r.height_hm > 0 {
            assert!(!r.climate.sea(), "a record above the sea marked as under it");
        }
    }
    assert_eq!(p.era_climates.len(), s.eras);
    assert_eq!(p.era_warmth_c.len(), s.eras);
    assert_eq!(*p.era_warmth_c.last().unwrap(), 0.0, "the last era is today");
    assert_eq!(p.climate.grid.cells(), p.climate.koppen.len());
    for m in 0..12 {
        assert!(p.climate.temp_c[m].iter().all(|v| v.is_finite()));
        assert!(p.climate.rain_mm[m].iter().all(|v| v.is_finite() && *v >= 0.0));
    }
}

/// The climate on grids coarser than the plates' gives the same planet in any
/// number of threads too.
#[test]
fn the_same_climate_on_coarser_grids() {
    let mut s = small();
    s.climate.n = 32;
    s.climate.era_n = 16;
    let one = in_threads(1, 4, &s);
    assert_eq!(one, in_threads(5, 4, &s), "one thread and five differ");
    assert_eq!(one, in_threads(16, 4, &s), "one thread and sixteen differ");
    assert_ne!(one, in_threads(4, 4, &small()), "the climate's grids changed nothing");
}
