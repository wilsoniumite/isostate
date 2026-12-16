//! What each way of carrying costs, read from history (docs/rules/modes.md,
//! `carting.sourced`): off, the cost graph is the port's to the bit; on, the
//! river, the sea, the harbour, the canal and the wharf stand to the road
//! wagon as they stood in 1830, and the graph lays them where the port's were.
#![allow(non_snake_case)]

use isostate_core::landcells::generate_land;
use isostate_core::landform::LandParams;
use isostate_core::transport::{self as tr, Carry, CARRY};
use isostate_core::*;

#[test]
fn off_it_is_the_port_s_and_the_canals_own() {
    // on in the game's rules since 11 December 2026, off by its struct's default
    let mut P = default_params();
    assert!(P.carting.sourced && !carting::CartingParams::default().sourced);
    P.carting.sourced = false;
    P.canals.cost = 0.2;
    P.canals.wharf = 0.5;
    let c = carting::carry(&P);
    assert_eq!((c.river, c.sea, c.port), (tr::RIVER_COST, tr::SEA_COST, tr::PORT_COST));
    assert_eq!((c.canal, c.wharf), (0.2, 0.5));
    // the station is the wharf's charge, as it always was
    assert_eq!(haulage::station(&P), 0.5);
    // and a run's parameters do not mention the switch while it is off
    assert!(!serde_json::to_string(&P.carting).unwrap().contains("sourced"));
    // and a run's parameters written before it are read back with it off
    let old: carting::CartingParams = serde_json::from_str(r#"{"enabled":true,"labor":1.0,"max_share":0.5,"adjust":0.25}"#).unwrap();
    assert!(!old.sourced);
}

#[test]
fn on_the_ways_stand_to_the_wagon_as_in_1830() {
    let mut P = default_params();
    P.carting.sourced = true;
    let c = carting::carry(&P);
    assert_eq!(c, Carry::sourced());
    // the turnpike on lowland, 0.3 a step, is the wagon at 7.5d a ton-mile
    let road = tr::TERRAIN_COST[1] * tr::ROAD_MULT[3];
    let near = |a: f64, b: f64| (a - b).abs() < 1e-3 * b;
    assert!(near(c.river / road, 2.0 / 7.5) && c.canal == c.river, "inland water, tolls paid, at 2d: {c:?}");
    assert!(near(c.sea / road, 0.168 / 7.5), "the coasting trade at 0.168d: {c:?}");
    // a ton's fees in pence, over the wagon's pence for a step of 2 km
    let step_pence = 7.5 * 2.0 / 1.609_344;
    assert!(near(c.port / road, 22.9 / step_pence) && near(c.wharf / road, 13.9 / step_pence), "{c:?}");
    // the sea is the cheapest way there is, cheaper a step than the railway
    assert!(c.sea < tr::RAIL_COST && tr::RAIL_COST < c.canal && c.canal < road);
    // canals.cost no longer counts
    P.canals.cost = 9.0;
    assert_eq!(carting::carry(&P).canal, c.canal);
}

#[test]
fn the_graph_lays_the_carry_where_the_port_s_numbers_were() {
    let w = generate_land(8, 120, 84, 6, &LandParams::test_island());
    let N = w.W * w.H;
    let none = vec![0u8; N];
    let cover = vec![0.0; N];
    // a harbour at every coastal cell
    let ports: Vec<bool> = (0..N).map(|c| w.coast[c]).collect();
    let port = tr::build_graph_trains(&w, &none, &none, &ports, &cover, &tr::ROAD_MULT, None);
    let same = tr::build_graph_carried(&w, &none, &none, &ports, &cover, &tr::ROAD_MULT, None, &CARRY);
    assert_eq!(port.w, same.w, "with the port's carry the graph is the port's, edge for edge");
    assert_eq!(port.river, tr::RIVER_COST);
    let s = Carry::sourced();
    let g = tr::build_graph_carried(&w, &none, &none, &ports, &cover, &tr::ROAD_MULT, None, &s);
    assert_eq!(g.river, s.river);
    let lf = w.landform.as_ref().unwrap();
    let (mut sea, mut harbours, mut river) = (0, 0, 0);
    for a in 0..N {
        for k in 0..8 {
            let Some(b) = tr::neighbour(w.H, w.W, a, k) else { continue };
            let e = a * 8 + k;
            if lf.is_wild(a) || lf.is_wild(b) {
                continue;
            }
            if !w.land[a] && !w.land[b] && lf.lake[a] == lf.lake[b] {
                assert_eq!(g.w[e], (s.sea * tr::step_len(k)).max(1e-3));
                sea += 1;
            } else if w.land[a] != w.land[b] && ports[if w.land[a] { a } else { b }] && !lf.lake[if w.land[a] { b } else { a }] {
                assert!(g.w[e] <= s.port + 1e-12);
                harbours += 1;
            } else if w.land[a] && w.land[b] && w.navigable[a] && w.navigable[b] {
                assert!(g.w[e] <= s.river * tr::step_len(k) + 1e-12 && port.w[e] <= tr::RIVER_COST * tr::step_len(k) + 1e-12);
                river += 1;
            }
        }
    }
    assert!(sea > 0 && harbours > 0 && river > 0, "the island has sea {sea}, harbours {harbours} and river {river}");
}

#[test]
fn on_a_ship_loads_at_any_shore_for_a_landing() {
    // the Tyne's keels of 1829: £6 0s 8d (1,448d) for 47 London chaldrons of
    // 2,860 lb (25 cwt 2 qrs 4 lb, the average of 83 cargoes), in tons of 2,240 lb
    let tyne: f64 = 1448.0 / (47.0 * 2860.0 / 2240.0);
    assert!((tyne - 24.1).abs() < 0.05, "{tyne}d a ton");
    let s = Carry::sourced();
    let road = tr::TERRAIN_COST[1] * tr::ROAD_MULT[3];
    let step_pence = 7.5 * 2.0 / 1.609_344;
    assert!((s.beach / road - 24.1 / step_pence).abs() < 1e-9, "{s:?}");
    // a landing costs a little more than a harbour, and a fifth of the old beach
    assert!(s.port < s.beach && s.beach < 1.1 * s.port && s.beach < tr::BEACH_COST / 5.0, "{s:?}");
    assert_eq!(s.bar, 2.0 * s.beach, "the bar: off the boat, and on to the ship again");
    // off, the beach and the bar are the old 4.0
    assert_eq!((CARRY.beach, CARRY.bar), (tr::BEACH_COST, tr::BEACH_COST));

    // an island with no harbour at all: every edge between land and the sea is a landing
    let w = generate_land(8, 120, 84, 6, &LandParams::test_island());
    let N = w.W * w.H;
    let none = vec![0u8; N];
    let cover = vec![0.0; N];
    let ports = vec![false; N];
    let off = tr::build_graph_carried(&w, &none, &none, &ports, &cover, &tr::ROAD_MULT, None, &CARRY);
    let on = tr::build_graph_carried(&w, &none, &none, &ports, &cover, &tr::ROAD_MULT, None, &s);
    let lf = w.landform.as_ref().unwrap();
    let mut landings = 0;
    for a in 0..N {
        for k in 0..8 {
            let Some(b) = tr::neighbour(w.H, w.W, a, k) else { continue };
            if lf.is_wild(a) || lf.is_wild(b) || w.land[a] == w.land[b] {
                continue;
            }
            let (land, water) = if w.land[a] { (a, b) } else { (b, a) };
            // (a river into a lake, and a tideway's mouth, are dearer than neither)
            if lf.lake[water] || (lf.estuary[land] && w.navigable[land]) {
                continue;
            }
            let e = a * 8 + k;
            assert_eq!(off.w[e], tr::BEACH_COST);
            assert_eq!(on.w[e], s.beach);
            landings += 1;
        }
    }
    assert!(landings > 50, "the island has {landings} landings");
}

/// A journey on the water takes the time it took before (docs/rules/modes.md,
/// "Why the colony moves"): history's rates are money a ton, and the far
/// cost's journeys (`far::journey_paths`) weigh each step by river, at sea or
/// by canal by the port's cost over the graph's. Played at landfall on planet
/// 7 for a year (planet 3 until 14 December 2026: on the planet with the
/// lowland, planet 3's landfall harbour lies on a delta, and 2 of its 4,942
/// squares are reached by ground alone; on planet 7, 826 of 6,126), before the motor, with the switch on (and the far cost, as
/// the game has it): a square reached by ground alone is reached in its
/// carting path's units, and a square reached over the water later than its
/// path, never sooner. Off, the journey is the carting's path to the bit
/// (tests/far_cost.rs).
#[test]
fn on_a_journey_on_the_water_takes_the_time_it_took() {
    let mut P = default_params();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(1752);
    landfall::set_start(&mut P, "landfall").unwrap();
    P.carting.sourced = true;
    assert!(P.people.far_cost);
    let mut sim = sim::start(&P, default_content());
    sim.check_money = true;
    for month in 0..12 {
        sim::run_month(&mut sim, month).unwrap();
    }
    sim::end_year(&mut sim);
    let st = &sim.st;
    let (W, w) = (st.world.W, &st.world);
    let (was, now) = (carting::port_carry(&sim.params), carting::carry(&sim.params));
    assert!(was.sea > 30.0 * now.sea && was.river > now.river && was.canal > now.canal, "{was:?} {now:?}");
    let (mut by_ground, mut by_water) = (0, 0);
    for c in (0..st.N).filter(|&c| w.land[c] && st.catch[c] >= 0 && st.far.walk.get(c).is_some_and(|v| v.is_finite())) {
        let (walk, d) = (st.far.walk[c], st.dcatch[c]);
        assert!(walk >= d - 1e-9 * d.max(1.0), "square {c}: a journey of {walk} on a path of {d}");
        // the path back to the town: every step between neighbouring land squares, off the rivers
        let t = st.catch[c] as usize;
        let (mut n, mut ground) = (c, true);
        while st.pred[t][n] >= 0 {
            let p = st.pred[t][n] as usize;
            let beside = (n / W).abs_diff(p / W) <= 1 && (n % W).abs_diff(p % W) <= 1;
            ground &= beside && w.land[p] && w.land[n] && !(w.navigable[p] && w.navigable[n]);
            n = p;
        }
        if ground {
            assert!((walk - d).abs() <= 1e-9 * d.max(1.0), "square {c} by ground: a journey of {walk} on a path of {d}");
            by_ground += 1;
        } else if walk > 1.5 * d {
            by_water += 1;
        }
    }
    assert!(by_ground > 500 && by_water > 20, "{by_ground} squares by ground, {by_water} by water and slower");
}
