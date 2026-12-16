//! The tests' frozen island is frozen (`params::test_island`,
//! `params::test_old_island`; docs/rules/README.md, "Where a test is played").
//!
//! From 0.3.0 the game's one land is a piece of a globe, and the island maker
//! makes no game's land: it stays as the ground under the tests of a rule's
//! own mechanism, which hold numbers read from one island's history and would
//! break at every mend of the globe. That is only safe while the island
//! itself never moves. This test holds it to the bit: the land of islands 1
//! to 8, as the economy receives it and as the fine grid has it, on the
//! island maker's land and on the old island (the land's rule off, where the
//! cases with every rule off are played).
//!
//! A hash here moves only when the land does: no rule of the economy reaches
//! it, so unlike the game's golden hashes it is not meant to move, and a rule
//! that is landed never has to take it again. The island maker shares its
//! water and its cells with the globe's land (`landwater::draw_water`,
//! `landcells::make_world`), so a mend of the globe's rivers that reaches
//! into those can move it. If one does, either keep the mend off this path,
//! or accept that the mechanism tests' numbers must be read again, and say
//! so; then take the hashes again with
//!
//! ```text
//! ISOSTATE_TEST_ISLAND_WRITE=1 cargo test -p isostate-core --test all test_island:: -- --nocapture
//! ```
//!
//! which prints the sixteen lines to paste over `FROZEN` below.
//!
//! It takes the place of the island maker's two golden files
//! (`golden_island.txt`, `golden_island_landfall.txt`), which held a whole run
//! of island 7 on each start and were the ruler for "with the globe off the
//! game is as it was" while the island could still be played. They moved with
//! every rule of the economy, the gate did not take them again, and their
//! tests were ignored; this holds what the tests lean on, and is run with the
//! rest.
#![allow(non_snake_case)]

use isostate_core::world::World;
use isostate_core::{default_content, params, sim};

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

/// Everything of the land the economy and the viewer read: the cells' fields
/// and, on the island maker's land, the fine grid and its water.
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
    for field in [&w.fertility, &w.pasture, &w.forest_pot, &w.rock, &w.clay, &w.ore, &w.coal, &w.jitter, &w.forest0] {
        h.f64s(field);
    }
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

/// The land of the settled start's island `seed`: the island maker's, or with
/// `old` the old island.
fn land_of(seed: u64, old: bool) -> World {
    let mut P = params::test_island();
    if old {
        params::test_old_island(&mut P);
    }
    P.seed = seed;
    sim::init_state(&P, &default_content()).0.world
}

/// The hashes as they were taken on 5 December 2026 for 0.3.0, the day the
/// island maker left the game: (island, the island maker's land, the old island).
/// Taken again on 15 December 2026, when every sine, exponential, logarithm
/// and power in the core became the pure-Rust `libm`'s (`isostate_globe::m`,
/// tests/same_maths.rs), so that the frozen island, like the game, is the
/// same on every system: each moved in its last bits, nothing else. Before:
/// (1, 0x7c5320352d616e78, 0xc335a31a5ab625a5), (2, 0x47ff6ef961c04e57,
/// 0x17156f985139637f), (3, 0x1291bcd613d8c999, 0xb799a6860aeead39), (4,
/// 0xcd460538dd4beeb7, 0x90a10c9c7fdd4e2e), (5, 0xf758cac85dace87f,
/// 0x57eb4ac3f9694975), (6, 0x8a1fbb06307360d4, 0x85a499769a8fcc9a), (7,
/// 0x1529a11444c9eb49, 0x42647aacba52b858), (8, 0x638b35f7ef4fd900,
/// 0x2072c33e8c44a1e2).
const FROZEN: [(u64, u64, u64); 8] = [
    (1, 0xc6d43a0ed60f011f, 0xe379b40ef1a6efc2),
    (2, 0x4a8f756bb82d0002, 0x981dc75915da81f6),
    (3, 0xfc251e9e52dad653, 0xed707edd143b2b6f),
    (4, 0x19fd03e8f550173b, 0x41f1f97da846d473),
    (5, 0x6d18e6506aebe1d6, 0xfad8dada7c6b4c77),
    (6, 0x0b4a6372912ac19a, 0x469db3635417e00f),
    (7, 0x95bf0eeaa5c09a8a, 0x590ae4335ac3b67d),
    (8, 0x3b1463fe82a59a0f, 0xa27ff34812e8debd),
];

#[test]
fn the_tests_frozen_island_has_not_moved() {
    let now: Vec<(u64, u64, u64)> = std::thread::scope(|s| {
        let made: Vec<_> = FROZEN.iter().map(|&(seed, _, _)| s.spawn(move || (seed, land_hash(&land_of(seed, false)), land_hash(&land_of(seed, true))))).collect();
        made.into_iter().map(|t| t.join().expect("the island is made")).collect()
    });
    if std::env::var_os("ISOSTATE_TEST_ISLAND_WRITE").is_some() {
        for (seed, new, old) in &now {
            println!("    ({seed}, {new:#018x}, {old:#018x}),");
        }
        return;
    }
    let moved: Vec<String> = now
        .iter()
        .zip(&FROZEN)
        .flat_map(|(n, f)| [(n.1 != f.1).then(|| format!("island {} on the island maker's land", n.0)), (n.2 != f.2).then(|| format!("old island {}", n.0))])
        .flatten()
        .collect();
    assert!(
        moved.is_empty(),
        "the tests' frozen island has moved: {}. The tests of a rule's own mechanism hold numbers read from these islands' histories (docs/rules/README.md, \"Where a test is played\"), so a change that reaches the island maker's land is either kept off it or says so and reads those numbers again; the head of this file says how the hashes are taken",
        moved.join(", ")
    );
    // the same island twice is the same island
    assert_eq!(land_hash(&land_of(7, false)), now[6].1);
}
