//! The machines mechanism (docs/rules/machines.md): it
//! buys machines where they pay, lets them improve with the steel poured, starts
//! a new method from its predecessor's skill, and keeps the books straight.
#![allow(non_snake_case)]

use isostate_core::content::method_index;
use isostate_core::machines;
use isostate_core::mat::Mat;
use isostate_core::sim::{self, Sim};
use isostate_core::{Content, Params, test_content, test_params, econ, firms};

fn game(seed: u64, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.end_year = Some(end_year);
    P
}

/// A game at January 1750, and its first active town.
fn at_start() -> (Sim, usize) {
    let s = sim::start(&game(3, 1751), test_content());
    let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
    (s, town)
}

fn sector(C: &Content, name: &str) -> usize {
    C.sector_name.iter().position(|n| n == name).unwrap_or_else(|| panic!("no sector {name}"))
}

/// `econ::sector_tfp` read as the land's two machine goods of the game's
/// content: (the multiplier, machinery a unit, rails a unit, the cost a unit).
fn tfp(st: &isostate_core::state::State, C: &Content, P: &Params, sec: usize, town: usize, price: &Mat) -> (f64, f64, f64, f64) {
    let (mult, bill) = econ::sector_tfp(st, C, P, sec, town, price);
    let units = |good: &str| C.land_goods.iter().position(|&g| g == C.gi(good)).map_or(0.0, |c| bill.units[c]);
    (mult, units("machinery"), units("rails"), bill.cost)
}

/// The town's prices with machinery at `p`.
fn prices_with_machinery(s: &Sim, town: usize, p: f64) -> Mat {
    let mut price = s.st.price.clone();
    price[(town, s.content.gi("machinery"))] = p;
    price
}

/// Steel poured so that the machines' quality stands above 1, and farm
/// machinery's lift at it: its line rides q - 1, nothing with the engines of
/// 1750 (K 445's hand hours) and 1.94 at the ceiling.
fn steel_for_farm_machines(s: &mut Sim) -> f64 {
    let (C, P) = (s.content.clone(), s.params.clone());
    s.st.method_Q.iter_mut().for_each(|q| *q = 0.0);
    s.st.method_Q[method_index(&C, "crucible_steel")] = 3.0 * P.machines.quality_Q0;
    let q = machines::quality(&s.st, &C, &P, 0);
    assert!(q > 1.5 && q < P.machines.quality_cap, "quality {q}");
    P.farm_mach_boost * (q - 1.0)
}

#[test]
fn farm_machinery_lifts_nothing_with_the_engines_of_1750() {
    let (mut s, town) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let farm = sector(&C, "farm");
    s.st.know[(town, s.st.t_fmach)] = 1.0;
    s.st.method_Q.iter_mut().for_each(|q| *q = 0.0);
    let cheap = prices_with_machinery(&s, town, 1e-6);
    assert!(machines::uses(&s.st, &C, &P, farm, town, &cheap).is_empty());
    // and at the ceiling, K 445's quarter of the hours: 4^(1 - 0.2221) - 1
    s.st.method_Q[method_index(&C, "crucible_steel")] = 1e15;
    let u = machines::uses(&s.st, &C, &P, farm, town, &cheap);
    assert!((u[0].boost - (4f64.powf(1.0 - 0.2221) - 1.0)).abs() < 1e-3, "lift {}", u[0].boost);
}

#[test]
fn a_farm_buys_machinery_only_where_it_pays() {
    let (mut s, town) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let farm = sector(&C, "farm");
    let gm = C.gi("machinery");
    s.st.know[(town, s.st.t_fmach)] = 1.0;
    let boost = steel_for_farm_machines(&mut s);
    s.st.machine_stock = Mat::default(); // no month counted yet: the machines standing are those kept up
    let grain = s.st.price[(town, C.sector_good[farm])];
    // the machine's gain on a unit of grain, with no other machine on the farm
    let gain = grain * boost / (1.0 + boost);
    let at = |cost_over_gain: f64| {
        let price = prices_with_machinery(&s, town, cost_over_gain * gain / P.farm_mach_input);
        let u = machines::uses(&s.st, &C, &P, farm, town, &price);
        assert_eq!(u.len(), 1, "a farm has one machine");
        (u[0], tfp(&s.st, &C, &P, farm, town, &price))
    };
    let span = P.machines.adopt_span;
    // dearer than it earns: nobody buys, and the farm asks the market for none
    let (u, (_, mach, _, unit_cost)) = at(1.5);
    assert_eq!(u.share, 0.0);
    assert_eq!((mach, unit_cost), (0.0, 0.0));
    // earning its cost 1 + span times over: everyone who knows how
    let (u, (_, mach, _, _)) = at(1.0 / (1.0 + span));
    assert!((u.share - 1.0).abs() < 1e-9, "share {}", u.share);
    assert!((mach - P.farm_mach_input).abs() < 1e-12);
    // half way between: half of the farms. Each buys for its own output, which
    // is 1 + boost times an unmechanised farm's, while the town's average farm
    // makes 1 + boost / 2: so much machinery for each unit the town grows
    let (u, (mult, mach, _, _)) = at(1.0 / (1.0 + 0.5 * span));
    assert!((u.share - 0.5).abs() < 1e-9, "share {}", u.share);
    let (equipped, average) = (1.0 + boost, 1.0 + 0.5 * boost);
    assert!((mach - 0.5 * P.farm_mach_input * equipped / average).abs() < 1e-12);
    // which is the same machinery whether it is counted on the half that buys or on the whole town
    let (_, (mult_all, mach_all, _, _)) = at(1.0 / (1.0 + span));
    assert!((mach * mult - 0.5 * mach_all * mult_all).abs() < 1e-12);
    assert_eq!(u.good, gm);
    // and with half the know-how, however cheap the machine, half the farms at most
    s.st.know[(town, s.st.t_fmach)] = 0.5;
    let cheap = prices_with_machinery(&s, town, 1e-6);
    let (_, mach, _, _) = tfp(&s.st, &C, &P, farm, town, &cheap);
    assert!((mach - 0.5 * P.farm_mach_input * equipped / average).abs() < 1e-12);
}

#[test]
fn a_new_market_inherits_the_share_equipped_before_its_first_bid() {
    let (mut s, town) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let next = (0..s.st.T_max).find(|&t| !s.st.town_active[t]).expect("a spare town");
    let node = s.st.town_node[town];
    let boost = steel_for_farm_machines(&mut s);
    let st = &mut s.st;
    let farm = sector(&C, "farm");
    let column = farm * machines::SLOTS;
    let mine = sector(&C, "coalmine") * machines::SLOTS;
    let gm = C.gi("machinery");
    st.town_node[next] = node;
    st.catch[node] = town as i64;
    st.town_active[next] = true;
    st.machine_stock[(town, column)] = 0.25;
    st.machine_stock[(town, mine)] = 0.0;
    st.machine_stock[(town, mine + 1)] = 0.4;
    let original = st.machine_stock.clone();
    st.catch[node] = -1;
    machines::new_towns(st, &[next]);
    assert_eq!(st.machine_stock, original);
    st.catch[node] = town as i64;
    st.know[(next, st.t_fmach)] = 1.0;
    let price = st.pexp.row(town).to_vec();
    st.pexp.row_mut(next).copy_from_slice(&price);
    st.pexp[(next, gm)] = 1e-6;
    st.fill[(next, gm)] = 0.0;
    machines::new_towns(st, &[next]);
    assert_eq!(st.machine_stock.row(town), original.row(town));
    assert_eq!(st.machine_stock.row(next), original.row(town));
    let (first, ..) = tfp(st, &C, &P, farm, next, &st.pexp);
    st.machine_stock[(next, column)] = 0.0;
    let (bare, ..) = tfp(st, &C, &P, farm, next, &st.pexp);
    assert!((first / bare - (1.0 + boost * 0.25)).abs() < 1e-12);
    st.machine_stock[(next, column)] = 0.25;
    machines::end_month(st, &C, &P);
    assert!((st.machine_stock[(next, column)] - 0.25 * (1.0 - 1.0 / P.machines.life_months)).abs() < 1e-12);
}

#[test]
fn machines_stand_for_years() {
    let (mut s, town) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let farm = sector(&C, "farm");
    let gm = C.gi("machinery");
    let column = farm * machines::SLOTS;
    let boost = steel_for_farm_machines(&mut s);
    s.st.know[(town, s.st.t_fmach)] = 1.0;
    s.st.pexp[(town, gm)] = 1e-6; // so cheap that every farm keeps one up
    s.st.machine_stock = Mat::default();
    // the first month counted starts from what is kept up and was supplied
    s.st.fill[(town, gm)] = 0.5;
    machines::end_month(&mut s.st, &C, &P);
    assert_eq!(s.st.machine_stock[(town, column)], 0.5);
    // after that a month moves the machines standing one part in life_months
    s.st.fill[(town, gm)] = 1.0;
    machines::end_month(&mut s.st, &C, &P);
    let standing = 0.5 + 0.5 / P.machines.life_months;
    assert!((s.st.machine_stock[(town, column)] - standing).abs() < 1e-12);
    // what the machines add is what stands, not what is being bought
    let price = s.st.pexp.clone();
    let (with, mach, _, _) = tfp(&s.st, &C, &P, farm, town, &price);
    s.st.machine_stock[(town, column)] = 0.0;
    let (without, ..) = tfp(&s.st, &C, &P, farm, town, &price);
    assert!((with / without - (1.0 + boost * standing)).abs() < 1e-12);
    // while every farm buys for a farm fully equipped
    assert!((mach - P.farm_mach_input * (1.0 + boost) / (1.0 + boost * standing)).abs() < 1e-12);
    // a month with nothing delivered lets them run down as slowly
    s.st.machine_stock[(town, column)] = standing;
    s.st.fill[(town, gm)] = 0.0;
    machines::end_month(&mut s.st, &C, &P);
    assert!((s.st.machine_stock[(town, column)] - standing * (1.0 - 1.0 / P.machines.life_months)).abs() < 1e-12);
    // a town not yet founded has none, and starts from what its settlers keep up
    if let Some(new) = (0..s.st.T_max).find(|&t| !s.st.town_active[t]) {
        assert_eq!(s.st.machine_stock[(new, column)], -1.0);
        s.st.town_active[new] = true;
        s.st.know[(new, s.st.t_fmach)] = 0.5;
        for g in 0..C.G {
            s.st.pexp[(new, g)] = s.st.pexp[(town, g)];
        }
        s.st.fill[(new, gm)] = 1.0;
        machines::end_month(&mut s.st, &C, &P);
        assert_eq!(s.st.machine_stock[(new, column)], 0.5);
    }
}

#[test]
fn mines_buy_as_the_port_does() {
    let (mut s, town) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let coal = sector(&C, "coalmine");
    s.st.know[(town, s.st.t_pump)] = 1.0;
    s.st.know[(town, s.st.t_wagon)] = 1.0;
    let dear = prices_with_machinery(&s, town, 1e9);
    let (_, mach, rails, _) = tfp(&s.st, &C, &P, coal, town, &dear);
    assert_eq!((mach, rails), (P.pump_input, P.wagon_input));
}

#[test]
fn machines_improve_with_the_steel_poured_and_reach_the_quarries() {
    let (mut s, town) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let M = &P.machines;
    let (crucible, bessemer) = (method_index(&C, "crucible_steel"), method_index(&C, "bessemer"));
    let (quarry, coal) = (sector(&C, "quarry"), sector(&C, "coalmine"));
    s.st.know[(town, s.st.t_pump)] = 1.0;
    s.st.know[(town, s.st.t_wagon)] = 0.0;
    // before the first month is counted the machines standing are those kept up
    s.st.machine_stock = Mat::default();
    let cheap = prices_with_machinery(&s, town, 1e-6);
    // no steel yet: the engines of 1750, and none in a quarry
    s.st.method_Q.iter_mut().for_each(|q| *q = 0.0);
    assert_eq!(machines::quality(&s.st, &C, &P, town), 1.0);
    assert!(machines::uses(&s.st, &C, &P, quarry, town, &cheap).is_empty());
    let (mult_1750, ..) = tfp(&s.st, &C, &P, coal, town, &cheap);
    // steel by either method counts alike
    s.st.method_Q[crucible] = M.quality_Q0;
    s.st.method_Q[bessemer] = 2.0 * M.quality_Q0;
    let q = machines::quality(&s.st, &C, &P, town);
    assert!((q - 4f64.powf(M.quality_b)).abs() < 1e-12, "quality {q}");
    let u = machines::uses(&s.st, &C, &P, quarry, town, &cheap);
    assert_eq!(u.len(), 1);
    assert_eq!(u[0].kind, "quarry machinery");
    assert!((u[0].boost - M.quarry_reach * (q - 1.0)).abs() < 1e-12);
    assert!((u[0].share - 1.0).abs() < 1e-12);
    // the mine's pump is no better: a hewer's make does not ride the steel poured (coal at the
    // pithead cost a labourer about as many days in the 1850s as in the 1750s, machines.md)
    let (mult_later, ..) = tfp(&s.st, &C, &P, coal, town, &cheap);
    assert!((mult_later / mult_1750 - 1.0).abs() < 1e-12, "{}", mult_later / mult_1750);
    // and it stops at the cap
    s.st.method_Q[bessemer] = 1e15;
    assert_eq!(machines::quality(&s.st, &C, &P, town), M.quality_cap);
}

#[test]
fn a_new_method_starts_from_its_predecessors_skill() {
    let (mut s, _) = at_start();
    let (C, P) = (s.content.clone(), s.params.clone());
    let (crucible, bessemer) = (method_index(&C, "crucible_steel"), method_index(&C, "bessemer"));
    let coke = method_index(&C, "coke_furnace");
    s.st.method_Q.iter_mut().for_each(|q| *q = 0.0);
    s.st.method_Q[crucible] = 1e9; // two generations of crucible steel
    // (a method's place among the techs is its own number)
    s.st.tech_year[crucible] = 1770;
    let own = firms::learning(&C, &P, &s.st.method_Q);
    // not yet found: nothing to inherit
    s.st.tech_year[bessemer] = -1;
    let mut A = own.clone();
    machines::inherit_skill(&s.st, &C, &P, &mut A);
    assert_eq!(A, own);
    // found: the converter starts from half of what crucible steel has learned
    s.st.tech_year[bessemer] = 1855;
    machines::inherit_skill(&s.st, &C, &P, &mut A);
    assert!((A[bessemer] - P.machines.inherit * own[crucible]).abs() < 1e-12);
    assert!(A[bessemer] > own[bessemer]);
    // crucible steel takes nothing back, and other goods' methods are untouched
    assert_eq!(A[crucible], own[crucible]);
    assert_eq!(A[coke], own[coke]);
}

/// The land's machines buy what their lines in the content say (interface 4:
/// no rule's code names a good to ask for it). A content whose farm machinery
/// buys tools in place of machinery runs with no change of code: the farm's
/// bill is in tools, the land asks the market for tools, and a year of the
/// island with every town knowing farm machinery keeps its books.
#[test]
fn a_content_whose_farm_machinery_buys_tools_runs_with_no_change_of_code() {
    let text = isostate_core::content::DEFAULT_CONTENT_TOML.replace("\r\n", "\n");
    let was = "buys = { machinery = \"farm_mach_input\" }";
    assert_eq!(text.matches(was).count(), 1, "farm machinery's line");
    let text = text.replace(was, "buys = { tools = \"farm_mach_input\" }");
    let C = isostate_core::tree::lay(&isostate_core::content::default_content_of(&text).unwrap(), &text, isostate_core::tree::GAME_STAGE).unwrap();
    let (tools, machinery, rails) = (C.gi("tools"), C.gi("machinery"), C.gi("rails"));
    assert_eq!(C.land_goods, [machinery, rails, tools], "the goods the land's machines buy, in their lines' order");
    let mut s = sim::start(&game(3, 1752), C);
    let C = s.content.clone();
    assert_eq!(C.land_goods, [machinery, rails, tools], "the content as the run laid it");
    // steel poured, so that farm machinery lifts a farm (its line rides q - 1)
    steel_for_farm_machines(&mut s);
    let farm = sector(&C, "farm");
    let town = (0..s.st.T_max).find(|&t| s.st.town_active[t]).expect("a town");
    for t in 0..s.st.T_max {
        s.st.know[(t, s.st.t_fmach)] = 1.0;
    }
    // so cheap that every farm keeps it up, and bought in tools
    let mut price = s.st.price.clone();
    price[(town, tools)] = 1e-6;
    let (_, bill) = econ::sector_tfp(&s.st, &C, &s.params, farm, town, &price);
    assert_eq!(bill.units[0], 0.0, "no machinery for the farm");
    assert!(bill.units[2] > 0.0, "the farm buys tools for its machines");
    let u = machines::uses(&s.st, &C, &s.params, farm, town, &price);
    assert_eq!((u[0].kind, u[0].good), ("farm machinery", tools));
    // and a year of the island runs, its money kept, with the farms asking for tools
    sim::run_year(&mut s).expect("money conserved");
    let stood = (0..s.st.T_max).filter(|&t| s.st.town_active[t]).map(|t| s.st.machine_stock[(t, farm * machines::SLOTS)]).fold(0.0f64, f64::max);
    assert!(stood > 0.0, "some town's farms keep machines bought in tools: {stood}");
}
