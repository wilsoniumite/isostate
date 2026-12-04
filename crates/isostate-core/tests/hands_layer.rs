//! The land hands' layer of the record (`record::hands_byte`, `hands` in
//! `run.bin`, since 4 December 2026): every land square's hands, a byte on a
//! scale of logarithms, written once a year and carried in `LiveYear`.
//!
//! The runs are short, under the game's rules from both starts. Nothing here
//! leans on one island's history: each check holds whatever the hands are.
#![allow(non_snake_case)]

use isostate_core::record::{self, HANDS_FLOOR, HANDS_STEPS, hands_byte, hands_of_byte};
use isostate_core::*;

/// The game's rules with six families on island 7 to `end_year`, from `start`.
fn params(start: &str, end_year: i64) -> Params {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, start).unwrap();
    P
}

/// Half a step of the byte, as a share of the figure: what a reading may be off by.
fn half_step() -> f64 {
    (0.5 / HANDS_STEPS).exp2() - 1.0
}

/// Whether byte `b` reads `h` hands back within half a step (or as none, where
/// `h` is under the floor by more than half a step).
fn reads_back(h: f64, b: u8) -> bool {
    let top = hands_of_byte(255);
    if h < HANDS_FLOOR * (-0.5 / HANDS_STEPS).exp2() {
        b == 0
    } else if h > top {
        b == 255
    } else {
        let back = hands_of_byte(b);
        b > 0 && (back - h).abs() <= h * half_step() * (1.0 + 1e-9)
    }
}

#[test]
fn the_byte_reads_back_within_half_a_step_over_its_range() {
    assert_eq!(hands_byte(0.0), 0);
    assert_eq!(hands_byte(f64::NAN), 0);
    assert_eq!(hands_byte(-1.0), 0);
    assert_eq!(hands_byte(HANDS_FLOOR), 1);
    assert_eq!(hands_of_byte(0), 0.0);
    assert_eq!(hands_of_byte(1), HANDS_FLOOR);
    // a tenth of a doubling a step: the colony's thinnest squares and a crowded farm
    // both read to within a tenth of themselves (3.5 per cent at the most)
    assert!(half_step() < 0.036);
    let mut h = HANDS_FLOOR * 0.9;
    while h < 1e6 {
        let b = hands_byte(h);
        assert!(reads_back(h, b), "{h} hands is written {b}, which reads {}", hands_of_byte(b));
        h *= 1.0137;
    }
    // every byte reads back as itself
    for b in 0..=255u8 {
        assert_eq!(hands_byte(hands_of_byte(b)), b);
    }
    // 255 is above any square seen on island 7 to 2050 (6,208 hands)
    assert!(hands_of_byte(255) > 40_000.0);
}

#[test]
fn the_layer_is_every_land_squares_hands_in_every_year_from_both_starts() {
    for start in ["settled", "landfall"] {
        let P = params(start, 1753);
        let mut sim = sim::start(&P, default_content());
        let (N, y0) = (sim.st.N, sim.content.start_year);
        let mut years = 0;
        while sim.year <= sim.end_year {
            let k = (sim.year - y0) as usize;
            sim::run_year(&mut sim).unwrap();
            let row = &sim.rec.hands[k * N..(k + 1) * N];
            let (mut land, mut worked) = (0, 0);
            for c in 0..N {
                let h = sim.st.cell_labor[c];
                if !sim.st.world.land[c] {
                    assert_eq!(row[c], 0, "{start}: sea square {c} has hands in the record");
                    continue;
                }
                land += 1;
                worked += (row[c] > 0) as usize;
                assert!(reads_back(h, row[c]), "{start}, {}: square {c} has {h} hands and the record {} ({})", sim.year - 1, row[c], hands_of_byte(row[c]));
            }
            assert!(land > 0 && worked > 0, "{start}: no land, or no hands on it");
            years += 1;
        }
        assert_eq!(years, 4);
    }
}

#[test]
fn writing_the_layer_leaves_the_island_as_it_was() {
    // the same island run twice, once with the layer written each year and once with
    // it written twice each year: the two play on the same, to the last digit
    let P = params("landfall", 1752);
    let mut once = sim::start(&P, default_content());
    let mut twice = once.clone();
    while once.year <= once.end_year {
        sim::run_year(&mut once).unwrap();
        let k = (twice.year - twice.content.start_year) as usize;
        sim::run_year(&mut twice).unwrap();
        record::snapshot(&mut twice.rec.clone(), &twice.st, &twice.content, &twice.params, k);
        let _ = record::hands_layer(&twice.st);
        let _ = live::live_year(&mut live::LiveCursor::new(&twice.content), &twice.st, &twice.content, &twice.params, &twice.events);
    }
    for (k, name) in once.st.series.names.iter().enumerate() {
        let (a, b) = (&once.st.series.data[k], &twice.st.series.data[k]);
        assert!(a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()), "series {name} moved");
    }
    assert_eq!(once.rec.hands, twice.rec.hands);
    assert!(once.st.cell_labor.iter().zip(&twice.st.cell_labor).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn the_record_carries_the_layer_and_says_its_scale() {
    let P = params("landfall", 1751);
    let res = sim::run_with(&P, default_content(), false, true).unwrap();
    let blob = record::pack(&res.state, &res.content, &res.params, &res.events, &res.rec, "test", false);
    let hlen = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
    let header: serde_json::Value = serde_json::from_slice(&blob[4..4 + hlen]).unwrap();
    let base = 4 + hlen;
    let a = header["arrays"].as_array().unwrap().iter().find(|a| a["name"] == "hands").expect("a hands array");
    let n_years = header["meta"]["n_years"].as_u64().unwrap() as usize;
    assert_eq!(a["shape"], serde_json::json!([n_years, res.state.N]));
    assert_eq!(a["dtype"], "uint8");
    let (off, nbytes) = (a["offset"].as_u64().unwrap() as usize, a["nbytes"].as_u64().unwrap() as usize);
    assert_eq!(off % 8, 0);
    assert_eq!(&blob[base + off..base + off + nbytes], &res.rec.hands[..]);
    assert_eq!(header["meta"]["hands"]["floor_inverse"].as_f64(), Some(1.0 / HANDS_FLOOR));
    assert_eq!(header["meta"]["hands"]["steps"].as_f64(), Some(HANDS_STEPS));
    // a lite pack keeps no map layers, and so no hands
    let lite = record::pack(&res.state, &res.content, &res.params, &res.events, &res.rec, "lite", true);
    let lh = u32::from_le_bytes(lite[..4].try_into().unwrap()) as usize;
    let lheader: serde_json::Value = serde_json::from_slice(&lite[4..4 + lh]).unwrap();
    assert!(lheader["arrays"].as_array().unwrap().iter().all(|a| a["name"] != "hands"));
}

#[test]
fn a_live_year_carries_the_same_bytes_as_the_record() {
    let P = params("settled", 1751);
    let mut sim = sim::start(&P, default_content());
    let mut cursor = live::LiveCursor::new(&sim.content);
    let N = sim.st.N;
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap();
        let y = live::live_year(&mut cursor, &sim.st, &sim.content, &sim.params, &sim.events);
        assert_eq!(y.layers.hands.len(), N);
        assert_eq!(&y.layers.hands[..], &sim.rec.hands[y.index * N..(y.index + 1) * N]);
    }
}
