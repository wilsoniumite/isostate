//! The three starts (`docs/rules/landfall.md`), births that answer to free land
//! and hamlets (`docs/rules/frontier.md`), and settlers from abroad
//! (`docs/rules/immigration.md`).
//!
//! Half settled is the game's start since 20 December 2026: the settled
//! island's towns on one half of its land, with the frontier's rules. The
//! settled island is what every run had before: the word "settled" turns the
//! three rules off. Landfall is
//! the same island with one town in a corner. The runs here are played under
//! the game's rules with `--start landfall`, with each rule
//! named by its switch where a case depends on it.
#![allow(non_snake_case)]

use isostate_core::*;

/// The game's rules on island `seed` to `end_year`, at landfall.
fn landfall_params(seed: u64, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.end_year = Some(end_year);
    landfall::set_start(&mut P, "landfall").unwrap();
    P
}

#[test]
fn the_settled_island_is_the_game_as_it_was() {
    // the game's start is half settled since 20 December 2026, with the frontier's rules and no
    // settlers by sea; the word "half" changes nothing
    let H = test_params();
    assert!(H.start.half && !H.start.landfall && H.frontier.enabled && H.frontier.hamlets && H.frontier.claimed && !H.immigration.enabled);
    let mut Q = test_params();
    landfall::set_start(&mut Q, "half").unwrap();
    assert_eq!(Q, H);
    // the word "settled" takes the island settled whole, none of the three rules on, and none
    // of them written out
    let mut P = test_params();
    landfall::set_start(&mut P, "settled").unwrap();
    assert!(!P.start.half && !P.start.landfall && !P.frontier.enabled && !P.frontier.hamlets && !P.immigration.enabled);
    let json = serde_json::to_string(&P).unwrap();
    for word in ["\"start\"", "\"frontier\"", "\"immigration\""] {
        assert!(!json.contains(word), "{word} is written out while it is off");
    }
    // a word that is not a start is refused
    assert!(landfall::set_start(&mut P, "colony").unwrap_err().contains("the starts are half, settled, landfall"));
    // the hands' rule is one for both starts: landfall's guard of 1.06 went once carriage
    // and pits were mended (docs/rules/landfall.md, "The trap")
    let mut L = test_params();
    landfall::set_start(&mut L, "landfall").unwrap();
    assert!(!L.start.half);
    // with hamlets off the founding asks what the people's rule asks
    assert_eq!(frontier::founding_needs(&P, 1.0), (P.people.found_people, P.people.donor_max));
}

/// Half settled (the big-region piece, 20 December 2026): the settled island, its towns on the
/// old country's half of the land alone, as full as England (since 21 December 2026), and that half's land taken.
#[test]
fn half_settled_is_the_settled_island_on_one_half_of_its_land() {
    let P = test_params();
    assert!(P.start.half);
    let settled = landcells::generate_land(P.seed, P.W, P.H, P.n_towns, &P.land);
    let mut world = settled.clone();
    let (old, share) = landfall::halve(&mut world);
    // the same island
    assert_eq!(world.land, settled.land);
    assert_eq!(world.fertility, settled.fertility);
    // half the land inside the frontier's ring, and nothing else
    let lf = settled.landform.as_deref().unwrap();
    let open = (0..settled.land.len()).filter(|&c| settled.land[c] && !lf.is_wild(c)).count();
    let n_old = old.iter().filter(|&&o| o).count();
    assert!(2 * n_old >= open && 2 * n_old <= open + 2, "{n_old} of {open}");
    assert!((0..old.len()).all(|c| !old[c] || (settled.land[c] && !lf.is_wild(c))));
    // its towns are the settled island's on that half, some and not all
    let kept: Vec<usize> = settled.town_sites.iter().copied().filter(|&c| old[c]).collect();
    assert_eq!(world.town_sites, kept);
    assert!(!kept.is_empty() && kept.len() < settled.town_sites.len(), "{} of {}", kept.len(), settled.town_sites.len());
    assert!(share > 0.0 && share < 1.0);
    // a game begins with the old country as full as England (`start.density`, since 21 December
    // 2026: before then each kept town had the people it has on the settled island), shared among
    // its towns as the settled island shares its people, and the old country's land taken
    let C = test_content();
    let (st, _) = sim::init_state(&P, &C);
    let mut S = P.clone();
    landfall::set_start(&mut S, "settled").unwrap();
    let (ss, _) = sim::init_state(&S, &C);
    let all: f64 = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.pop[t]).sum();
    let want = P.start.density * landfall::SQUARE_KM2 * n_old as f64;
    assert!((all - want).abs() < 1e-9 * want, "{all} people against {want}");
    assert!((P.start.density - landfall::ENGLAND_1751).abs() < 1e-12);
    let kept_settled: f64 = (0..ss.T_max).filter(|&u| ss.town_active[u] && old[ss.town_node[u]]).map(|u| ss.pop[u]).sum();
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        let u = (0..ss.T_max).find(|&u| ss.town_active[u] && ss.town_node[u] == st.town_node[t]).expect("a settled town");
        assert!((st.pop[t] / all - ss.pop[u] / kept_settled).abs() < 1e-9, "{} of {all} against {} of {kept_settled}", st.pop[t], ss.pop[u]);
    }
    // and before then, with no density, the kept towns' share of `pop0`: a start of a game saved then,
    // whose parameters name no density and read back with none
    let mut said: serde_json::Value = serde_json::to_value(&P).unwrap();
    said["start"].as_object_mut().unwrap().remove("density");
    let O: isostate_core::params::Params = serde_json::from_value(said).unwrap();
    assert_eq!(O.start.density, 0.0);
    assert!(isostate_core::island::Island::read(&O).density.is_none());
    let (so, _) = sim::init_state(&O, &C);
    for t in (0..so.T_max).filter(|&t| so.town_active[t]) {
        let u = (0..ss.T_max).find(|&u| ss.town_active[u] && ss.town_node[u] == so.town_node[t]).expect("a settled town");
        assert!((so.pop[t] - ss.pop[u]).abs() < 1e-9 * ss.pop[u], "{} against {}", so.pop[t], ss.pop[u]);
    }
    assert!((0..st.N).all(|c| st.frontier.claimed[c] == if old[c] { P.frontier.full } else { 0.0 }));
}

#[test]
fn landfall_is_one_harbour_in_a_corner_of_the_same_island() {
    // islands 2, 4 and 7 (1, 4 and 7 until 14 December 2026: on the planets with the lowland,
    // planet 1's area has no coast near any corner of its land, which reaches every edge of the
    // map, and the harbour nearest a corner is its bay's, at 43, 45 of 0..83, 0..119; so is
    // planet 3's, at 39, 100. The rule finds the harbour nearest a corner, as it says. On the
    // larger region, since 20 December 2026, planet 2's land reaches every edge of the map but
    // one and its harbour nearest a corner is a bay's, at 50, 41 of 9..119, 0..167: so the
    // planets 1 to 8 are read, and most must have the harbour near a corner)
    let mut near = Vec::new();
    for seed in 1..=8 {
        let mut P = test_params();
        P.seed = seed;
        let settled = landcells::generate_land(P.seed, P.W, P.H, P.n_towns, &P.land);
        let mut world = settled.clone();
        landfall::settle(&mut world);
        // the same island: land, heights and soils as the makers left them
        assert_eq!(world.land, settled.land);
        assert_eq!(world.fertility, settled.fertility);
        assert_eq!(world.coast, settled.coast);
        // one town, on the coast, within a quarter of the land's box of one of its corners
        assert_eq!(world.town_sites.len(), 1);
        let c = world.town_sites[0];
        assert!(world.land[c] && world.coast[c], "island {seed}: the landfall is a harbour");
        let W = world.W;
        let (xs, ys): (Vec<usize>, Vec<usize>) = (0..world.land.len()).filter(|&i| world.land[i]).map(|i| (i % W, i / W)).unzip();
        let (x0, x1, y0, y1) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap(), *ys.iter().min().unwrap(), *ys.iter().max().unwrap());
        let (x, y) = (c % W, c / W);
        let near_x = x - x0 < (x1 - x0) / 4 || x1 - x < (x1 - x0) / 4;
        let near_y = y - y0 < (y1 - y0) / 3 || y1 - y < (y1 - y0) / 3;
        near.push((seed, near_x && near_y, format!("{x}, {y} of {x0}..{x1}, {y0}..{y1}")));
        // the woods are thinned round that town alone: far from it they stand as the makers grew them
        let far = (0..world.land.len()).filter(|&i| world.land[i] && ((i % W) as f64 - x as f64).hypot((i / W) as f64 - y as f64) > 60.0).collect::<Vec<_>>();
        assert!(far.iter().all(|&i| (world.forest0[i] - world.forest_pot[i]).abs() < 0.01 * world.forest_pot[i].max(1e-9)));
    }
    assert!(near.iter().filter(|n| n.1).count() >= 5, "the landfalls near a corner of their land: {near:?}");
}

#[test]
fn a_landfall_run_settles_its_people_and_its_settlers_by_age() {
    // played under --start landfall: births that answer to free land (frontier.enabled),
    // hamlets (frontier.hamlets) and settlers (immigration.enabled)
    let P = landfall_params(7, 1765);
    assert!(P.frontier.enabled && P.frontier.hamlets && P.immigration.enabled);
    let mut sim = sim::start(&P, test_content());
    let act0: Vec<usize> = (0..sim.st.T_max).filter(|&t| sim.st.town_active[t]).collect();
    assert_eq!(act0.len(), 1, "one town at the start");
    assert!((sim.st.pop[act0[0]] - P.start.people).abs() < 1e-6 * P.start.people);
    let mut years = 0;
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).expect("the money check holds");
        years += 1;
        let st = &sim.st;
        // the ages are reckoned with the settlers in them, and add up to the people
        let people: f64 = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.pop[t]).sum();
        let rows: f64 = (0..st.ages.len()).map(|t| st.ages.row(t).unwrap().iter().sum::<f64>()).sum();
        assert!((rows - people).abs() < 1e-6 * people, "{}: the ages hold {rows}, the towns {people}", sim.year - 1);
        assert!(st.frontier.free.iter().chain(&st.frontier.lifted).all(|&f| (0.0..=1.0).contains(&f)));
    }
    assert_eq!(years, 16);
    let st = &sim.st;
    // settlers came, and were counted by age as young adults more than births would be
    assert!(st.immigration.total > 1000.0, "settlers {}", st.immigration.total);
    assert!(sim.events.iter().any(|e| e.kind == "settlers"), "the first ship is news");
    // a second town founded within the first fifteen years is no longer asked (20 December 2026):
    // on the larger region planet 7's landing founds none by 1765 on the tests' thirty goods,
    // where on the game's it founds its second town in 1751; any it founds is at a hamlet's size
    assert!(st.pp_foundings.iter().all(|f| f.people >= P.frontier.hamlet_people), "{:?}", st.pp_foundings);
    // and the people grew faster than births alone at the island's ceiling could make them
    let people: f64 = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.pop[t]).sum();
    assert!(people > P.start.people * (1.016f64).powi(16), "{people}");
}

#[test]
fn landfall_carts_at_prices_from_1750() {
    // the setting comes with the start, and only with it; the sweep's word puts it back
    let mut P = landfall_params(7, 1770);
    assert_eq!((P.longrun.freight_from, test_params().longrun.freight_from), (1750, 1900));
    assert_eq!(params::set_field(&P, "longrun.freight_from", &params::parse_value("1900")).unwrap().longrun.freight_from, 1900);
    // played under --start landfall (frontier.enabled, frontier.hamlets, immigration.enabled),
    // once with the freight on prices from 1750 and
    // once from 1900: the colony's prices fall as its people outgrow its money, and so does
    // its carriage, with fewer of its hands on the road (to 1770: the merchants' debt of the
    // first years lifts the colony's prices to about 1760 before they fall)
    assert!(P.frontier.enabled && P.immigration.enabled);
    let mut seen = Vec::new();
    for from in [1750, 1900] {
        P.longrun.freight_from = from;
        let mut sim = sim::start(&P, test_content());
        while sim.year <= sim.end_year {
            sim::run_year(&mut sim).expect("the money check holds");
        }
        let st = &sim.st;
        let works: f64 = (0..st.F_count).filter(|&k| st.f_alive[k]).map(|k| st.f_labor[k]).sum();
        let (land, carts): (f64, f64) = (st.ex_labor.iter().sum(), st.carters.iter().sum());
        seen.push((longrun::freight(st, &P) / P.freight, carts / (works + land + carts)));
    }
    let ((rate_1750, carts_1750), (rate_1900, carts_1900)) = (seen[0], seen[1]);
    assert_eq!(rate_1900, 1.0, "before 1900 the freight is the constant");
    // (under 0.7 until 21 December 2026; 0.78 with a made good at the cost of the last way needed,
    // docs/rules/prices.md: the colony's prices fall less far by 1770)
    assert!(rate_1750 < 0.9, "the colony's freight in 1770 is {rate_1750} of 1750's");
    assert!(carts_1750 < carts_1900, "carters over all hands: {carts_1750} on prices, {carts_1900} in coins");
}

#[test]
fn with_immigration_off_nobody_comes() {
    // landfall with immigration.enabled off: the same start, nobody arrives
    let mut P = landfall_params(7, 1754);
    P.immigration.enabled = false;
    let r = sim::run_with(&P, test_content(), false, true).unwrap();
    assert_eq!(r.state.immigration.total, 0.0);
    assert!(r.state.immigration.years.is_empty());
    assert!(!r.events.iter().any(|e| e.kind == "settlers"));
}

#[test]
fn land_once_taken_stays_taken_until_it_goes_wild() {
    // the landfall start's frontier with land taken kept (frontier.enabled, frontier.claimed),
    // on the island as it stands in 1750: the first town's land is given hands by hand
    let P = landfall_params(7, 1750);
    assert!(P.frontier.enabled && P.frontier.claimed);
    let mut sim = sim::start(&P, test_content());
    let st = &mut sim.st;
    let t0 = (0..st.T_max).find(|&t| st.town_active[t]).unwrap();
    let land: Vec<usize> = (0..st.N).filter(|&c| st.catch[c] == t0 as i64).collect();
    let free_of = |st: &mut State, P: &Params| {
        frontier::year(st, P).unwrap();
        st.frontier.free[t0]
    };
    // every cell of its market area farmed by ten hands: none of its land is free
    for &c in &land {
        st.cell_labor[c] = P.frontier.full;
        st.land_use[c] = land::USE_SECTOR0;
    }
    assert_eq!(free_of(st, &P), 0.0);
    // the machines take the hands away: the land stays taken, where without the switch it is free again
    for &c in &land {
        st.cell_labor[c] = 0.0;
    }
    assert_eq!(free_of(st, &P), 0.0);
    let mut off = P.clone();
    off.frontier.claimed = false;
    assert_eq!(frontier::free_shares(st, &off)[t0], 1.0);
    // and the same land counts as taken for a hamlet's district
    assert_eq!(frontier::district_free(st, &P, land.iter().copied()), 0.0);
    // only land gone back to the wild is forgotten, its hands halving in a generation
    for &c in &land {
        st.land_use[c] = land::USE_WILD;
    }
    for _ in 0..P.frontier.left_half_life as usize {
        free_of(st, &P);
    }
    let half = frontier::free_shares(st, &P)[t0];
    assert!((half - 0.5).abs() < 1e-9, "after {} years wild the land is half free: {half}", P.frontier.left_half_life);
}

#[test]
fn no_settlers_to_a_hungry_port() {
    // the landfall start's settlers (immigration.enabled, immigration.shun_hungry) to its one
    // port, given a living twice abroad's, in years set by hand
    let P = landfall_params(7, 1750);
    assert!(P.immigration.enabled && P.immigration.shun_hungry);
    let mut sim = sim::start(&P, test_content());
    let st = &mut sim.st;
    let T = st.T_max;
    let port = (0..T).find(|&t| st.town_active[t]).unwrap();
    let y = vec![2.0 * immigration::abroad(&P, 1760); T];
    let came = |st: &mut State, P: &Params, year: i64, food: f64| {
        st.food_min_acc[port] = food;
        let mut g = vec![0.0; T];
        immigration::year(st, P, &y, year, &mut g, &mut Vec::new());
        st.immigration.came[port]
    };
    // fed, settlers come; hungry (under the famine line), nobody, that year and the four after
    assert!(came(st, &P, 1760, 1.0) > 0.0);
    assert_eq!(came(st, &P, 1761, 0.5), 0.0);
    for year in 1762..=1765 {
        assert_eq!(came(st, &P, year, 1.0), 0.0, "{year}");
    }
    assert!(came(st, &P, 1766, 1.0) > 0.0);
    assert_eq!(st.immigration.shunned, vec![(1760, 0), (1761, 1), (1762, 1), (1763, 1), (1764, 1), (1765, 1), (1766, 0)]);
    // short of food but above the famine line is not hungry
    assert!(came(st, &P, 1767, 0.9) > 0.0);
    // with the switch off a hungry port still draws them
    let mut off = P.clone();
    off.immigration.shun_hungry = false;
    assert!(came(st, &off, 1768, 0.5) > 0.0);
}

#[test]
fn the_living_abroad_stands_still_and_then_grows() {
    let mut P = test_params();
    P.immigration = immigration::ImmigrationParams::game();
    assert_eq!(immigration::abroad(&P, 1750), P.immigration.abroad);
    assert_eq!(immigration::abroad(&P, P.immigration.abroad_from), P.immigration.abroad);
    let later = immigration::abroad(&P, P.immigration.abroad_from + 70);
    assert!((later / P.immigration.abroad - 2.0).abs() < 0.01, "about a doubling in seventy years: {later}");
    // the settlers' ages are one in all, two in three of them 15 to 34
    let all: f64 = immigration::AGES.iter().sum();
    assert!((all - 1.0).abs() < 1e-12);
    let young: f64 = immigration::AGES[ages::MOVERS].iter().sum();
    assert!(young > 0.6 && young < 0.7, "{young}");
}

/// Each of the three starts is begun by its word (`save::Game::begin_with`, which the viewer's
/// new-game card calls, 20 December 2026), and its save's head says it; a word that is no start
/// is refused before anything is made.
#[test]
fn every_start_is_begun_by_its_word() {
    use isostate_core::save::{self, Game, Switches};
    let plain = isostate_core::island::Island::default();
    assert!(Game::begin_with(params::Rules::Game, 7, 0, 1900, "colony", Switches::default(), &plain).err().unwrap_or_default().contains("the starts are half, settled, landfall"));
    let g = Game::begin_with(params::Rules::Game, 7, 0, 1900, "settled", Switches::default(), &plain).unwrap();
    assert!(!g.sim.params.start.half && !g.sim.params.start.landfall && !g.sim.params.frontier.enabled);
    assert_eq!(save::head(&g, "", false, 0).start, "settled");
    assert_eq!(save::head_params(&save::head(&g, "", false, 0)).unwrap().start, g.sim.params.start);
    // and `begin` without landfall is the game's own start, half settled
    let mut P = params::Rules::Game.params();
    landfall::set_start(&mut P, "half").unwrap();
    assert_eq!(P.start, params::Rules::Game.params().start);
}
