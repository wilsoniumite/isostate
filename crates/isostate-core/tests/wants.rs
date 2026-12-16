//! Needs with an end (docs/rules/wants.md): `wants.enabled`, born off.
//!
//! - The ends: with no end the choice is the linear expenditure system (and
//!   Engel's lean on it, by one set or a set for each town) to the bit; with
//!   ends the money is spent exactly, nothing falls as the budget rises, and no
//!   need reaches its end; the content refuses a set whose every need with a
//!   share has an end.
//! - With the rule on, room off and no need given an end, the island is the
//!   game's to the byte, on both starts.
//! - Room, on two towns with prices and people held: a town at rest stays at
//!   rest for a hundred years; the rent moves toward the rent that lets the room
//!   there is; room short is shared pro rata; the cap of half the budget holds;
//!   empty room is not renewed; a town that loses half its heads sees its rent
//!   fall and its room wear; a town whose heads double is crowded, then built
//!   up, and not past the room wanted at the rent that pays for new room; the
//!   purse never goes below nought, and every shilling it takes is spent,
//!   paid out or kept.
//! - On the frozen island with the rule on, both starts, the money is conserved
//!   every month with the houses' purses counted, and no purse is below nought.
//!
//! The island cases are played on the tests' frozen island
//! (`params::test_island`) under the game's rules as they stand on 15 December
//! 2026, with the rule set by name and six families.
#![allow(non_snake_case)]

use isostate_core::cli::{events_json, series_csv};
use isostate_core::content::{DEFAULT_CONTENT_TOML, default_content_of};
use isostate_core::econ;
use isostate_core::engel::{self, EngelParams};
use isostate_core::mat::Mat;
use isostate_core::wants::{self, Rich};
use isostate_core::*;

// ---------------------------------------------------------------- the ends

/// A small generator of numbers, so that the cases are the same every time.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// The game's content at the game's stage of the tree.
fn game_content() -> Content {
    tree::lay(&default_content(), DEFAULT_CONTENT_TOML, tree::GAME_STAGE).unwrap()
}

/// Random budgets a head and unit prices for `T` towns of the content's needs.
fn cases(C: &Content, T: usize, seed: u64) -> (Vec<f64>, Mat) {
    let mut r = Lcg(seed);
    let unit = Mat::from_vec(T, C.S, (0..T * C.S).map(|_| 0.2 + 3.0 * r.next()).collect());
    let sub: Vec<f64> = (0..T).map(|t| (0..C.S).map(|s| C.subsistence[s] * unit[(t, s)]).sum()).collect();
    let pc = (0..T).map(|t| sub[t] * (0.3 + 30.0 * r.next())).collect();
    (pc, unit)
}

fn bits(a: &Mat, b: &Mat) -> bool {
    a.data.iter().zip(&b.data).all(|(x, y)| x.to_bits() == y.to_bits())
}

#[test]
fn service_lists_follow_the_goods_in_the_content_as_played() {
    for C in [default_content(), game_content()] {
        assert_eq!(C.servers.len(), C.S);
        for s in 0..C.S {
            let dense: Vec<_> = (0..C.G).filter_map(|g| (C.props[(g, s)] > 0.0).then_some((g, C.props[(g, s)]))).collect();
            assert_eq!(C.servers[s], dense);
        }
    }
}

#[test]
fn with_no_end_the_choice_is_the_linear_expenditure_system_to_the_bit() {
    let C = game_content();
    let E = EngelParams::game();
    let none = vec![f64::INFINITY; C.S];
    let rich = C.shares_rich.clone();
    let rows = Mat::from_vec(5, C.S, (0..5).flat_map(|_| C.shares_lean.clone()).collect());
    for seed in 1..20 {
        let (pc, unit) = cases(&C, 5, seed);
        let les = econ::les(&pc, &unit, &C.subsistence, &C.shares);
        let got = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::Off, &E, Some(&none));
        assert!(bits(&les.0, &got.0) && les.1 == got.1, "econ::les");
        let les = engel::les(&pc, &unit, &C.subsistence, &C.shares, &rich, &E);
        let got = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::One(&rich), &E, None);
        assert!(bits(&les.0, &got.0), "engel::les");
        let les = engel::les_rows(&pc, &unit, &C.subsistence, &C.shares, &rows, &E);
        let got = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::Rows(&rows), &E, Some(&none));
        assert!(bits(&les.0, &got.0), "engel::les_rows");
    }
}

#[test]
fn with_ends_the_money_is_spent_exactly_nothing_falls_and_no_need_reaches_its_end() {
    let C = game_content();
    let E = EngelParams::game();
    let food = C.service_name.iter().position(|n| n == "food").unwrap();
    let mut ends = vec![f64::INFINITY; C.S];
    ends[food] = 1.7;
    let rich = C.shares_rich.clone();
    for seed in 1..30 {
        let (pc, unit) = cases(&C, 4, seed);
        for rich in [Rich::Off, Rich::One(&rich)] {
            let (q, sub) = wants::choose(&pc, &unit, &C.subsistence, &C.shares, rich, &E, Some(&ends));
            for t in 0..4 {
                let spent: f64 = (0..C.S).map(|s| q[(t, s)] * unit[(t, s)]).sum();
                assert!(((spent - pc[t]) / pc[t]).abs() < 1e-12, "spent {spent} of {}", pc[t]);
                assert!(q[(t, food)] < 1.7, "food {} at its end", q[(t, food)]);
                assert!(sub[t] > 0.0);
            }
        }
        // a grid of budgets: no need's quantity falls as the budget rises
        let (_, unit) = cases(&C, 1, seed);
        let sub: f64 = (0..C.S).map(|s| C.subsistence[s] * unit[(0, s)]).sum();
        let mut last: Option<Mat> = None;
        for k in 0..200 {
            let pc = vec![sub * (0.2 + 0.25 * k as f64)];
            let (q, _) = wants::choose(&pc, &unit, &C.subsistence, &C.shares, Rich::One(&rich), &E, Some(&ends));
            if let Some(l) = &last {
                for s in 0..C.S {
                    assert!(q[(0, s)] >= l[(0, s)] * (1.0 - 1e-12), "need {s} fell from {} to {}", l[(0, s)], q[(0, s)]);
                }
            }
            last = Some(q);
        }
    }
    // the bracket: lambda lies between the open needs' shares and all the shares over the money
    let b = [0.3, 0.5, 0.2];
    let c = [2.0, 0.0, 0.0];
    let mut e = [0.0; 3];
    wants::spend(&b, &c, 1.0, &mut e);
    let lam = b[1] / e[1];
    assert!(lam >= 0.7 * (1.0 - 1e-12) && lam <= 1.0 * (1.0 + 1e-12), "lambda {lam}");
    assert!((e.iter().sum::<f64>() - 1.0).abs() < 1e-14);
}

#[test]
fn the_content_refuses_a_set_whose_every_need_with_a_share_has_an_end() {
    let text = DEFAULT_CONTENT_TOML.replace("ends = { food = 1.7 }", "ends = { food = 1.7, warmth = 1.0, shelter = 1.0, clothing = 1.0, implements = 1.0, comfort = 1.0, table = 1.0, wares = 1.0 }");
    assert!(text != DEFAULT_CONTENT_TOML, "the content's ends were found");
    let e = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).err().expect("refused");
    assert!(e.contains("has an end"), "{e}");
    // Shelter alone would be open, but room takes it out of the goods budget.
    let text = text.replace(" shelter = 1.0,", "");
    let e = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).err().expect("refused");
    assert!(e.contains("has an end"), "{e}");
    let text = DEFAULT_CONTENT_TOML.replace("ends = { food = 1.7 }", "ends = { food = 0.5 }");
    let e = tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).err().expect("an end under its floor is refused");
    assert!(e.contains("above its floor"), "{e}");
}

// ---------------------------------------------------------------- the island

/// The frozen island under the game's rules with six families, to `end`.
fn params(end: i64, landfall: bool) -> Params {
    let mut P = params::test_island();
    P.seed = 7;
    P.n_families = 6;
    P.end_year = Some(end);
    if landfall {
        landfall::set_start(&mut P, "landfall").unwrap();
    }
    P
}

#[test]
fn with_room_off_and_no_end_given_the_island_is_the_games_to_the_byte() {
    // the game's content without its one end, laid to the game's stage here (a run lays the
    // embedded content's stages, which have the end, over a content not laid yet): the rule on,
    // its room off, finds nothing to act on
    let text = DEFAULT_CONTENT_TOML.replace("ends = { food = 1.7 }\n", "").replace("ends = { food = 1.7 }\r\n", "");
    assert!(text != DEFAULT_CONTENT_TOML);
    for landfall in [false, true] {
        let runs: Vec<sim::RunResult> = std::thread::scope(|s| {
            let text = &text;
            let hs: Vec<_> = [true, false]
                .map(|on| {
                    s.spawn(move || {
                        let mut P = params(1752, landfall);
                        P.wants.enabled = on;
                        P.wants.room = false;
                        sim::run_with(&P, tree::lay(&default_content_of(text).unwrap(), text, tree::GAME_STAGE).unwrap(), false, true).expect("money is conserved")
                    })
                })
                .into_iter()
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let (on, off) = (&runs[0], &runs[1]);
        let (a, b) = (series_csv(on), series_csv(off));
        if a != b {
            let head: Vec<&str> = a.lines().next().unwrap().split(',').collect();
            for (k, (x, y)) in a.lines().zip(b.lines()).enumerate() {
                if x != y {
                    let col = x.split(',').zip(y.split(',')).position(|(u, v)| u != v).unwrap_or(0);
                    panic!("landfall {landfall}: the months moved, first at line {k}, column {} ({col}): {:?} against {:?}", head.get(col).unwrap_or(&"?"), x.split(',').nth(col), y.split(',').nth(col));
                }
            }
        }
        assert!(events_json(on) == events_json(off), "landfall {landfall}: the news moved");
        assert!(on.state.wants.rent.is_empty() && off.state.wants.rent.is_empty());
    }
}

#[test]
fn on_the_island_money_is_conserved_with_the_purses_and_no_purse_is_below_nought() {
    for (landfall, paced) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut P = params(1760, landfall);
        P.wants.enabled = true;
        P.wants.paced_orders = paced;
        P.accounts = accounts::AccountsParams::game();
        let r = sim::run_with(&P, default_content(), false, true).expect("money is conserved every month");
        let w = &r.state.wants;
        assert!(!w.rent.is_empty() && w.purse.iter().all(|&p| p >= 0.0), "a purse below nought: {:?}", w.purse);
        assert_eq!(w.years.len(), r.state.acct.years.len(), "no warm-up in the observations");
        let sh = wants::shelter(&r.content).unwrap();
        let mut last_money: Option<f64> = None;
        for (y, seen) in r.state.acct.years.iter().zip(&w.years) {
            assert_eq!(y.year, seen.year);
            let heat = r.content.service_name.iter().position(|v| v == "warmth").unwrap();
            assert!((y.need_households[heat] - seen.warmth_paid).abs() < 1e-10 * seen.warmth_paid.max(1.0));
            assert!(y.balance_goods < 1e-9 && y.balance_income < 1e-9 && y.balance_spending < 1e-9,
                "{} failed to close: {}, {}, {}", y.year, y.balance_goods, y.balance_income, y.balance_spending);
            assert!(y.house_repairs >= 0.0 && y.dwellings >= 0.0 && y.dwellings <= y.invest);
            assert!((y.house_repairs + y.dwellings - seen.houses_paid).abs() < 1e-9 * seen.houses_paid.max(1.0));
            assert!((y.need_households[sh] - seen.rent_hh).abs() < 1e-9 * seen.rent_hh.max(1.0));
            let m = &y.money;
            let money = m.households + m.landlords + m.merchants + m.works + m.families + m.projects + m.fund + m.treasury + m.houses;
            if let Some(last) = last_money {
                assert!((money - last - y.issue).abs() < 1e-9 * money, "{}: the year's money does not add up", y.year);
            }
            last_money = Some(money);
        }
        let m = &r.state.acct.years.last().unwrap().money;
        // A town can spend its last penny on deliveries that month.
        assert_eq!(m.houses, wants::cash(&r.state));
        assert!(r.state.acct.years.iter().any(|y| y.money.houses > 0.0), "no year-end saving to check");
        assert!((last_money.unwrap() - econ::money_total(&r.state)).abs() < 1e-9 * last_money.unwrap());
        assert!(r.state.acct.years.iter().any(|y| y.dwellings > 0.0 && y.house_repairs > 0.0));
        assert!(r.state.far.shares.data.chunks(r.content.S).any(|s| s[sh] > 0.0));
        let facts = wants::facts(&r);
        let get = |n: &str| facts.iter().find(|f| f.0 == n).map(|f| f.2).unwrap_or(f64::NAN);
        let share = get("wants_rent_share_1760");
        assert!(share > 0.0 && share <= 0.5, "landfall {landfall}: rent's share {share}");
        assert!(get("wants_room_hh_1760") > 0.0);
        assert!(get("wants_food_1760") <= get("wants_food_asked_1760") * (1.0 + 1e-12));
        assert!(get("wants_food_asked_1760") < 1.7);
        let floor = r.content.subsistence[r.content.service_name.iter().position(|v| v == "warmth").unwrap()];
        let delivered = get("wants_warmth_1760");
        assert!(delivered > 0.0 && delivered <= get("wants_warmth_asked_1760") * (1.0 + 1e-12));
        assert!((get("wants_warmth_floor_ratio_1760") - delivered / floor).abs() < 1e-12);
        assert!(get("wants_warmth_paid_1760") > 0.0);
        for what in ["floor_ratio", "budget", "below"] {
            let v = get(&format!("wants_warmth_{what}_1760"));
            assert_eq!(v, get(&format!("wants_d_warmth_{what}_1760")));
            if what != "floor_ratio" { assert!((0.0..=1.0).contains(&v)); }
        }
        // households buy no stone to live in
        assert!(get("wants_stone_hh_1760") == 0.0, "households bought stone: {}", get("wants_stone_hh_1760"));
    }
    // off, nothing is kept
    let r = sim::run_with(&params(1751, false), default_content(), false, true).unwrap();
    assert!(r.state.wants.rent.is_empty() && r.state.wants.years.is_empty() && wants::facts(&r).is_empty());
}

#[test]
fn one_towns_purse_cannot_cover_anothers_shortfall() {
    let mut st = State { money_now: 10.0, money_start: 10.0, ..State::default() };
    st.wants.purse = vec![11.0, -1.0];
    assert!(sim::check_money(&st, 1750, 3).unwrap_err().contains("houses' purse of town 1"));
}

#[test]
fn a_room_rule_with_no_reference_price_or_negative_repair_is_refused() {
    let p = default_params();
    for (field, value) in [("s_ref", 0.0), ("h_ref", 0.0), ("sigma", 0.0), ("upkeep", -0.1)] {
        let err = p.with_toml_overrides(&format!("[wants]\nenabled = true\n{field} = {value:?}")).unwrap_err();
        assert!(err.contains(field), "{err}");
    }
}

#[test]
fn a_months_rent_is_kept_in_the_town_and_in_a_copy_of_it() {
    let mut p = params(1751, false);
    p.wants.enabled = true;
    let mut sim = sim::try_start(&p, default_content()).unwrap();
    sim::run_month(&mut sim, 0).unwrap();
    let t = sim.st.town_active.iter().position(|&a| a).unwrap();
    let told = inspect::tell(&sim, inspect::Thing::Town(t)).unwrap();
    assert!(told.groups.iter().any(|g| g.name == "Houses" && g.rows.iter().any(|r| r.0.contains("rent paid"))));
    let mut copy = sim.clone();
    sim::run_month(&mut sim, 1).unwrap();
    sim::run_month(&mut copy, 1).unwrap();
    assert_eq!(copy.st.wants.room, sim.st.wants.room);
    assert_eq!(copy.st.wants.order, sim.st.wants.order);
    assert_eq!(copy.st.wants.rent, sim.st.wants.rent);
    assert_eq!(copy.st.wants.purse, sim.st.wants.purse);
}

#[test]
fn brewing_at_home_does_not_supply_a_second_supper() {
    let mut p = params(1751, false);
    p.wants.enabled = true;
    p.wants.room = false;
    assert!(!p.wants.meals);
    let all = sim::try_start(&p, default_content()).unwrap();
    let mut found = false;
    for stock in [1.0, 0.001] {
        let mut a = all.clone();
        let grain = a.content.gi("grain");
        for t in 0..a.st.pop.len() {
            a.st.inv[(t, grain)] *= stock;
        }
        let mut b = a.clone();
        b.params.wants.meals = true;
        sim::run_month(&mut a, 0).unwrap();
        sim::run_month(&mut b, 0).unwrap();
        let counted = |s: &sim::Sim| s.st.pop.iter().enumerate()
            .filter(|&(t, _)| s.st.town_active[t])
            .map(|(t, &n)| s.st.food_ratio[t] * s.content.subsistence[0] * n.max(1.0))
            .sum::<f64>();
        let y = b.st.wants.years.last().unwrap();
        assert!((counted(&b) - y.food).abs() < 1e-10 * y.pop);
        assert!((counted(&a) - y.food_all).abs() < 1e-10 * y.pop);
        assert!(y.food <= y.food_asked * (1.0 + 1e-12));
        if stock < 1.0 {
            assert!(y.food < y.food_asked);
        }
        found |= counted(&b) < counted(&a) - 1e-8 * y.pop;
        // The month has already been paid for. Do not lose or reassign a sale.
        assert_eq!(a.st.inv.data, b.st.inv.data);
        assert_eq!(a.st.hh_cash, b.st.hh_cash);
        assert_eq!(a.st.merch_cash, b.st.merch_cash);
    }
    assert!(found, "the comparison needs some grain bought for brewing");
}

#[test]
fn drink_is_limited_in_goods_at_the_towns_mix_and_spends_the_remaining_budget() {
    let mut p = params(1751, false);
    p.wants.enabled = true;
    p.wants.room = false;
    assert_eq!(p.wants.brew_limit, 0.0);
    let mut C = game_content();
    let g = C.gi("grain");
    let b = C.gi("beer");
    let s = C.service_name.iter().position(|v| v == "table").unwrap();
    let mut price = Mat::from_vec(3, C.G, C.base_price.repeat(3));
    // Cheap grain, a tie and cheap beer. Supply the same towns to
    // the opening works as to the monthly chooser.
    for (t, ratio) in [100.0, 1.0, 0.01].into_iter().enumerate() {
        price[(t, g)] = 0.0015;
        price[(t, b)] = ratio * 0.01;
    }
    let (share, unit) = econ::service_mix_widths(&price, &C.props, &tree::widths(&C, &p));
    let start = |p: &Params, C: &Content| wants::seed_choice(C, p, &unit, &price, &share).unwrap();
    let unbounded = start(&p, &C);
    p = p.with_toml_overrides("[wants]\nbrew_limit = 1.0").unwrap();
    let q = start(&p, &C);
    for t in 0..3 {
        let goods = |v: &Mat| v[(t, s)] * (share[(t, g * C.S + s)] / 0.15 + share[(t, b * C.S + s)]);
        assert!(goods(&unbounded) > 1.0);
        assert!(goods(&q) > 0.5 && goods(&q) < 1.0);
        let spent = |v: &Mat| (0..C.S).map(|k| v[(t, k)] * unit[(t, k)]).sum::<f64>();
        assert!((spent(&q) - spent(&unbounded)).abs() < 1e-12);
    }
    assert!(q[(0, s)] < q[(1, s)] && q[(1, s)] < q[(2, s)]);
    C.ends[s] = 0.05;
    p.wants.brew_limit = 0.0;
    let tight = start(&p, &C);
    p.wants.brew_limit = 1.0;
    assert!(bits(&tight, &start(&p, &C)));
    p.wants.ends = false;
    assert!(wants::seed_choice(&C, &p, &unit, &price, &share).is_none());
    p.wants.ends = true;
    p.wants.enabled = false;
    assert!(wants::seed_choice(&C, &p, &unit, &price, &share).is_none());
}

#[test]
fn brewing_needs_a_drink_service_and_another_need_to_spend_on() {
    let mut p = params(1751, false);
    p.wants.enabled = true;
    p.wants.brew_limit = 1.0;
    let mut C = game_content();
    assert!(tree::files(&p, C.clone()).is_ok());
    let s = C.service_name.iter().position(|v| v == "table").unwrap();
    C.ends.fill(2.0);
    C.ends[s] = f64::INFINITY;
    assert!(tree::files(&p, C.clone()).unwrap_err().contains("wants.brew_limit"));
    C.ends.fill(f64::INFINITY);
    C.servers[s].pop();
    assert!(tree::files(&p, C.clone()).unwrap_err().contains("wants.brew_limit"));
    p.wants.ends = false;
    assert!(tree::files(&p, C).is_ok());
}

#[test]
fn the_drink_limit_reaches_households_and_landlords_before_the_market() {
    use isostate_core::ledger::{Buyer, Trade};
    let mut p = params(1751, false);
    p.wants.enabled = true;
    p.wants.meals = true;
    p.wants.meals_first = true;
    let mut sim = sim::try_start(&p, default_content()).unwrap();
    let g = sim.content.gi("grain");
    let b = sim.content.gi("beer");
    for t in 0..sim.st.T_max {
        sim.st.price[(t, g)] = 1e-5;
        sim.st.price[(t, b)] = 1e-5 / 0.15;
    }
    let before = econ::month_ledger(&mut sim.st.clone(), &sim.content, &p);
    p.wants.brew_limit = 1.0;
    let after = econ::month_ledger(&mut sim.st.clone(), &sim.content, &p);
    for (buyer, ratio) in [(Buyer::Households, 1.0), (Buyer::Landlords, p.lord_share)] {
        let mut binds = false;
        for (t, &n) in sim.st.pop.iter().enumerate().filter(|&(t, _)| sim.st.town_active[t]) {
            let a = &before.line((buyer, Trade::Day)).unwrap().ask;
            let z = &after.line((buyer, Trade::Day)).unwrap().ask;
            let grain_and_beer = |v: &Mat| (v[(t, g)] + v[(t, b)]) / (n * ratio);
            binds |= grain_and_beer(a) > 2.7;
            // At most 1.7 for meals and 1 of both drink goods together.
            assert!(grain_and_beer(z) <= 2.7);
            let quoted = |v: &Mat| (0..sim.content.G).map(|k| v[(t, k)] * sim.st.price[(t, k)]).sum::<f64>();
            assert!((quoted(a) - quoted(z)).abs() < 1e-10 * quoted(a).max(1.0));
        }
        assert!(binds);
    }
    p.wants.brew_limit = -1.0;
    assert!(wants::check(&p).is_err());
}

#[test]
fn meals_first_moves_only_paid_grain_and_its_cost_up_to_the_floor() {
    let mut p = params(1751, false);
    p.wants.enabled = true;
    p.wants.meals = true;
    assert!(!p.wants.meals_first);
    let mut a = sim::try_start(&p, default_content()).unwrap();
    let mut b = a.clone();
    b.params = b.params.with_toml_overrides("[wants]\nmeals_first = true").unwrap();
    let g = a.content.gi("grain");
    let table = a.content.service_name.iter().position(|v| v == "table").unwrap();
    let close = |u: f64, v: f64| assert!((u - v).abs() <= 1e-10 * u.abs().max(v.abs()).max(1.0), "{u} != {v}");
    let mut bill = 0.0;
    let mut moved = 0.0;
    let mut reached_floor = false;
    let mut still_short = false;
    for month in 0..12 {
        // No grain, less than a meal each, then enough for the floor
        // while the extra demand for home brewing can still run short.
        if month < 3 {
            for t in 0..a.st.T_max {
                // Cheap grain leaves the household money for brewing too.
                a.st.price[(t, g)] = 0.01 * a.content.base_price[g];
                b.st.price[(t, g)] = a.st.price[(t, g)];
                let stock = [0.0, 0.5, 2.0][month] * a.st.pop[t];
                a.st.inv[(t, g)] = stock;
                b.st.inv[(t, g)] = stock;
            }
        }
        let price = a.st.price.clone();
        sim::run_month(&mut a, month).unwrap();
        sim::run_month(&mut b, month).unwrap();
        let mut cost = 0.0;
        for (t, &n) in a.st.pop.iter().enumerate().filter(|&(t, _)| a.st.town_active[t]) {
            let before = a.st.food_ratio[t];
            let after = b.st.food_ratio[t];
            let paid = a.st.month_stats.hh_got[(t, g)] / n;
            close(after, before.max(paid.min(1.0)));
            if month == 0 { assert_eq!(after, 0.0); }
            still_short |= after < 1.0 && after > before;
            reached_floor |= after == 1.0 && before < 1.0 && paid > 1.0;
            moved += n * (after - before);
            cost += n * (after - before) * price[(t, g)];
        }
        bill += cost;
        let x = &a.st.engel.need_spend;
        let y = &b.st.engel.need_spend;
        close(y[0], x[0] + cost);
        close(y[table], x[table] - cost);
        assert!(y[table] >= 0.0);
        close(y.iter().sum(), x.iter().sum());
        assert_eq!(a.st.month_stats.hh_got.data, b.st.month_stats.hh_got.data);
        assert_eq!(a.st.inv.data, b.st.inv.data);
        assert_eq!(a.st.hh_cash, b.st.hh_cash);
        assert_eq!(a.st.merch_cash, b.st.merch_cash);
    }
    assert!(reached_floor, "one household must have enough grain between both orders");
    assert!(still_short, "one household must be short even after changing its plan");
    assert!(bill > 0.0);
    let x = a.st.wants.years.last().unwrap();
    let y = b.st.wants.years.last().unwrap();
    close(y.food, x.food + moved);
    assert_eq!(y.food_asked, x.food_asked);
    assert_eq!(y.food_all, x.food_all);
    sim::end_year(&mut a);
    sim::end_year(&mut b);
    let x = accounts::island_year(&a.st).unwrap();
    let y = accounts::island_year(&b.st).unwrap();
    close(y.need_households[0], x.need_households[0] + bill);
    close(y.need_households[table], x.need_households[table] - bill);
    assert_eq!(x.need_landlords, y.need_landlords);
}

#[test]
fn warmth_counts_only_delivered_fuel_including_the_second_choice_at_sale_prices() {
    use isostate_core::ledger::{Buyer, Trade};
    let mut p = params(1751, false);
    p.wants.facts = true;
    let mut sim = sim::try_start(&p, default_content()).unwrap();
    let c = &sim.content;
    let wood = c.gi("timber");
    let coal = c.gi("coal");
    let heat = c.service_name.iter().position(|v| v == "warmth").unwrap();
    let cold = sim.st.town_active.iter().position(|&a| a).unwrap();
    // The first order is entirely coal. One town has none, with only
    // timber to spare. Some timber is already needed for other purposes.
    for t in 0..sim.st.T_max {
        for &(g, v) in &c.servers[heat] {
            sim.st.price[(t, g)] = if g == coal { 0.0001 * v } else { 0.3 * v };
            sim.st.inv[(t, g)] = if g == wood || (g == coal && t != cold) { 1e7 * sim.st.pop[t] } else { 0.0 };
        }
    }
    let month = |p: &Params| {
        let mut st = sim.st.clone();
        let ledger = econ::month_ledger(&mut st, c, p);
        let got = ledger.got((Buyer::Households, Trade::Day)).unwrap().clone();
        (st.wants.years.pop().unwrap(), got)
    };
    let (a, first) = month(&p);
    p.fuel.ration = true;
    let (b, primary) = month(&p);
    p.fuel.fallback = true;
    let (d, extra) = month(&p);
    let close = |u: f64, v: f64| assert!((u - v).abs() <= 1e-10 * u.abs().max(v.abs()).max(1.0), "{u} != {v}");
    assert!(primary[(cold, wood)] > 0.0 && extra[(cold, wood)] > primary[(cold, wood)]);
    for (year, got) in [(&a, &first), (&b, &primary), (&d, &extra)] {
        let (mut service, mut bill, mut short) = (0.0, 0.0, 0.0);
        for t in 0..sim.st.T_max {
            if !sim.st.town_active[t] { continue; }
            let firewood = got[(t, wood)] - primary[(t, wood)];
            let actual = got[(t, coal)] * c.props[(coal, heat)] + firewood * c.props[(wood, heat)];
            service += actual;
            bill += got[(t, coal)] * sim.st.price[(t, coal)] + firewood * sim.st.price[(t, wood)];
            if actual < sim.st.pop[t] * c.subsistence[heat] { short += sim.st.pop[t]; }
        }
        close(year.warmth, service);
        close(year.warmth_paid, bill);
        close(year.warmth_below, short);
        close(year.warmth_asked, a.warmth_asked);
        assert!(year.warmth < year.warmth_asked);
    }
    assert!(d.warmth > b.warmth && d.warmth_paid > b.warmth_paid);
}

#[test]
fn watching_an_island_with_both_parts_off_leaves_the_run_unchanged() {
    for landfall in [false, true] {
        let mut p = params(1751, landfall);
        let off = sim::run_with(&p, default_content(), false, true).unwrap();
        p.wants.facts = true;
        p.wants.meals = true; // inert while the rule is off
        p.wants.meals_first = true;
        let watched = sim::run_with(&p, default_content(), false, true).unwrap();
        assert!(events_json(&off) == events_json(&watched) && series_csv(&off) == series_csv(&watched));
        assert!(!wants::facts(&watched).is_empty() && watched.state.wants.purse.is_empty());
        p.wants = wants::WantsParams { enabled: true, room: false, ends: false, paced_orders: true, ..Default::default() };
        let neither = sim::run_with(&p, default_content(), false, true).unwrap();
        assert!(events_json(&off) == events_json(&neither) && series_csv(&off) == series_csv(&neither));
    }
}

// ---------------------------------------------------------------- room on two towns

struct Two {
    st: State,
    C: Content,
    P: Params,
    sub: Vec<f64>,
    /// money into the purses, paid to the builders, paid out
    rent_in: f64,
    builders: f64,
    out: f64,
}

/// Two towns at the content's base prices, with `pop` heads and `y` baskets a head each.
fn two(pop: [f64; 2]) -> Two {
    let C = game_content();
    let mut P = default_params();
    P.wants.enabled = true;
    let mut st = State { T_max: 2, ..State::default() };
    st.town_active = vec![true; 2];
    st.pop = pop.to_vec();
    st.urban_pop = vec![0.0; 2];
    st.price = Mat::from_vec(2, C.G, (0..2).flat_map(|_| C.base_price.clone()).collect());
    let (_, unit) = econ::service_mix_widths(&st.price, &C.props, &tree::widths(&C, &P));
    let sub = (0..2).map(|t| (0..C.S).map(|s| C.subsistence[s] * unit[(t, s)]).sum()).collect();
    Two { st, C, P, sub, rent_in: 0.0, builders: 0.0, out: 0.0 }
}

impl Two {
    /// A month at `y` baskets a head, the ground charge `urban` of the budget,
    /// the builders giving `fill` of what is asked. Returns the rent paid.
    fn month(&mut self, y: [f64; 2], urban: f64, fill: f64) -> wants::Rent {
        let (st, C, P) = (&mut self.st, &self.C, &self.P);
        let pc: Vec<f64> = (0..2).map(|t| y[t] * self.sub[t]).collect();
        let budgets: Vec<f64> = (0..2).map(|t| pc[t] * st.pop[t] / (1.0 - urban)).collect();
        let urban_pay: Vec<f64> = (0..2).map(|t| budgets[t] * urban).collect();
        let lord_pop: Vec<f64> = st.pop.iter().map(|p| P.lord_share * p).collect();
        let lpc: Vec<f64> = pc.iter().map(|p| 10.0 * p).collect();
        let lord_budget: Vec<f64> = (0..2).map(|t| lpc[t] * lord_pop[t]).collect();
        let r = wants::room_month(st, C, P, &budgets, &urban_pay, &pc, &lord_budget, &lpc, &lord_pop, &self.sub).unwrap();
        for t in 0..2 {
            assert!(r.hh[t] + urban_pay[t] <= 0.5 * budgets[t] * (1.0 + 1e-12), "the cap");
        }
        let mut line = wants::order(st, C, P, &self.sub);
        if let Some(l) = &mut line {
            l.got = l.ask.clone();
            l.got.data.iter_mut().for_each(|v| *v *= fill);
        }
        for t in 0..2 {
            st.wants.purse[t] += r.hh[t] + r.lords[t];
            self.rent_in += r.hh[t] + r.lords[t];
        }
        let (mut merch, mut sales) = (vec![0.0; 2], vec![0.0; 2]);
        let out = wants::close_month(st, C, P, line.as_ref(), &mut merch, &mut sales).unwrap();
        self.builders += merch.iter().sum::<f64>();
        self.out += out.iter().sum::<f64>();
        assert!(st.wants.purse.iter().all(|&p| p >= 0.0), "a purse below nought");
        let kept: f64 = st.wants.purse.iter().sum();
        assert!((self.rent_in - self.builders - self.out - kept).abs() <= 1e-9 * self.rent_in.max(1.0), "the purse lost money");
        r
    }

    /// The room wanted at the rent that pays for new room, town `t`.
    fn wanted_at_rest(&self, t: usize) -> f64 {
        let (C, P, w) = (&self.C, &self.P, &self.st.wants);
        let u = wants::user_cost(C, P, wants::build_cost(C, P, self.st.price.row(t)).0);
        self.st.pop[t] * wants::want(P, w.y[t], u, self.sub[t]) + P.lord_share * self.st.pop[t] * wants::want(P, w.y_l[t], u, self.sub[t])
    }
}

#[test]
fn a_town_at_rest_stays_at_rest_for_a_hundred_years() {
    let mut s = two([1000.0, 4000.0]);
    s.month([2.0, 5.0], 0.0, 1.0);
    let (h0, r0) = (s.st.wants.room.clone(), s.st.wants.rent.clone());
    let u = wants::user_cost(&s.C, &s.P, wants::build_cost(&s.C, &s.P, s.st.price.row(0)).0);
    assert!(((r0[0] - u) / u).abs() < 1e-12, "it opens at the rent that pays for new room");
    for _ in 0..1200 {
        s.month([2.0, 5.0], 0.0, 1.0);
    }
    for t in 0..2 {
        let w = &s.st.wants;
        assert!(((w.room[t] - h0[t]) / h0[t]).abs() < 1e-9, "room {} from {}", w.room[t], h0[t]);
        assert!(((w.rent[t] - r0[t]) / r0[t]).abs() < 1e-9, "rent {} from {}", w.rent[t], r0[t]);
        assert!(w.order[t] < 1e-9 * h0[t], "order {}", w.order[t]);
    }
    // the ask at rest is the month's wear and repair of the room let
    let line = wants::order(&mut s.st, &s.C, &s.P, &s.sub.clone()).unwrap();
    let per = s.C.room_builds[0].1;
    let m2 = line.ask[(0, 0)] * per;
    let want = (1.0 / s.C.room_life + s.P.wants.upkeep) * s.st.wants.room[0] / 12.0;
    assert!(((m2 - want) / want).abs() < 1e-9, "asked {m2} m2, wear and repair {want}");
    // and a house sells at about fourteen years' purchase
    let c = wants::build_cost(&s.C, &s.P, s.st.price.row(0)).0;
    let yp = c / (12.0 * s.st.wants.rent[0]);
    assert!((yp - 1.0 / (0.04 + 1.0 / 60.0 + 0.015)).abs() < 1e-6, "years' purchase {yp}");
}

#[test]
fn paced_orders_count_a_shortfall_once_and_release_the_cash_when_it_passes() {
    let mut s = two([1000.0, 1000.0]);
    assert!(!s.P.wants.paced_orders);
    s.P = s.P.with_toml_overrides("[wants]\npaced_orders = true\n").unwrap();
    assert!(s.P.wants.paced_orders);
    let baskets = [2.0, 2.0];
    s.month(baskets, 0.0, 1.0);
    let cost = wants::build_cost(&s.C, &s.P, s.st.price.row(0)).0;
    // Builders cannot deliver for ten years. More heads arrive in the first
    // town. Each month's request includes just its share of the missing floor.
    s.st.pop[0] *= 2.0;
    s.P.wants.adjust_years = 3.0;
    for _ in 0..120 {
        let before = s.st.wants.room[0];
        s.month(baskets, 0.0, 0.0);
        let w = &s.st.wants;
        let target = s.wanted_at_rest(0);
        let renew = w.let_room[0] / (12.0 * s.C.room_life);
        let want = renew + (target - before) / 36.0;
        assert!(target > before && (w.order[0] - want).abs() < 1e-10 * want);
    }
    // A previous queue does not stand for contracted work. Once the heads
    // leave, keep only the current month's renewal and repair in the purse.
    let held = s.st.wants.purse[0];
    s.st.pop[0] = 500.0;
    s.month(baskets, 0.0, 0.0);
    let w = &s.st.wants;
    let target = s.wanted_at_rest(0);
    assert!(target < w.room[0]);
    let renew = w.let_room[0].min(target) / (12.0 * s.C.room_life);
    assert!((w.order[0] - renew).abs() < 1e-10);
    assert!((w.purse[0] - cost * (renew + w.repair[0])).abs() < 1e-8);
    assert!(w.purse[0] < held);
    // At full service the old expansion is gone. Repairs consume goods,
    // while standing room changes only by wear and the new renewal.
    let before = w.room[0];
    s.month(baskets, 0.0, 1.0);
    let w = &s.st.wants;
    let renewed = w.let_room[0].min(target) / (12.0 * s.C.room_life);
    assert!((w.room[0] - before * (1.0 - 1.0 / (12.0 * s.C.room_life)) - renewed).abs() < 1e-8);
}

#[test]
fn only_paced_orders_let_an_old_request_lapse_before_the_market_sees_it() {
    let mut s = two([1000.0, 1000.0]);
    s.month([2.0, 2.0], 0.0, 1.0);
    s.st.wants.order[0] = 500.0;
    s.st.wants.purse[0] = 1e6;
    let mut old = s.st.clone();
    let queued = wants::order(&mut old, &s.C, &s.P, &s.sub).unwrap();
    s.P.wants.paced_orders = true;
    let paced = wants::order(&mut s.st, &s.C, &s.P, &s.sub).unwrap();
    let m2 = s.C.room_builds[0].1;
    assert!(((queued.ask[(0, 0)] - paced.ask[(0, 0)]) * m2 - 500.0).abs() < 1e-8);
    assert_eq!(queued.ask[(1, 0)], paced.ask[(1, 0)]);
    // Even a month's request can exceed the money on hand.
    s.st.wants.paid[0] = 0.0;
    s.st.wants.paid_l[0] = 0.0;
    s.st.wants.purse[0] = 1.0;
    let limited = wants::order(&mut s.st, &s.C, &s.P, &s.sub).unwrap();
    let cost = wants::build_cost(&s.C, &s.P, s.st.price.row(0)).0;
    assert!((limited.ask[(0, 0)] * m2 * cost - 1.0).abs() < 1e-12);
}

#[test]
fn a_new_town_takes_its_donors_rent_but_puts_up_its_own_room() {
    let mut s = two([1000.0, 0.0]);
    s.month([2.0, 2.0], 0.0, 1.0);
    let old = s.st.clone();
    s.st.pop[1] = 100.0;
    wants::found_town(&mut s.st, 1, 0);
    assert_eq!(s.st.wants.rent[1], old.wants.rent[0]);
    assert_eq!(s.st.wants.room[1], 0.0);
    assert_eq!(s.st.wants.purse, old.wants.purse);
    s.month([2.0, 2.0], 0.0, 1.0);
    assert_eq!(s.st.wants.years.last().unwrap().shacks, 100.0 * s.P.wants.h_ref);
    assert_eq!(old.wants.room[1], 0.0);
}

#[test]
fn vacancy_observes_the_stock_that_was_offered_before_wear_and_deliveries() {
    let mut s = two([2000.0, 2000.0]);
    s.month([2.0, 2.0], 0.0, 0.0);
    let y = s.st.wants.years.last().unwrap();
    assert!(y.standing >= y.let_room);
    assert!(y.let_room > s.st.wants.room.iter().sum::<f64>());
    assert!(y.let_room > 0.999999 * y.standing);
    let standing = y.standing;
    let before: f64 = s.st.wants.room.iter().sum();
    s.month([2.0, 2.0], 0.0, 1.0);
    let y = s.st.wants.years.last().unwrap();
    assert_eq!(y.standing, standing + before);
    assert!(y.standing >= y.let_room);
}

#[test]
fn rent_clears_room_crowds_pro_rata_and_empty_room_wears() {
    // the heads of town 0 halve: its rent falls toward the rent that lets its room
    let mut s = two([2000.0, 2000.0]);
    s.month([2.0, 2.0], 0.0, 1.0);
    let (h0, r0) = (s.st.wants.room[0], s.st.wants.rent[0]);
    s.st.pop[0] = 1000.0;
    let mut last = r0;
    for k in 0..24 {
        s.month([2.0, 2.0], 0.0, 1.0);
        let r = s.st.wants.rent[0];
        // (it falls while the heads take up the room; later the room wears, unrenewed, and it may rise)
        assert!(k >= 6 || r <= last * (1.0 + 1e-12), "month {k}: rent rose from {last} to {r}");
        last = r;
    }
    assert!(last < 0.5 * r0, "rent {last} against {r0}");
    for _ in 0..120 {
        s.month([2.0, 2.0], 0.0, 1.0);
    }
    assert!(s.st.wants.room[0] < h0 * 0.97, "the room did not wear: {} of {h0}", s.st.wants.room[0]);
    // the heads of town 1 double: crowded at once, then built up, not past the room wanted at rest
    let wanted0 = s.wanted_at_rest(1);
    s.st.pop[1] = 4000.0;
    s.month([2.0, 2.0], 0.0, 1.0);
    let w = &s.st.wants;
    let h = wants::want(&s.P, w.y[1], w.rent[1], s.sub[1]);
    let hl = wants::want(&s.P, w.y_l[1], w.rent[1], s.sub[1]);
    assert!(w.taken[1] < h && ((w.taken[1] / h) - (w.taken_l[1] / hl)).abs() < 1e-12, "crowding is pro rata");
    assert!(w.let_room[1] <= w.room[1] * (1.0 + 1e-12));
    let mut most: f64 = 0.0;
    for _ in 0..12 * 40 {
        s.month([2.0, 2.0], 0.0, 1.0);
        let aim = s.wanted_at_rest(1);
        most = most.max(s.st.wants.room[1] / aim);
    }
    assert!(s.st.wants.room[1] > 1.5 * wanted0, "built up: {} against {wanted0}", s.st.wants.room[1]);
    assert!(most < 1.01, "the room overshot what is wanted at rest by {most}");
    // the cap: with the ground charge at nearly half the budget, the room's rent gives way
    let r = s.month([2.0, 2.0], 0.45, 1.0);
    assert!(r.hh[0] > 0.0);
}
