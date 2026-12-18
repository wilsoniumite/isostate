//! Shops are counted (docs/rules/works.md, L; W2 of docs/designs/works.md):
//! the shops of a counted step on one cell are one record, and that must not
//! change the story. The same trade played counted and played one by one
//! (`works.counted_hands` 0) is held to come out the same: its prices, its
//! output and its hands.
//!
//! "The same" is measured against a change that means nothing. A history to
//! 1900 is long enough for the last digit of one number to send it down
//! another road: the hurdle moved by one part in a million million moves the
//! output of a good by about a third on planet 7, and its price by as much
//! (measured on 18 December 2026). So each island is played four times: one
//! by one, counted, and one by one with the hurdle nudged up and down by that
//! much. The three distances among the three played one by one are what a
//! change that means nothing does; counting is held to move the islands no
//! further than a quarter beyond that, on the mean of the six islands (one
//! island alone says little: planet 3's landfall moves by half its output for
//! a nudge). If it moves them further, counting is wrong, and `counted_hands`
//! is not to be tuned until it agrees.
//!
//! The whole of it, twenty-four islands to 1900 side by side, takes about ten
//! minutes of the clock on a machine with twenty-four processors free:
//!
//! ```text
//! cargo test -p isostate-core --release --test all works_counted:: -- --ignored --nocapture
//! ```
#![allow(non_snake_case)]

use isostate_core::*;

/// What a played island comes to over its last ten years.
struct Played {
    /// Each good's output a month and its price, the means of the decade
    /// (the price nought where it had none).
    goods: Vec<(f64, f64)>,
    /// The hands at work in each method's works, the mean of the decade's year ends.
    hands: Vec<f64>,
    /// The works open at the end, and the shops they stand for.
    records: usize,
    shops: f64,
}

fn play(seed: u64, start: &str, end: i64, counted_hands: f64, nudge: f64) -> Played {
    let mut P = default_params();
    P.seed = seed;
    landfall::set_start(&mut P, start).unwrap();
    P.end_year = Some(end);
    P.works.counted_hands = counted_hands;
    // the change that means nothing: the hurdle by one part in a million million, or none
    P.hurdle *= 1.0 + nudge;
    let mut sim = sim::start(&P, default_content());
    let M = sim.content.M;
    let mut hands = vec![0.0; M];
    while sim.year <= end {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("planet {seed}, {start}: {e}"));
        if sim.year - 1 > end - 10 {
            let st = &sim.st;
            for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
                hands[st.method(f)] += st.f_labor[f] / 10.0;
            }
        }
    }
    let (st, C) = (&sim.st, &sim.content);
    let mean = |name: String| {
        let v: Vec<f64> = (end - 9..=end).map(|y| observer::annual(st.series.get(&name), C.start_year, y)).filter(|v| v.is_finite()).collect();
        if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
    };
    let goods = (0..C.G).map(|g| (mean(format!("out_{}", C.good_name[g])), mean(format!("price_{}", C.good_name[g])))).collect();
    let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
    Played { goods, hands, records: alive.len(), shops: alive.iter().map(|&f| st.shops(f)).sum() }
}

/// How far island `a` is from island `b`: the output of its goods, each
/// weighed by its value in `b` (the sum of the differences over the sum of
/// the outputs); their prices (the mean distance of the logarithms, weighed
/// the same); and the hands of each method (the sum of the differences over
/// the hands).
fn distance(a: &Played, b: &Played) -> [f64; 3] {
    let (mut dq, mut q, mut dp, mut w) = (0.0, 0.0, 0.0, 0.0);
    for (&(qa, pa), &(qb, pb)) in a.goods.iter().zip(&b.goods) {
        if pb > 0.0 {
            dq += (qa - qb).abs() * pb;
            q += qb * pb;
            if pa > 0.0 && qb > 0.0 {
                dp += isostate_globe::m::ln(pa / pb).abs() * qb * pb;
                w += qb * pb;
            }
        }
    }
    let dh: f64 = a.hands.iter().zip(&b.hands).map(|(x, y)| (x - y).abs()).sum();
    [dq / q.max(1e-300), dp / w.max(1e-300), dh / b.hands.iter().sum::<f64>().max(1e-300)]
}

#[test]
fn a_counted_works_stands_for_its_shops() {
    // a short game: the shops that join a counted works are counted in it, a
    // named works stands for one, and the island's money still balances
    // (`run_year` checks it every month)
    let mut P = test_params();
    P.end_year = Some(1760);
    let mut sim = sim::start(&P, test_content());
    while sim.year <= 1760 {
        sim::run_year(&mut sim).unwrap();
    }
    let (st, C) = (&sim.st, &sim.content);
    let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
    assert!(!alive.is_empty());
    for &f in &alive {
        let n = st.shops(f);
        assert!(n >= 1.0 && n.fract() == 0.0, "works {f} stands for {n} shops");
        if !works::is_counted(st, C, &sim.params, f) {
            assert_eq!(n, 1.0, "a named works is one");
        }
        assert!(st.f_joined[f] <= st.f_order_K[f] + 1e-9, "what its new shops build is on its order");
    }
    // played one by one, every works is one shop
    P.works.counted_hands = 0.0;
    let mut one = sim::start(&P, test_content());
    while one.year <= 1760 {
        sim::run_year(&mut one).unwrap();
    }
    assert!((0..one.st.F_count).all(|f| one.st.shops(f) == 1.0));
}

#[test]
fn the_least_hands_of_a_step_are_its_usual_size_at_its_hands_a_unit() {
    let C = default_content();
    let P = default_params();
    for m in 0..C.M {
        let l = works::least_hands(&C, m);
        assert!(l.is_finite() && l >= 0.0, "{}", C.method_name[m]);
        assert_eq!(works::counted(&C, &P, m), l < P.works.counted_hands);
    }
    // a smithy is counted, the services' offices are not
    let method = |name: &str| C.method_name.iter().position(|n| n == name).unwrap();
    assert!(works::counted(&C, &P, method("smithy")));
    assert!(!works::counted(&C, &P, method("services")));
    let mut none = P.clone();
    none.works.counted_hands = 0.0;
    assert!((0..C.M).all(|m| !works::counted(&C, &none, m)));
}

#[test]
#[ignore = "twenty-four islands to 1900: about ten minutes on twenty-four processors; the command is in the file's head"]
fn counted_and_one_by_one_are_the_same_trade() {
    let games: Vec<(u64, &str)> = [3, 7, 11].iter().flat_map(|&s| [(s, "settled"), (s, "landfall")]).collect();
    let runs: Vec<[Played; 4]> = std::thread::scope(|sc| {
        let handles: Vec<_> = games
            .iter()
            .map(|&(seed, start)| {
                [
                    sc.spawn(move || play(seed, start, 1900, 0.0, 0.0)),
                    sc.spawn(move || play(seed, start, 1900, 20.0, 0.0)),
                    sc.spawn(move || play(seed, start, 1900, 0.0, 1e-12)),
                    sc.spawn(move || play(seed, start, 1900, 0.0, -1e-12)),
                ]
            })
            .collect();
        handles.into_iter().map(|h| h.map(|t| t.join().unwrap())).collect()
    });
    let names = ["output", "prices", "hands"];
    let (mut counted, mut nudged) = ([0.0; 3], [0.0; 3]);
    println!("island               works (shops)          counted: output prices hands    nudged: output prices hands");
    for (&(seed, start), [one, cnt, up, down]) in games.iter().zip(&runs) {
        let c = distance(cnt, one);
        let (a, b, d) = (distance(up, one), distance(down, one), distance(down, up));
        let n: [f64; 3] = std::array::from_fn(|k| (a[k] + b[k] + d[k]) / 3.0);
        println!(
            "planet {seed:>2} {start:<9} {:>6} -> {:>6} ({:>6.0})    {:>6.3} {:>6.3} {:>6.3}            {:>6.3} {:>6.3} {:>6.3}",
            one.records, cnt.records, cnt.shops, c[0], c[1], c[2], n[0], n[1], n[2]
        );
        for k in 0..3 {
            counted[k] += c[k] / games.len() as f64;
            nudged[k] += n[k] / games.len() as f64;
        }
        assert!(cnt.records < one.records, "planet {seed}, {start}: counting leaves fewer works to play");
    }
    println!("mean                                           {:>6.3} {:>6.3} {:>6.3}            {:>6.3} {:>6.3} {:>6.3}", counted[0], counted[1], counted[2], nudged[0], nudged[1], nudged[2]);
    for k in 0..3 {
        assert!(
            counted[k] <= 1.25 * nudged[k],
            "counting moves the islands' {} by {:.3} on the mean, and a change that means nothing by {:.3}",
            names[k], counted[k], nudged[k]
        );
    }
}
