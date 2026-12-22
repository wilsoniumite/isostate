//! The tests' land (`params::test_land`; docs/rules/README.md, "Where a test
//! is played"): a piece of planet 7's region frozen in a file
//! (`tests/data/test_land.bin`, cut by `examples/test_land.rs`), under the
//! tests of a rule's own mechanism, which hold numbers read from one history
//! and would break at every mend of the globe.
//!
//! The file never moves, but the world is built from it by the core
//! (`globeland::build`: the rivers drawn, the cells reduced, the first towns
//! chosen), so a mend there moves it. This test holds that to the bit. If it
//! moves, either keep the mend off this path, or accept that the mechanism
//! tests' numbers must be read again, and say so; then take the hash again with
//!
//! ```text
//! ISOSTATE_TEST_LAND_WRITE=1 cargo test -p isostate-core --test all test_land:: -- --nocapture
//! ```
#![allow(non_snake_case)]

use isostate_core::world::{HILLS, World};
use isostate_core::{globeland, landcells, params, sim, test_content};

/// FNV-1a, 64 bits, as the golden tests use.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = (self.0 ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn word(&mut self, w: u64) {
        self.bytes(&w.to_le_bytes());
    }
    fn f64s(&mut self, v: &[f64]) {
        self.word(v.len() as u64);
        v.iter().for_each(|x| self.word(x.to_bits()));
    }
    fn f32s(&mut self, v: &[f32]) {
        self.word(v.len() as u64);
        v.iter().for_each(|x| self.word(x.to_bits() as u64));
    }
    fn bools(&mut self, v: &[bool]) {
        self.word(v.len() as u64);
        v.iter().for_each(|&x| self.bytes(&[x as u8]));
    }
}

/// Everything of the land the economy and the viewer read: the cells' fields,
/// the fine grid and its water.
fn land_hash(w: &World) -> u64 {
    let mut h = Fnv::new();
    h.word(w.W as u64);
    h.word(w.H as u64);
    h.bools(&w.land);
    h.f64s(&w.h);
    h.bytes(&w.terrain);
    w.down.iter().for_each(|&d| h.word(d as u64));
    h.f64s(&w.acc);
    h.bools(&w.river);
    h.bools(&w.navigable);
    h.bools(&w.coast);
    for field in [&w.fertility, &w.pasture, &w.forest_pot, &w.rock, &w.clay, &w.ore_or_zero("iron"), &w.ore_or_zero("coal"), &w.jitter, &w.forest0] {
        h.f64s(field);
    }
    // the crops' fields and the fish (goods.md, piece 5)
    for c in &w.crops {
        h.bytes(c.crop.as_bytes());
        h.f64s(&c.field);
    }
    h.f64s(&w.fish);
    w.town_sites.iter().for_each(|&c| h.word(c as u64));
    if let Some(lf) = &w.landform {
        h.word(lf.fine as u64);
        h.f32s(&lf.height);
        h.bytes(&lf.rock);
        lf.lake_id.iter().for_each(|&l| h.word(l as u64));
        h.f32s(&lf.flow);
        h.bytes(&lf.wet);
        h.word(lf.rivers.len() as u64);
        for r in &lf.rivers {
            h.f32s(&r.x);
            h.f32s(&r.y);
            h.f32s(&r.width);
            h.f32s(&r.level);
            h.f32s(&r.flow);
        }
        h.word(lf.lakes.len() as u64);
        h.word(lf.oxbows.len() as u64);
        h.word(lf.outlets.len() as u64);
        h.bools(&lf.lake);
        h.bools(&lf.shore);
        h.f32s(&lf.lake_share);
        h.f32s(&lf.rain);
        h.f32s(&lf.runoff);
        h.bools(&lf.estuary);
        h.f32s(&lf.discharge);
    }
    h.0
}

/// The world of the tests' land under the small content, island `seed`.
fn land_of(seed: u64) -> World {
    let mut P = params::test_land();
    P.seed = seed;
    sim::init_state(&P, &test_content()).0.world
}

/// Taken on 20 December 2026, when each crop and the fish got a field of their own (goods.md,
/// piece 5), on the rivers as the planet runs them (19 December 2026). (First taken on
/// 17 December 2026, the day the island maker left the core.)
const FROZEN: u64 = 0x27c766d9b9029368;

#[test]
fn the_tests_land_has_not_moved() {
    let now = land_hash(&land_of(7));
    if std::env::var_os("ISOSTATE_TEST_LAND_WRITE").is_some() {
        println!("const FROZEN: u64 = {now:#018x};");
        return;
    }
    assert_eq!(
        now, FROZEN,
        "the tests' land has moved. The tests of a rule's own mechanism hold numbers read from its history (docs/rules/README.md, \"Where a test is played\"), so a change that reaches how the core builds a world from a region is either kept off it or says so and reads those numbers again; the head of this file says how the hash is taken"
    );
    // the same land twice is the same land
    assert_eq!(land_hash(&land_of(7)), now);
}

#[test]
fn the_tests_land_holds_what_the_tests_lean_on_and_opens_at_once() {
    let t = std::time::Instant::now();
    let a = globeland::frozen(globeland::TEST_LAND).expect("the tests' land is read");
    let P = params::test_land();
    let w = landcells::generate_land(7, P.W, P.H, P.n_towns, &P.land);
    let read_s = t.elapsed().as_secs_f64();
    assert_eq!((w.W, w.H), (a.w, a.h));
    let n = |f: &dyn Fn(usize) -> bool| (0..w.W * w.H).filter(|&c| f(c)).count();
    let says = format!(
        "coal {}, ore {}, coast {}, navigable {}, hills {}, woods {}, sea {}, first towns {}",
        n(&|c| w.ore_at("coal", c) > 0.0),
        n(&|c| w.ore_at("iron", c) > 0.0),
        n(&|c| w.coast[c]),
        n(&|c| w.navigable[c]),
        n(&|c| w.terrain[c] == HILLS),
        n(&|c| w.land[c] && w.forest0[c] > 0.3),
        n(&|c| !w.land[c]),
        w.town_sites.len()
    );
    for (what, least) in [("coal", 50), ("ore", 50), ("coast", 30), ("navigable", 20), ("hills", 10), ("woods", 100), ("sea", 100)] {
        let got: usize = says.split(", ").find_map(|s| s.strip_prefix(&format!("{what} "))).and_then(|v| v.parse().ok()).unwrap();
        assert!(got >= least, "the tests' land has too little {what}: {says}");
    }
    assert_eq!(w.town_sites.len(), 6, "{says}");
    // opened from its file, with no planet made. The bound stands between the two: the reading takes
    // 0.12 s alone and took 3.34 s on a machine full of builds (22 December 2026); a planet's making
    // takes 146 s at a quiet hour and over ten minutes at a busy one (docs/DEVLOG.md, "The ore
    // missing, said at the click"). The bounds before it, 1 s and then 3 s, failed on a busy machine
    // with nothing wrong. `ISOSTATE_TEST_PATIENCE` stretches it, as it does the viewer's waits.
    let times = std::env::var("ISOSTATE_TEST_PATIENCE").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|t| t.is_finite() && *t > 0.0).unwrap_or(1.0);
    let most = 30.0 * times;
    assert!(read_s < most, "the tests' land took {read_s:.2} s to read and build, over {most:.0} s: is it made again and not opened from its file?");
}
