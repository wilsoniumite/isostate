//! Town ground that is kept (`docs/rules/towns.md`): switched
//! off it is the port (tests/golden.rs holds that to the byte); switched on,
//! money is conserved, a run is deterministic, a town keeps the ground it takes
//! and grows from it, the works on its ground stay, a new town is reckoned at
//! its donor's wage, and the record and the live view carry three more layers.
#![allow(non_snake_case)]

use isostate_core::mat::Mat;
use isostate_core::record::{BUILT_YEAR0, RES_UNIT, TOWN_LAYERS};
use isostate_core::towns::{self, TownsParams};
use isostate_core::works::WorksParams;
use isostate_core::*;

/// The port with kept town ground and the life cycle for works switched on:
/// the two are played together, and the first builds on the second.
fn params(seed: u64, n_families: usize, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.n_families = n_families;
    P.end_year = Some(end_year);
    P.works = WorksParams::game();
    P.towns = TownsParams::game();
    P
}

/// The same without kept town ground.
fn without(seed: u64, n_families: usize, end_year: i64) -> Params {
    let mut P = params(seed, n_families, end_year);
    P.towns = TownsParams::default();
    P
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn town_cells(st: &State) -> usize {
    st.urban.iter().filter(|&&u| u).count()
}

/// The names of the arrays in a packed run.
fn arrays(blob: &[u8]) -> Vec<(String, Vec<u64>)> {
    let n = u32::from_le_bytes(blob[..4].try_into().unwrap()) as usize;
    let header: serde_json::Value = serde_json::from_slice(&blob[4..4 + n]).expect("a JSON header");
    header["arrays"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["name"].as_str().unwrap().to_string(), a["shape"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()))
        .collect()
}

#[test]
fn on_in_the_game_and_nothing_kept_when_off() {
    // (until 3 December 2026 this was the port's run, under which it was off)
    assert!(test_params().towns.enabled, "the game's towns keep their ground");
    // the numbers are the same either way, so --set towns.enabled=true measures the game's
    assert_eq!(TownsParams { enabled: false, ..TownsParams::game() }, TownsParams::default());
    // a run with it off never fills the state's tables, and its files have no new layer
    let mut P = test_params();
    P.towns = TownsParams::default();
    P.seed = 3;
    P.end_year = Some(1752);
    let r = sim::run_with(&P, test_content(), false, true).expect("money is conserved");
    let st = &r.state;
    assert!(!towns::kept(st));
    assert!(st.town_built.is_empty() && st.town_room.is_empty() && st.town_ground.is_empty());
    assert!(st.town_peak.is_empty() && st.town_low_years.is_empty() && st.town_ground_rent.is_empty() && st.town_hands_acc.is_empty());
    assert!(r.rec.town_layers.is_empty() && r.rec.town_layer("built").is_none());
    assert!(record::town_layers(st, record::TownBytes::FIRST).is_none());
    let blob = record::pack(st, &r.content, &r.params, &r.events, &r.rec, "port", false);
    let names: Vec<String> = arrays(&blob).into_iter().map(|(n, _)| n).collect();
    assert!(TOWN_LAYERS.iter().all(|l| !names.iter().any(|n| n == l)), "{names:?}");
    assert!(!serde_json::to_string(&r.params).unwrap().contains("\"towns\""), "params.json does not mention it");
}

#[test]
fn the_sums_of_kept_ground() {
    let C = test_content();
    let on = params(7, 0, 1750);
    let tp = &on.towns;
    let y0 = C.start_year;
    // a cell has room for d_new people the year it joins, and fills in toward the ceiling
    assert_eq!(towns::room(&C, &on, 1800, 1800), tp.d_new);
    assert_eq!(towns::ceiling(&C, &on, y0), tp.d_old);
    assert_eq!(towns::ceiling(&C, &on, y0 + 100), tp.d_old + 100.0 * tp.d_old_growth);
    let young = towns::room(&C, &on, 1800, 1790);
    let old = towns::room(&C, &on, 1800, 1700);
    assert!(tp.d_new < young && young < old && old < towns::ceiling(&C, &on, 1800));
    let at_tau = towns::room(&C, &on, y0, y0 - tp.tau as i64);
    assert!((at_tau - (tp.d_new + (tp.d_old - tp.d_new) * (1.0 - (-1.0f64).exp()))).abs() < 1e-9);
    // the same ground holds more people later: the ceiling rises
    assert!(towns::room(&C, &on, 1900, 1700) > towns::room(&C, &on, 1800, 1700));
    // works on a cell leave less room for people
    assert_eq!(towns::room_beside_works(&on, 0.0), 1.0);
    assert!((towns::room_beside_works(&on, 1.0) - tp.works_room).abs() < 1e-12);
    assert!((towns::room_beside_works(&on, 0.5) - (1.0 - 0.5 * (1.0 - tp.works_room))).abs() < 1e-12);
    // open land: one use bidding alone pays its bid on the share the land rule gives it
    let mut bids = Mat::zeros(C.NS, 2);
    assert_eq!(towns::open_rent(&on, &bids, 0.0, 0), 0.0, "nobody bids, nobody pays");
    bids[(0, 0)] = 100.0;
    assert!((towns::open_rent(&on, &bids, 0.0, 0) - 100.0).abs() < 1e-9);
    let shared = towns::open_rent(&on, &bids, 100.0, 0);
    assert!((shared - 50.0).abs() < 1e-9, "wild land bidding as much takes half and pays nothing: {shared}");
    bids[(1, 0)] = 100.0;
    assert!((towns::open_rent(&on, &bids, 0.0, 0) - 100.0).abs() < 1e-9, "two uses at the same bid pay it between them");
    assert_eq!(towns::open_rent(&on, &bids, 0.0, 1), 0.0);
    // under the plough: the farm, the pasture and the wood bid, the pits do not
    let plough = towns::plough_uses(&C);
    assert_eq!(plough.iter().map(|&s| C.sector_name[s].as_str()).collect::<Vec<_>>(), ["farm", "pasture", "forestry"]);
    let coal = C.sector_name.iter().position(|n| n == "coalmine").unwrap();
    bids[(coal, 0)] = 1e6;
    assert!(towns::open_rent(&on, &bids, 0.0, 0) > 1e5, "open land is let to the pit");
    assert!((towns::plough_rent(&on, &bids, 0.0, 0, &plough) - 100.0).abs() < 1e-9, "the plough's rent is not the pit's");
}

#[test]
fn a_town_cell_pays_at_least_the_ploughs_rent() {
    let P = params(7, 0, 1750);
    let C = test_content();
    let s = sim::start(&P, C.clone());
    let st = &s.st;
    let i = (0..st.T_max).find(|&i| st.town_active[i] && st.town_ground[i].len() >= 3).expect("a town");
    // its newest cell: the furthest out, where houses pay least
    let c = *st.town_ground[i].last().unwrap();
    let (pbar, wbar) = (st.pbar.clone(), st.wbar.clone());
    let bids = land::sector_bids(st, &C, &P, &pbar, &wbar);
    let wild = P.land_fixed_cost * wbar[i];
    let plough = towns::plough_uses(&C);
    let farm = C.sector_name.iter().position(|n| n == "farm").unwrap();
    let coal = C.sector_name.iter().position(|n| n == "coalmine").unwrap();
    let after = |bids: &Mat, people: f64| -> State {
        let mut st = st.clone();
        for v in [&mut st.pop[i], &mut st.ind_labor[i], &mut st.urban_pop[i]] {
            *v *= people;
        }
        towns::update_urban(&mut st, &C, &P, C.start_year, &wbar, bids, false);
        st
    };
    let plain = after(&bids, 1.0);
    // coal found under the town is nothing to its households, or to a works there
    let mut dear = bids.clone();
    dear[(coal, c)] = 1e7;
    let pit = after(&dear, 1.0);
    assert_eq!(pit.urban_rent[i].to_bits(), plain.urban_rent[i].to_bits());
    assert_eq!(pit.town_ground_rent[c].to_bits(), plain.town_ground_rent[c].to_bits());
    // good farm land is: the cell pays what the plough would, and the town's bill is that much more
    dear = bids.clone();
    dear[(farm, c)] = 1e7;
    let floor = towns::plough_rent(&P, &dear, wild, c, &plough);
    assert!(floor > 100.0 * plain.town_ground_rent[c]);
    let rich = after(&dear, 1.0);
    assert_eq!(rich.town_ground_rent[c], floor, "a works' yard there displaces the plough");
    let full = rich.urban_pop[i] / rich.town_ground[i].iter().map(|&d| rich.town_room[d]).sum::<f64>();
    assert!(full > 0.9 && full <= 1.0 + 1e-9, "the town fits its ground: {full}");
    assert!(rich.cell_urban_rent[c] > 0.9 * floor * towns::room_beside_works(&P, rich.cell_K_share[c]) * full.min(1.0));
    assert!((rich.urban_rent[i] - plain.urban_rent[i] - (rich.cell_urban_rent[c] - plain.cell_urban_rent[c])).abs() < 1e-6 * rich.urban_rent[i]);
    // in a town that has emptied, the few who stay do not pay the farm rent of ground nobody lives on
    let empty = after(&dear, 0.1);
    assert_eq!(empty.town_ground[i].len(), st.town_ground[i].len(), "the ground is kept");
    assert_eq!(empty.town_ground_rent[c], floor, "and costs a works what it did");
    assert!(empty.cell_urban_rent[c] < 0.15 * rich.cell_urban_rent[c], "{} against {}", empty.cell_urban_rent[c], rich.cell_urban_rent[c]);
    // without the floor the cell pays what its houses do, as under the port's rule
    let mut off = P.clone();
    off.towns.rent_floor = false;
    let mut bare = st.clone();
    towns::update_urban(&mut bare, &C, &off, C.start_year, &wbar, &dear, false);
    assert!(bare.town_ground_rent[c] < 0.01 * floor);
}

#[test]
fn a_town_with_nowhere_to_grow_crowds_the_ground_it_has() {
    let P = params(7, 0, 1750);
    let C = test_content();
    let mut s = sim::start(&P, C.clone());
    let st = &mut s.st;
    let i = (0..st.T_max).find(|&i| st.town_active[i]).expect("a town");
    let n = st.town_ground[i].len();
    let (pbar, wbar) = (st.pbar.clone(), st.wbar.clone());
    // the rest of its market area is lost to it, and its people grow sixfold
    for c in 0..st.N {
        if st.catch[c] == i as i64 && !st.urban[c] {
            st.catch[c] = -1;
        }
    }
    st.pop[i] *= 6.0;
    st.ind_labor[i] *= 6.0;
    for y in 0..8 {
        land::update_land_use(st, &C, &P, C.start_year + y, &pbar, &wbar, false);
    }
    assert_eq!(st.town_ground[i].len(), n, "there is nothing to take");
    let (room, res): (f64, f64) = st.town_ground[i].iter().map(|&c| (st.town_room[c], st.urban_res[c])).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    assert!(st.urban_pop[i] > 4.0 * room, "{} people in room for {room}", st.urban_pop[i]);
    assert!((res - st.urban_pop[i]).abs() < 1e-6 * res, "they all live somewhere");
    // the record's byte for residents stops at its top and does not wrap
    let layers = record::town_layers(st, record::TownBytes::FIRST).expect("kept ground");
    let top = st.town_ground[i].iter().map(|&c| layers[1][c]).max().unwrap();
    assert_eq!(top, 255);
    assert!(st.town_ground[i].iter().all(|&c| st.urban_res[c] / RES_UNIT < 255.0 || layers[1][c] == 255));
}

/// What must hold of kept ground in any year.
fn check_ground(st: &State, C: &Content, P: &Params, year: i64) {
    let N = st.N;
    let mut owner = vec![-1i64; N];
    for i in 0..st.T_max {
        let list = &st.town_ground[i];
        if !st.town_active[i] {
            assert!(list.is_empty());
            continue;
        }
        assert_eq!(list[0], st.town_node[i], "{year}: {}'s first cell is its centre", st.town_name[i]);
        for &c in list {
            assert_eq!(owner[c], -1, "{year}: cell {c} is in two towns");
            owner[c] = i as i64;
            assert_eq!(st.catch[c], i as i64, "{year}: a town's ground is in its market area");
            assert!(st.world.land[c]);
        }
        let res: f64 = list.iter().map(|&c| st.urban_res[c]).sum();
        let room: f64 = list.iter().map(|&c| st.town_room[c]).sum();
        if room >= 1.0 {
            assert!((res - st.urban_pop[i]).abs() < 1e-6 * st.urban_pop[i].max(1.0), "{year}: every town person lives on a cell");
        }
        let bill: f64 = list.iter().map(|&c| st.cell_urban_rent[c]).sum();
        assert!((bill - st.urban_rent[i]).abs() < 1e-9 * bill.max(1.0), "{year}: the town's bill is its cells' rents");
    }
    for c in 0..N {
        assert_eq!(st.urban[c], owner[c] >= 0, "{year}: cell {c}");
        if st.urban[c] {
            assert!(st.town_built[c] > 1500 && st.town_built[c] <= year, "{year}: cell {c} built {}", st.town_built[c]);
            // (the works' share has moved on since the room was reckoned, so only the bounds are checked)
            let clear = towns::room(C, P, year, st.town_built[c]);
            assert!(st.town_room[c] <= clear + 1e-9 && st.town_room[c] >= P.towns.works_room * clear - 1e-9);
            assert!(st.land_use[c] == st.uses.urban);
            assert!(st.town_ground_rent[c] >= 0.0 && st.land_rent_only[c] == st.town_ground_rent[c]);
            assert!(st.cell_urban_rent[c] <= st.town_ground_rent[c] + 1e-9, "works on the cell pay for their part themselves");
        } else {
            assert_eq!((st.town_built[c], st.town_room[c], st.urban_res[c]), (0, 0.0, 0.0));
        }
    }
}

#[test]
fn a_long_deep_decline_gives_ground_up_one_cell_a_year() {
    let P = params(7, 0, 1750);
    let C = test_content();
    let mut s = sim::start(&P, C.clone());
    let st = &mut s.st;
    let i = (0..st.T_max).find(|&i| st.town_active[i]).expect("a town");
    let n = st.town_ground[i].len();
    let (pbar, wbar) = (st.pbar.clone(), st.wbar.clone());
    // the town loses half its people and its works' hands
    st.pop[i] *= 0.5;
    st.ind_labor[i] *= 0.5;
    let mut year = C.start_year;
    for k in 0..isostate_core::towns::DECLINE_YEARS {
        // smoothing takes a year or two to show the fall, so it holds a little longer than the count says
        land::update_land_use(st, &C, &P, year, &pbar, &wbar, false);
        year += 1;
        assert_eq!(st.town_ground[i].len(), n, "year {k}: the ground is kept through the first {} lean years", isostate_core::towns::DECLINE_YEARS);
    }
    let mut sizes = Vec::new();
    for _ in 0..6 {
        land::update_land_use(st, &C, &P, year, &pbar, &wbar, false);
        year += 1;
        sizes.push(st.town_ground[i].len());
    }
    assert!(sizes[5] < n, "after the lean years it lets ground go: {sizes:?}");
    assert!(sizes.windows(2).all(|w| w[0] <= w[1] + 1), "one cell a year at the most: {sizes:?}");
    assert_eq!(st.town_ground[i][0], st.town_node[i], "and never its centre");
    // it stops when the people it has are no longer far under the most its ground has held
    for _ in 0..40 {
        land::update_land_use(st, &C, &P, year, &pbar, &wbar, false);
        year += 1;
    }
    let settled = st.town_ground[i].len();
    assert!(settled >= n / 3 && settled < n, "{settled} of {n} cells are left");
    // a town that only stands still gives nothing up, however much its old ground fills in
    let mut s = sim::start(&P, C.clone());
    let st = &mut s.st;
    for y in 0..60 {
        land::update_land_use(st, &C, &P, C.start_year + y, &pbar, &wbar, false);
    }
    assert!(st.town_ground[i].len() >= n);
}

#[test]
fn the_record_and_the_live_view_carry_the_three_layers() {
    let P = params(3, 6, 1756);
    let C = test_content();
    let mut s = sim::start(&P, C.clone());
    let stat = live_static(&s.st, &C);
    assert_eq!(stat.layers.len(), 12);
    assert_eq!(&stat.layers[9..], &TOWN_LAYERS.map(|l| l.to_string()));
    let mut cursor = LiveCursor::new(&C);
    let N = s.st.N;
    while s.year <= s.end_year {
        sim::run_year(&mut s).expect("money is conserved");
        let y = live_year(&mut cursor, &s.st, &s.content, &s.params, &s.events);
        let st = &s.st;
        let (built, res, works) = (y.layers.built.expect("built"), y.layers.res.expect("res"), y.layers.works.expect("works"));
        for c in 0..N {
            assert_eq!(built[c] > 0, st.urban[c]);
            if st.urban[c] {
                assert_eq!(built[c] as i64 + BUILT_YEAR0, st.town_built[c], "{}: cell {c}", y.year);
                // (a run to 1900 keeps the first layout: single years and eights)
                assert!((res[c] as f64 * RES_UNIT - st.urban_res[c]).abs() <= RES_UNIT / 2.0 + 1e-9);
            } else {
                assert_eq!(res[c], 0);
            }
            assert!((works[c] as f64 / 255.0 - st.cell_K_share[c].min(1.0)).abs() <= 0.5 / 255.0 + 1e-9);
        }
        // the same bytes as the record keeps for run.bin
        for (name, live) in TOWN_LAYERS.iter().zip([&built, &res, &works]) {
            assert_eq!(&live[..], &s.rec.town_layer(name).unwrap()[y.index * N..(y.index + 1) * N]);
        }
        assert!(works.iter().zip(&built).any(|(&w, &b)| w > 0 && b > 0), "works on town ground show in both");
    }
    let r = sim::finish(s);
    let blob = record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "towns", false);
    let arrs = arrays(&blob);
    for l in TOWN_LAYERS {
        let (_, shape) = arrs.iter().find(|(n, _)| n == l).unwrap_or_else(|| panic!("no array {l}"));
        assert_eq!(shape, &vec![r.rec.n_years as u64, N as u64]);
    }
    // the comparison scenario shown in charts only keeps no map layers, these included
    let lite = record::pack(&r.state, &r.content, &r.params, &r.events, &r.rec, "towns", true);
    assert!(arrays(&lite).iter().all(|(n, _)| !TOWN_LAYERS.contains(&n.as_str())));
    // a run to 1900 keeps the first layout, and its file says nothing of it
    assert_eq!(r.rec.town_bytes, record::TownBytes::FIRST);
    assert!(r.rec.rent_scale.is_empty() && arrs.iter().all(|(n, _)| n != "rent_scale"));
}

/// longrun (docs/rules/longrun.md, "The record past 1900"): a record that runs
/// past 1900 packs `built` in steps of two years and `res` in sixteens, and one
/// to 1900 packs them as it always has.
#[test]
fn a_record_past_1900_packs_its_towns_in_two_year_steps() {
    use record::TownBytes;
    assert_eq!(TownBytes::of(1900), TownBytes::FIRST);
    assert_eq!(TownBytes::of(BUILT_YEAR0 + 255), TownBytes::FIRST);
    assert_eq!(TownBytes::of(1901), TownBytes::SECOND);
    assert_eq!(TownBytes::of(2050), TownBytes::SECOND);
    // a record made before the layout had a number reads as the first
    assert_eq!(TownBytes::default().built_step(), 1);
    assert_eq!(TownBytes::default().res_unit(), RES_UNIT);
    for year in 1750..=1900 {
        // the first layout is the old arithmetic, to the byte
        let first = TownBytes::FIRST;
        assert_eq!(first.built_byte(year), (year - BUILT_YEAR0).clamp(1, 255) as u8);
        assert_eq!(first.built_year(first.built_byte(year)), Some(year));
    }
    let second = TownBytes::SECOND;
    let mut last = 0;
    for year in 1750..=2155 {
        let b = second.built_byte(year);
        let back = second.built_year(b).unwrap();
        assert!(back <= year && year - back < 2, "{year} read back as {back}");
        assert!(b >= last, "the bytes keep the years' order");
        last = b;
    }
    assert_eq!(second.built_year(0), None);
    assert_eq!(second.res_unit(), 16.0);
    assert_eq!(second.res_byte(4_080.0), 255);
    assert_eq!(second.res_byte(10_000.0), 255);
    assert_eq!(second.res_byte(2_040.0), 128);
    assert_eq!(TownBytes::FIRST.res_byte(2_040.0), 255);
}

/// A record past 2155 (since 10 December 2026) packs `built` in steps as long
/// as its end year needs, so that no year it plays is past the byte's end: a
/// run of a thousand years from 1750, to 2749, in steps of five.
#[test]
fn a_record_of_a_thousand_years_packs_every_year_it_plays() {
    use record::TownBytes;
    assert_eq!(TownBytes::of(BUILT_YEAR0 + 2 * 255), TownBytes::SECOND);
    assert_eq!(TownBytes::of(BUILT_YEAR0 + 2 * 255 + 1).built_step(), 3);
    for end in [2156, 2410, 2411, 2749, 5000, 20_000] {
        let tb = TownBytes::of(end);
        let step = tb.built_step();
        assert!(tb.second() && step > 2 && BUILT_YEAR0 + 255 * step >= end && BUILT_YEAR0 + 255 * (step - 1) < end, "{end}: step {step}");
        let mut last = 0;
        for year in 1750..=end {
            let b = tb.built_byte(year);
            let back = tb.built_year(b).unwrap();
            assert!(back <= year && year - back < step, "{end}: {year} read back as {back}");
            assert!(b >= last, "the bytes keep the years' order");
            last = b;
        }
    }
    assert_eq!(TownBytes::of(2749).built_step(), 5);
}
