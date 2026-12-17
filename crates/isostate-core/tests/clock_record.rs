//! What the record keeps for the stages of step 4 of the order toward a
//! stable core ("knowledge and the clock", docs/BACKLOG.md), since 10
//! December 2026: how each idea came (`tech_way` in `run.bin`, the names in
//! `meta.tech_ways`), and each use of the machines for tasks by town and
//! year (`use_rungs`, `use_quality`, the uses' names in `task_uses`). Read by
//! no rule: the stage adds to the record alone, and the game's golden test
//! holds that the economy, the books and the news are as they were.
//!
//! The run is landfall's on island 7 to 1790, under the game's rules with six
//! families and ideas by sea (`abroad.ideas`, which the landfall start turns
//! on): ideas come by sea and are found on the island in those years, and no
//! use of the machines for tasks is found before 1901. The checks hold
//! whatever ideas come, so they lean on no one history.
#![allow(non_snake_case)]

use isostate_core::*;

fn landfall_to(end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, "landfall").unwrap();
    P
}

fn header_of(blob: &[u8]) -> serde_json::Value {
    let hlen = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
    serde_json::from_slice(&blob[4..4 + hlen]).unwrap()
}

/// The bytes of a packed record's array `name`, with its shape and type.
fn array<'a>(blob: &'a [u8], header: &serde_json::Value, name: &str) -> Option<(&'a [u8], Vec<u64>, String)> {
    let hlen = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
    let a = header["arrays"].as_array().unwrap().iter().find(|a| a["name"] == name)?;
    let (off, n) = (a["offset"].as_u64().unwrap() as usize, a["nbytes"].as_u64().unwrap() as usize);
    let shape = a["shape"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    Some((&blob[4 + hlen + off..4 + hlen + off + n], shape, a["dtype"].as_str().unwrap().to_string()))
}
