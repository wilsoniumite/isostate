//! The probe of joint products (docs/designs/matter-probe.md at v0.6.0): each case's programme gives the answer
//! its module states, a short run of each case under both arms and both readings keeps the books to
//! 1e-9 in every month, and two runs are the same to the bit.

use isostate_matter::bench_cases;
use isostate_matter::bench_core::{self as core, Arm, Capacity, Flow, Settings};

#[test]
fn each_programme_gives_its_stated_answer() {
    for c in bench_cases::all() {
        bench_cases::check(&c).unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn the_books_close_in_every_month() {
    for c in bench_cases::all() {
        let lp = bench_cases::check(&c).unwrap();
        let sh = core::Shape::of(&c.problem, &c.main);
        for cap in [Capacity::Demand(core::GROW_USE), Capacity::Demand(1.0), Capacity::Twice] {
            let k = core::capacity(&c.problem, &sh, cap, &lp.x);
            for arm in [Arm::A, Arm::B] {
                for flow in [Flow::Today, Flow::Offered] {
                    let s = Settings { months: 60, ..Settings::new(arm, flow) };
                    let r = core::run(&c.problem, &c.main, &c.loss, &k, &s);
                    assert_eq!(r.months.len(), 61);
                    for (t, m) in r.months.iter().enumerate().skip(1) {
                        assert!(m.books <= 1e-9, "{} {cap:?} {arm:?} {flow:?}: the books are out by {} in month {t}", c.name, m.books);
                        for g in 0..c.goods.len() {
                            let gap = m.made[g] - (m.sold[g] + m.thrown[g] + m.lost[g] + (m.stock[g] - r.months[t - 1].stock[g]));
                            assert!(gap.abs() <= 1e-9, "{} {arm:?} {flow:?}: {} out by {gap} in month {t}", c.name, c.goods[g]);
                            assert!(m.price[g] > 0.0 && m.price[g].is_finite());
                        }
                        // arm A throws nothing away
                        if arm == Arm::A {
                            assert!(m.thrown.iter().all(|&x| x == 0.0));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn two_runs_are_bit_identical() {
    for c in bench_cases::all() {
        let lp = bench_cases::check(&c).unwrap();
        let sh = core::Shape::of(&c.problem, &c.main);
        let k = core::capacity(&c.problem, &sh, Capacity::Demand(core::GROW_USE), &lp.x);
        for arm in [Arm::A, Arm::B] {
            let s = Settings { months: 120, ..Settings::new(arm, Flow::Offered) };
            let a = core::run(&c.problem, &c.main, &c.loss, &k, &s);
            let b = core::run(&c.problem, &c.main, &c.loss, &k, &s);
            let bits = |r: &core::Run| -> Vec<u64> { r.months.iter().flat_map(|m| m.price.iter().chain(&m.stock).chain(&m.q).chain(&m.hours).chain(&m.rent).chain(&m.thrown).map(|x| x.to_bits())).collect() };
            assert_eq!(bits(&a), bits(&b), "{} {arm:?}: two runs differ", c.name);
        }
    }
}

// ---- step 2: capacity following use, demand by need, matter's own rows

/// The game's needs, read from `data/content.toml` at run time (never compiled in).
fn content() -> String {
    let path = format!("{}/../../data/content.toml", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn needs() -> Vec<core::Need> {
    core::needs_from_content(&content(), 6, &["food", "clothing"]).unwrap()
}

/// A case with households (the bar's lines for step 2): a budget of twice the subsistence bundle at the
/// opening prices, and the fixed demand of each good that serves a need what they ask at those prices.
fn with_households(c: &mut bench_cases::Case) -> core::Households {
    let base = core::whole_cost(&c.problem);
    let mut hh = core::Households { heads: c.heads, budget: 0.0, needs: needs(), props: c.serves.clone() };
    hh.budget = 2.0 * hh.subsistence_cost(&base);
    let asks = hh.asks(&base, c.goods.len(), 1.0);
    for &(g, _, _) in &c.serves {
        c.problem.demand[g] = asks[g];
    }
    hh
}

/// Each month's books to 1e-9 (relative to the good's make and stock where a case's quantities run to
/// the hundred thousand), and every price above nought and finite.
fn books_close(r: &core::Run, what: &str, relative: bool) {
    for (t, m) in r.months.iter().enumerate().skip(1) {
        let gap = if relative { m.books_rel } else { m.books };
        assert!(gap <= 1e-9, "{what}: the books are out by {gap} in month {t}");
        for g in 0..m.price.len() {
            assert!(m.price[g] > 0.0 && m.price[g].is_finite(), "{what}: price {g} is {} in month {t}", m.price[g]);
        }
    }
}

fn bits(r: &core::Run) -> Vec<u64> {
    r.months.iter().flat_map(|m| m.price.iter().chain(&m.stock).chain(&m.q).chain(&m.hours).chain(&m.rent).chain(&m.thrown).chain(&m.capacity).chain(&m.wanted).map(|x| x.to_bits())).collect()
}

#[test]
fn the_game_s_needs_are_read_at_run_time() {
    let n = needs();
    assert_eq!(n.len(), 2);
    assert!(n.iter().all(|x| x.sub > 0.0 && x.share > 0.0 && x.share < 1.0 && x.theta > 0.0), "{n:?}");
    let (grain_t, food) = core::content_good(&content(), "grain", "food").unwrap();
    let (wool_t, clothing) = core::content_good(&content(), "wool", "clothing").unwrap();
    assert!(grain_t > 0.0 && food > 0.0 && wool_t > 0.0 && clothing > 0.0);
}

#[test]
fn each_way_counted_once_is_step_one_s_whole_demand_on_the_hand_cases() {
    for c in bench_cases::all() {
        let sh = core::Shape::of(&c.problem, &c.main);
        let (once, ok) = core::whole_demand_once(&c.problem, &sh);
        assert!(ok, "{}", c.name);
        let step1 = core::whole_demand(&c.problem, &sh);
        for g in 0..once.len() {
            assert!((once[g] - step1[g]).abs() <= 1e-12 * step1[g].abs().max(1.0), "{}: {} {} against {}", c.name, c.goods[g], once[g], step1[g]);
        }
    }
}

#[test]
fn the_households_spend_their_budget_and_ask_more_of_what_is_cheaper() {
    let mut c = bench_cases::with_fields(2);
    let hh = with_households(&mut c);
    let base = core::whole_cost(&c.problem);
    let asks = hh.asks(&base, c.goods.len(), 1.0);
    // spending on the two needs: subsistence plus their marginal shares of what is above it, at most the budget
    let spent: f64 = (0..c.goods.len()).map(|g| asks[g] * base[g]).sum::<f64>() / hh.heads;
    assert!(spent > 0.0 && spent <= hh.budget * (1.0 + 1e-12), "spent {spent} of {}", hh.budget);
    // grain cheaper: more grain asked, less mutton
    let mut cheap = base.clone();
    cheap[2] *= 0.8;
    let a2 = hh.asks(&cheap, c.goods.len(), 1.0);
    assert!(a2[2] > asks[2] && a2[1] < asks[1]);
}

#[test]
fn step_two_s_runs_keep_their_books_and_repeat_to_the_bit() {
    // the hand cases with fields, by need and fixed, capacity frozen and following use, each arm and reading,
    // shocked up a tenth at month 60 and run to month 96
    for flocks in [2, 1] {
        let mut c = bench_cases::with_fields(flocks);
        let hh = with_households(&mut c);
        let sh = core::Shape::of(&c.problem, &c.main);
        let (k, ok) = core::capacity_once(&c.problem, &sh, core::GROW_USE);
        assert!(ok);
        for review in [false, true] {
            for need in [false, true] {
                for arm in [Arm::A, Arm::B] {
                    for flow in [Flow::Today, Flow::Offered] {
                        let s = Settings { months: 96, review, ..Settings::new(arm, flow) };
                        let o = core::Opts { plant: None, labour_share: None, demand: if need { core::Demand::Need(hh.clone()) } else { core::Demand::Fixed }, shock: Some((60, 1.1)), shock_goods: vec![true; c.goods.len()] };
                        let a = core::run_with(&c.problem, &c.main, &c.loss, &k, &s, &o);
                        let what = format!("{} review {review} need {need} {arm:?} {flow:?}", c.name);
                        books_close(&a, &what, false);
                        if arm == Arm::A {
                            assert!(a.months.iter().all(|m| m.thrown.iter().all(|&x| x == 0.0)), "{what}: arm A threw something away");
                        }
                        let b = core::run_with(&c.problem, &c.main, &c.loss, &k, &s, &o);
                        assert_eq!(bits(&a), bits(&b), "{what}: two runs differ");
                    }
                }
            }
        }
    }
}

#[test]
fn a_real_case_keeps_its_books_and_repeats_to_the_bit() {
    // the refinery and the coke ovens, cut from s1-all at 1900, capacity following use, matter's plant
    let b = isostate_matter::bench::build("s1-all", &isostate_matter::bench::island_world());
    let cap = isostate_matter::principles::step("1900");
    let mut c = bench_cases::fuels(&b.menu, &cap);
    c.main = core::named_for_demand(&c.problem, &c.main);
    let sh = core::Shape::of(&c.problem, &c.main);
    let (k, ok) = core::capacity_once(&c.problem, &sh, core::GROW_USE);
    assert!(ok);
    assert!(sh.outs.iter().filter(|o| o.len() > 1).count() >= 2, "the case keeps its two joint rows");
    let plant: Vec<f64> = core::plant_from_hours(c.plant_h.as_ref().unwrap(), 0.06).into_iter().map(|x| x.unwrap_or(0.0)).collect();
    let share: Vec<f64> = c.plant_h.as_ref().unwrap().iter().zip(c.labour_h.as_ref().unwrap()).map(|(&p, &l)| if p + l > 0.0 { l / (p + l) } else { 1.0 }).collect();
    let mut mask = vec![false; c.goods.len()];
    for &g in &c.shocked {
        mask[g] = true;
    }
    for arm in [Arm::A, Arm::B] {
        let s = Settings { months: 96, review: true, ..Settings::new(arm, Flow::Offered) };
        let o = core::Opts { plant: Some(plant.clone()), labour_share: Some(share.clone()), demand: core::Demand::Fixed, shock: Some((60, 0.9)), shock_goods: mask.clone() };
        let a = core::run_with(&c.problem, &c.main, &c.loss, &k, &s, &o);
        books_close(&a, &format!("fuels {arm:?}"), true);
        let b2 = core::run_with(&c.problem, &c.main, &c.loss, &k, &s, &o);
        assert_eq!(bits(&a), bits(&b2), "fuels {arm:?}: two runs differ");
    }
}

#[test]
fn the_rule_copies_the_core() {
    // a stock of nothing and a crumb are no glut; four months of sales take all, eight nothing
    assert_eq!(core::take_from(0.0, 1.0, 10.0), 1.0);
    assert_eq!(core::take_from(0.05, 0.0, 10.0), 1.0);
    assert_eq!(core::take_at(4.0, 1.0), 1.0);
    assert_eq!(core::take_at(6.0, 1.0), 0.5);
    assert_eq!(core::take_at(8.0, 1.0), 0.0);
    // the gap is one on bare shelves, nought at two months, toward minus one beyond
    assert_eq!(core::price_gap(0.0, 1.0), 1.0);
    assert_eq!(core::price_gap(2.0, 1.0), 0.0);
    assert_eq!(core::price_gap(4.0, 1.0), -0.5);
    // a works runs at half its capacity at a margin of 0.03, and the held margin inverts the use
    assert!((core::sigmoid((0.03 - core::TARGET_MARGIN) / core::BAND) - 0.5).abs() < 1e-15);
    for u in [0.1, 0.3, 0.5, 0.65, 0.9] {
        assert!((core::sigmoid((core::held_margin(u) - core::TARGET_MARGIN) / core::BAND) - u).abs() < 1e-12);
    }
    // a price moves at most 0.12 in logs a month, and never below its floor
    let (mut a, mut p) = (1.0, 1.0);
    core::mark(&mut a, &mut p, 1.0, 1.0, 0.05, 40.0, 0.0);
    assert!((p - 0.12f64.exp()).abs() < 1e-12 && (a - 0.11f64.exp()).abs() < 1e-12);
    let (mut a, mut p) = (0.051, 0.051);
    core::mark(&mut a, &mut p, -1.0, -1.0, 0.05, 40.0, 0.0);
    assert_eq!((a, p), (0.05, 0.05));
    // the whole-cost price of the refinery's petrol is its whole cost over its share
    let c = bench_cases::refinery();
    let base = core::whole_cost(&c.problem);
    assert!((base[1] - 1.5 / 0.45).abs() < 1e-12 && (base[2] - 5.0).abs() < 1e-12);
}

// ---- the verdict of 14 December: what the trace reads, and step 1's result standing

#[test]
fn the_trace_holds_what_the_price_rule_read() {
    // each month's gap and imbalance are the rule's own, recomputed from the record: the stock against two
    // months of the smoothed sales, and the asked against what the flow term counted as arriving
    for c in bench_cases::all() {
        let lp = bench_cases::check(&c).unwrap();
        let sh = core::Shape::of(&c.problem, &c.main);
        let k = core::capacity(&c.problem, &sh, Capacity::Demand(core::GROW_USE), &lp.x);
        for arm in [Arm::A, Arm::B] {
            for flow in [Flow::Today, Flow::Offered] {
                let s = Settings { months: 60, ..Settings::new(arm, flow) };
                let r = core::run(&c.problem, &c.main, &c.loss, &k, &s);
                for m in r.months.iter().skip(1) {
                    assert_eq!(m.use_sig.len(), sh.nr);
                    for g in 0..c.goods.len() {
                        assert_eq!(m.gap[g], core::price_gap(m.stock[g], m.sales[g]), "{} {arm:?} {flow:?}", c.name);
                        let (a, b) = (m.asked[g], m.arriving[g]);
                        let imb = if a + b > 1e-9 { (a - b) / (a + b).max(1e-9) } else { 0.0 };
                        assert_eq!(m.imbalance[g], imb, "{} {arm:?} {flow:?}", c.name);
                        // read as offered under arm B, what arrives is everything made, refused or not
                        if arm == Arm::B && flow == Flow::Offered {
                            assert_eq!(m.arriving[g], m.made[g]);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn an_unwanted_co_product_reaches_nought_only_when_the_flow_is_read_as_offered() {
    // step 1's result, which the verdict of 14 December keeps: under arm B, at the stated capacity rule with fixed
    // demand and the core's flow term and markup, the one flock's wool and the refinery's diesel and heavy oil count
    // as nought (under a thousandth of their base) by month 300 when the flow term reads what was offered, and are
    // still above that mark when it reads what entered the merchants' stock
    for c in [bench_cases::one_sheep(), bench_cases::refinery()] {
        let lp = bench_cases::check(&c).unwrap();
        let sh = core::Shape::of(&c.problem, &c.main);
        let k = core::capacity(&c.problem, &sh, Capacity::Demand(core::GROW_USE), &lp.x);
        let unwanted: Vec<usize> = (0..c.goods.len()).filter(|&g| sh.co[g] && lp.prices[g] <= 1e-9).collect();
        assert!(!unwanted.is_empty(), "{} has an unwanted co-product", c.name);
        for flow in [Flow::Today, Flow::Offered] {
            let r = core::run(&c.problem, &c.main, &c.loss, &k, &Settings::new(Arm::B, flow));
            for &g in &unwanted {
                let ratio = r.months[300].price[g] / r.base[g];
                match flow {
                    Flow::Offered => assert!(ratio < core::NOUGHT, "{} {}: {ratio} of base at month 300, read as offered", c.name, c.goods[g]),
                    Flow::Today => assert!(ratio > core::NOUGHT, "{} {}: {ratio} of base at month 300, read today", c.name, c.goods[g]),
                }
            }
        }
    }
}
