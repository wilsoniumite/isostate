//! The same seed and settings give the same planet to the bit, whatever the
//! number of threads, its rock and riches too (stage 3); and a finished
//! planet's past is whole.

use isostate_globe::{Settings, Wear, make, wear};

fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, ..Settings::default() }
}

/// The fingerprints of stages 1 and 2 and of the rock (the crust each era
/// added, every column, its riches and the rough stripping).
fn in_threads(threads: usize, seed: u64, s: &Settings) -> (u64, u64) {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
    pool.install(|| {
        let p = make(seed, s);
        (p.fingerprint(), p.rock_fingerprint())
    })
}

#[test]
fn the_same_planet_whatever_the_threads() {
    let s = small();
    for seed in [1, 7] {
        let one = in_threads(1, seed, &s);
        assert_eq!(one, in_threads(5, seed, &s), "seed {seed}: one thread and five differ");
        assert_eq!(one, in_threads(16, seed, &s), "seed {seed}: one thread and sixteen differ");
    }
    assert_ne!(in_threads(4, 1, &s).0, in_threads(4, 2, &s).0, "two seeds gave one planet");
    assert_ne!(in_threads(4, 1, &s).1, in_threads(4, 2, &s).1, "two seeds gave one rock");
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
    assert_ne!(one.0, in_threads(4, 4, &small()).0, "the climate's grids changed nothing");
}

/// The islands' setting at 0 leaves stages 1 and 2 as they were before it
/// was made (this fingerprint was taken on the branch before stage 3), and
/// the default's islands move them.
#[test]
fn no_islands_is_the_planet_before_them() {
    let mut s = Settings { volcano: 0.0, ..small() };
    s.deep.on = false;
    let p = make(1, &s);
    assert_eq!(p.fingerprint(), BEFORE_ISLANDS, "volcano 0 moved stages 1 and 2: {:016x}", p.fingerprint());
    s.volcano = small().volcano;
    assert_ne!(make(1, &s).fingerprint(), BEFORE_ISLANDS, "the islands moved nothing");
}

/// Seed 1 of `small()`, made by the crate as it was before stage 3 (commit
/// 8cbd81d, built on its own) with stage 4a's mended `grid.rs` put in it: the
/// mend moves every reading near the cube's edges, and so every planet (the
/// crate before the mend gave 0x03d4_a7c6_fd21_4652).
const BEFORE_ISLANDS: u64 = 0x550a_7db9_4c3b_b8b0;

/// Stage 4a: the worn heights, the water's ways, its discharge, the lakes and
/// the climate run again are the same in one, five and sixteen threads; and
/// stage 4b's too (the fingerprint eats today's ice, what the ice carved,
/// where it ever lay, the last glacial phase's ice and sea, and the loose
/// cover's rocks), with two cycles on the middle grid and two on the finest.
#[test]
fn the_same_wear_whatever_the_threads() {
    let s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 4, steps_fine: 4, ..Wear::default() }, ..small() };
    let worn = |threads: usize, seed: u64| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| wear(&make(seed, &s)).fingerprint())
    };
    for seed in [2, 6] {
        let one = worn(1, seed);
        assert_eq!(one, worn(5, seed), "seed {seed}: one thread and five differ");
        assert_eq!(one, worn(16, seed), "seed {seed}: one thread and sixteen differ");
    }
    assert_ne!(worn(4, 2), worn(4, 6), "two seeds wore alike");
}

/// Stage 5a: the played area of a small worn planet laid flat onto the
/// core's grid is the same to the bit in one, five and sixteen threads
/// (`Flat::fingerprint`: every node's cell, ground, ice, cover, rock and
/// riches, the water's ways, discharge and lakes, the rivers' lines, and each
/// cell's climate).
#[test]
fn the_same_hand_over_whatever_the_threads() {
    use isostate_globe::area;
    use isostate_globe::flat::{Frame, hand_over};
    let s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 4, steps_fine: 4, ..Wear::default() }, ..small() };
    let p = make(3, &s);
    let w = wear(&p);
    let hf = |q: isostate_globe::grid::V3| p.height_at(q);
    let (a, _) = area::best(&p.climate, &hf, p.settings.climate.lapse_c_km, isostate_globe::flat::AREA_NS_KM, isostate_globe::flat::AREA_EW_KM).expect("a played area");
    let flat = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| hand_over(&p, &w, &a, &Frame::CORE).fingerprint())
    };
    let one = flat(1);
    assert_eq!(one, flat(5), "one thread and five differ");
    assert_eq!(one, flat(16), "one thread and sixteen differ");
}

/// Stage 4b with the ice off (`Ice::on`) and the water taking the steepest
/// way (`Wear::wander` 0, stage 4c) is stage 4a to the bit: these
/// fingerprints were taken from the branch of stage 4a (1414d33), built on its
/// own, with the same settings.
/// (The worn fingerprints were taken again on 14 December
/// 2026, when the planet's maths became libm's, src/m.rs: the stage's rule
/// still holds, the bits of the system's maths do not. Before: 0x3ebb_a2a7_3598_736c and 0xf296_f258_5ff8_fffd.)
#[test]
fn no_ice_is_stage_4a() {
    let mut s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 3, steps_fine: 2, wander: 0.0, ..Wear::default() }, ..small() };
    s.ice.on = false;
    s.deep.on = false;
    assert_eq!(wear(&make(2, &s)).fingerprint(), 0xaac0_7862_0d44_d879, "the ice off moved the wear of seed 2");
    assert_eq!(wear(&make(6, &s)).fingerprint(), 0xedae_0d25_fb23_f8e5, "the ice off moved the wear of seed 6");
    s.ice.on = true;
    assert_ne!(wear(&make(2, &s)).fingerprint(), 0xaac0_7862_0d44_d879, "the ice moved nothing");
}

/// Stage 4c's mends off (the steepest way down, the ice read as stage 4b
/// read it, the interglacials on the plates' climate, the waves as strong
/// behind shallow water as behind deep) give stage 4b to the
/// bit: these fingerprints were taken from the branch of stage 4b (50b2907),
/// built on its own, with the same settings. Each mend on moves the planet.
/// (The worn fingerprints were taken again on 14 December
/// 2026, when the planet's maths became libm's, src/m.rs: the stage's rule
/// still holds, the bits of the system's maths do not. Before: 0xf95d_3ffa_c532_f8e9 and 0x9b88_2852_12fc_2ac1.)
#[test]
fn stage_4c_off_is_stage_4b() {
    let mut s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 3, steps_fine: 2, wander: 0.0, ..Wear::default() }, ..small() };
    s.ice.fine = false;
    s.ice.one_climate = false;
    s.ice.wave_base_m = 0.0;
    s.deep.on = false;
    assert_eq!(wear(&make(2, &s)).fingerprint(), 0x0e7b_7dd7_d4fd_7acf, "stage 4c's mends off moved the wear of seed 2");
    assert_eq!(wear(&make(6, &s)).fingerprint(), 0x1956_5073_c583_aafe, "stage 4c's mends off moved the wear of seed 6");
    let p = make(2, &s);
    let off = wear(&p).fingerprint();
    for (name, set) in [("wear.wander", "1"), ("ice.fine", "true"), ("ice.one_climate", "true"), ("ice.wave_base_m", "10")] {
        let mut q = p.clone();
        q.settings.set(name, set).unwrap();
        assert_ne!(wear(&q).fingerprint(), off, "{name} on moved nothing");
    }
}

/// Deep time A off is stage 4c to the bit, plates, rock and wear: these
/// fingerprints were taken from the branch of stage 4c (0ce4a87), built on
/// its own, with the same settings.
/// (The worn fingerprints, and seed 6's plates, were taken again on 14 December
/// 2026, when the planet's maths became libm's, src/m.rs: the stage's rule
/// still holds, the bits of the system's maths do not. Before: seed 2 worn 0x6d67_8171_0942_a85f, seed 6 plates 0x9534_8fc5_e648_0314 and worn 0xb090_3ebf_c407_fd07.)
#[test]
fn no_deep_time_is_stage_4c() {
    let mut s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 4, steps_fine: 4, ..Wear::default() }, ..small() };
    s.deep.on = false;
    for (seed, planet, rock, worn) in [(2, 0xaeb8_bd6e_be9e_268a_u64, 0x1801_8705_826c_761f_u64, 0x0bc1_2320_0fa6_8a0c_u64), (6, 0x1e97_b0fd_69e2_5679, 0xadd1_22e7_9ccb_0701, 0x7ca2_36e1_9906_5fb5)] {
        let p = make(seed, &s);
        assert_eq!(p.fingerprint(), planet, "seed {seed}: deep time off moved the plates or the climate");
        assert_eq!(p.rock_fingerprint(), rock, "seed {seed}: deep time off moved the rock");
        assert_eq!(wear(&p).fingerprint(), worn, "seed {seed}: deep time off moved the wear");
    }
    s.deep.on = true;
    assert_ne!(make(2, &s).fingerprint(), 0xaeb8_bd6e_be9e_268a, "deep time moved nothing");
}

/// Deep time A gives the same planet, its record of each era's wear and its
/// wear at 500 m (which rebounds as it wears) in one, five and sixteen
/// threads: every sum of its books and spreads is taken in the cells' order.
#[test]
fn the_same_deep_time_whatever_the_threads() {
    let mut s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 4, steps_fine: 4, ..Wear::default() }, ..small() };
    s.deep.on = true;
    let run = |threads: usize, seed: u64| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let p = make(seed, &s);
            (p.fingerprint(), p.rock_fingerprint(), wear(&p).fingerprint())
        })
    };
    for seed in [1, 6] {
        let one = run(1, seed);
        assert_eq!(one, run(5, seed), "seed {seed}: one thread and five differ");
        assert_eq!(one, run(16, seed), "seed {seed}: one thread and sixteen differ");
    }
}

/// Deep time B with the rock laid from its record (`deep.rock`, with the sea
/// that keeps its water, the cover and the forelands) gives the same planet,
/// rock and wear in one, five and sixteen threads.
#[test]
fn the_same_rock_from_its_history_whatever_the_threads() {
    let mut s = Settings { wear: Wear { n_mid: 64, n_fine: 88, steps_coarse: 6, steps_mid: 4, steps_fine: 4, ..Wear::default() }, ..small() };
    s.deep.on = true;
    s.deep.rock = true;
    s.deep.water = true;
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let p = make(3, &s);
            (p.fingerprint(), p.rock_fingerprint(), wear(&p).fingerprint())
        })
    };
    let one = run(1);
    assert_eq!(one, run(5), "one thread and five differ");
    assert_eq!(one, run(16), "one thread and sixteen differ");
    s.deep.rock = false;
    s.deep.water = false;
    assert_ne!(make(3, &s).rock_fingerprint(), one.1, "the rock from its history changed nothing");
}
