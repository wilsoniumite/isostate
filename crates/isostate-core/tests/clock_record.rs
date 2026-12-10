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
    let mut P = default_params();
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

#[test]
fn the_record_says_how_each_idea_came_and_each_uses_rungs_and_quality_by_town() {
    let P = landfall_to(1790);
    assert!(P.abroad.ideas && P.tasks.enabled);
    let res = sim::run_with(&P, default_content(), false, true).unwrap();
    let (st, C) = (&res.state, &res.content);
    // the way: every idea that has come has one, and none has that has not
    for t in 0..C.NT {
        let way = st.tech_way[t];
        if C.tech_known[t] {
            assert_eq!(way, tech::WAY_START, "{}", C.tech_name[t]);
        } else if st.tech_year[t] >= 0 {
            assert!(way == tech::WAY_FOUND || way == tech::WAY_SEA, "{} came in {} with way {way}", C.tech_name[t], st.tech_year[t]);
        } else {
            assert_eq!(way, tech::WAY_NONE, "{} has not come", C.tech_name[t]);
        }
    }
    // and it is the way the news tells
    let (mut sea, mut found) = (0, 0);
    for e in res.events.iter().filter(|e| e.kind == "discovery") {
        let Some(t) = e.tech else { continue };
        if e.title.contains("comes by sea") {
            assert_eq!(st.tech_way[t], tech::WAY_SEA, "{}", e.title);
            sea += 1;
        } else {
            assert_eq!(st.tech_way[t], tech::WAY_FOUND, "{}", e.title);
            found += 1;
        }
    }
    assert!(sea > 0, "no idea came by sea to the colony by 1790 ({found} found on the island)");

    let blob = record::pack(st, C, &res.params, &res.events, &res.rec, "test", false);
    let header = header_of(&blob);
    let (way, shape, dtype) = array(&blob, &header, "tech_way").expect("a tech_way array");
    assert_eq!((way, shape, dtype.as_str()), (&st.tech_way[..], vec![C.NT as u64], "uint8"));
    assert_eq!(header["meta"]["tech_ways"], serde_json::json!(tech::WAYS));

    // the uses: thirteen by town and year, none known by 1790
    let (n_years, T, U) = (res.rec.n_years, res.rec.T, C.tasks.uses.len());
    assert_eq!((U, T), (13, P.T_max));
    assert_eq!(header["task_uses"].as_array().map(|a| a.len()), Some(U));
    let (rungs, shape, dtype) = array(&blob, &header, "use_rungs").expect("a use_rungs array");
    assert_eq!((shape, dtype.as_str()), (vec![n_years as u64, T as u64, U as u64], "uint8"));
    assert!(rungs.iter().all(|&r| r == 0));
    let (quality, shape, dtype) = array(&blob, &header, "use_quality").expect("a use_quality array");
    assert_eq!((shape, dtype.as_str()), (vec![n_years as u64, T as u64, U as u64], "float32"));
    assert!(quality.chunks(4).all(|q| f32::from_le_bytes(q.try_into().unwrap()).is_nan()));
    // a run whose machines for tasks are off keeps none of them
    let mut off = res.params.clone();
    off.tasks.enabled = false;
    assert_eq!(record::kept_uses(C, &off), 0);
}

#[test]
fn a_town_knows_a_use_the_island_has_found_at_the_islands_quality() {
    // a run just started, with two uses' finds set by hand: what the record
    // writes of each town reads the island's find, the town and the switch
    let P = landfall_to(1750);
    let mut sim = sim::start(&P, default_content());
    let C = sim.content.clone();
    let U = C.tasks.uses.len();
    let lorry = C.tasks.uses.iter().position(|u| u.name == "lorry").unwrap();
    let robot = C.tasks.uses.iter().position(|u| u.name == "robot").unwrap();
    let st = &mut sim.st;
    st.tasks.found = vec![-1; U];
    st.tasks.quality = vec![1.0; U];
    for u in [lorry, robot] {
        st.tasks.found[u] = 1800;
        st.tasks.quality[u] = 1.5;
    }
    let town = (0..st.T_max).find(|&t| st.town_active[t]).unwrap();
    let empty = (0..st.T_max).find(|&t| !st.town_active[t]).unwrap();
    assert_eq!(record::use_known(st, &C, &P, town, lorry), (1, 1.5));
    let (r, q) = record::use_known(st, &C, &P, empty, lorry);
    assert!(r == 0 && q.is_nan(), "a town that does not stand knows no use");
    let other = (0..U).find(|&u| u != lorry && u != robot).unwrap();
    let (r, q) = record::use_known(st, &C, &P, town, other);
    assert!(r == 0 && q.is_nan(), "a use not found is known nowhere");
    // the robot stands behind the tending machines' switch, off in the game
    assert!(!P.tasks.tending);
    let (r, q) = record::use_known(st, &C, &P, town, robot);
    assert!(r == 0 && q.is_nan(), "a use behind a switch that is off is known nowhere");
}
