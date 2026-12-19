//! The reckoning (docs/rules/reckoning.md): the plans read the price on its
//! path to it, its spells give the speed, its four parts add up to each
//! reckoned price, every good with a maker has one in every town that can
//! reach one, and the gauges read it.
#![allow(non_snake_case)]

use isostate_core::reckoning::{self, Source};
use isostate_core::*;

const END: i64 = 1756;

fn params(on: bool) -> Params {
    let mut P = test_params();
    P.end_year = Some(END);
    P.accounts.enabled = true;
    P.reckoning.enabled = on;
    P
}

fn play(on: bool) -> sim::Sim {
    let mut s = sim::start(&params(on), tree::test_content());
    while s.year <= END {
        sim::run_year(&mut s).expect("money is conserved every month");
    }
    s
}

/// With the reckoning off nothing reads it: a plan reads the market's price.
/// With it on, a plan reads each price on its path to the reckoned one, at
/// the speed the region's spells say (docs/rules/works.md, "What a plan reads").
#[test]
fn a_plan_reads_the_price_on_its_path() {
    assert!(default_params().reckoning.enabled, "on under the game's rules");
    let off = play(false);
    assert!(!off.st.reckoning.on && off.st.reckoning.years() == 0);
    assert_eq!(off.st.reckoning.speed, 0.0);
    let t = (0..off.st.T_max).find(|&t| off.st.town_active[t]).unwrap();
    assert_eq!(plans::path(&off.st, &off.params, t, 0, 1.5), 1.5, "no reckoning, no path");

    let mut on = play(true);
    let (G, P) = (on.content.G, on.params.clone());
    let rk = &on.st.reckoning;
    assert!(rk.on && rk.years() > 0 && rk.open.len() == on.st.T_max * G);
    // the speed is one over the median spell of those the years have seen
    let end = on.year - 1;
    let open: Vec<i64> = rk.open.iter().filter(|&&f| f >= 0).map(|&f| end + 1 - f).collect();
    let median = reckoning::median_spell(&rk.closed, open.into_iter()).expect("spells were seen");
    assert_eq!(rk.speed, 1.0 / median);
    let k = plans::gap_share(P.hurdle, P.depreciation, rk.speed);
    assert!(k > 0.0 && k < 1.0);
    let y = reckoning::last(&on.st).unwrap().clone();
    let (mut read, mut none) = (0, 0);
    for t in (0..on.st.T_max).filter(|&t| on.st.town_active[t]) {
        for g in 0..G {
            match y.at(G, t, g) {
                Some(r) => {
                    read += 1;
                    for p in [0.5 * r, r, 40.0 * r] {
                        let want = r + (p - r) * k;
                        assert!((plans::path(&on.st, &P, t, g, p) - want).abs() <= 1e-12 * want, "{} at {t}", on.content.good_name[g]);
                    }
                }
                None => {
                    none += 1;
                    assert_eq!(plans::path(&on.st, &P, t, g, 2.0), 2.0, "no reckoned price: the market's");
                }
            }
        }
    }
    assert!(read > 0, "{read} read on a path, {none} at the market's");
    // before any gap is seen the plan reads the market
    on.st.reckoning.speed = 0.0;
    let (t, g) = (0..on.st.T_max * G).map(|k| (k / G, k % G)).find(|&(t, g)| y.at(G, t, g).is_some()).unwrap();
    assert_eq!(plans::path(&on.st, &P, t, g, 3.0), 3.0);
}

/// A price that fades from `p` to `r` at `s` a year, earned on plant that
/// wears at `wear` and discounted at `rate`, is worth what `r + (p - r) k`
/// would be for ever.
#[test]
fn the_share_of_a_gap_is_what_it_earns_over_the_plants_life() {
    let (rate, wear, s, r, p) = (0.12, 0.04, 0.2, 1.0, 40.0);
    let (mut worth, dy) = (0.0, 1e-3);
    for i in 0..400_000 {
        let y = (i as f64 + 0.5) * dy;
        worth += (-(rate + wear) * y).exp() * (r + (p - r) * (-s * y).exp()) * dy;
    }
    let k = plans::gap_share(rate, wear, s);
    assert!(((rate + wear) * worth - (r + (p - r) * k)).abs() < 1e-6 * p, "{} against {}", (rate + wear) * worth, r + (p - r) * k);
    assert_eq!(plans::gap_share(rate, wear, 0.0), 1.0, "a gap that never closes is earned whole");
    // a site that reads the reckoned prices ties with the hurdle in the reckoning's terms
    let P = default_params();
    assert!((plans::hurdle(&P, plans::SITE_USE, 1.0) - 0.85 * 0.16).abs() < 1e-12);
    assert!((plans::hurdle(&P, 1.0, 1.0) - 0.16).abs() < 1e-12);
}

/// The median spell by the product-limit: the open spells count as lasting
/// at least as long as they have.
#[test]
fn the_median_spell_counts_the_open_ones() {
    let m = |closed: &[i64], open: &[i64]| reckoning::median_spell(closed, open.iter().copied());
    assert_eq!(m(&[], &[]), None);
    assert_eq!(m(&[1, 2, 3], &[]), Some(2.0));
    assert_eq!(m(&[2, 4, 6, 8], &[]), Some(4.0));
    // fewer than half closed: the longest seen
    assert_eq!(m(&[1], &[10, 10]), Some(10.0));
    assert_eq!(m(&[], &[1, 1, 1]), Some(1.0));
    // an open spell of a year leaves the one closed at three the last at risk
    assert_eq!(m(&[3], &[1]), Some(3.0));
    // three open spells of 20 years keep the median past the closed ones of 2
    assert_eq!(m(&[2, 2], &[20, 20, 20]), Some(20.0));
    assert_eq!(m(&[2, 2, 2], &[20, 20]), Some(2.0));
}

#[test]
fn its_parts_add_up_and_every_good_with_a_maker_has_a_price_where_it_can_be_reached() {
    let s = play(true);
    let (st, C) = (&s.st, &s.content);
    let G = C.G;
    let y = reckoning::last(st).expect("a year reckoned");
    assert_eq!(y.year, END);
    let towns: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
    let traded = tree::traded_goods(C);
    let (mut priced, mut made_here, mut brought) = (0, 0, 0);
    for &t in &towns {
        for g in 0..G {
            let Some(p) = y.at(G, t, g) else { continue };
            priced += 1;
            // the four parts add up to it, and none is below nothing
            let x = y.parts_at(G, t, g);
            assert!(x.iter().all(|&v| v >= 0.0 && v.is_finite()), "{} at {t}: {x:?}", C.good_name[g]);
            assert_eq!(x[0] + x[1] + x[2] + x[3], p, "{} at {t}", C.good_name[g]);
            assert!(y.presence[t * G + g] <= x[0] + 1e-12 * p);
            match Source::of_code(y.from[t * G + g], C.M, C.NS) {
                Source::Method(m) => {
                    made_here += 1;
                    assert!(C.method_outputs[m].iter().any(|o| o.0 == g));
                    assert!(st.know[(t, m)] > prices::KNOWN);
                }
                Source::Sector(s) => {
                    made_here += 1;
                    assert!(C.sector_outputs[s].iter().any(|o| o.0 == g));
                }
                Source::Town(u) => {
                    brought += 1;
                    assert!(u != t && st.town_active[u] && y.at(G, u, g).is_some_and(|q| q < p), "{} at {t} from {u}", C.good_name[g]);
                    assert!(x[3] > 0.0, "carriage is paid on what is brought");
                }
                Source::None => panic!("a price with nowhere it comes from"),
            }
        }
    }
    assert!(made_here > 0 && brought > 0, "{made_here} made here, {brought} brought");
    // a good reckoned in one town is reckoned in every town joined to it, if it travels
    for &g in &traded {
        let Some(&t) = towns.iter().find(|&&t| y.at(G, t, g).is_some()) else { continue };
        for &u in &towns {
            if st.town_cost[(t, u)].is_finite() {
                assert!(y.at(G, u, g).is_some(), "{} is reckoned at {t} and not at {u}, which it reaches", C.good_name[g]);
            }
        }
    }
    // every good the land or a works made in the year has a maker: it is
    // reckoned where it was made, unless its chain leans on a good nobody makes
    let b = &st.acct;
    let rec = b.year(b.hist.n - 1).unwrap();
    let made = accounts::GOODS_FIELDS.iter().position(|&n| n == "made").unwrap();
    let mut missing = Vec::new();
    for &t in &towns {
        for g in 0..G {
            if rec.goods[(t * G + g) * accounts::KG + made] > 0.0 && y.at(G, t, g).is_none() {
                missing.push(format!("{} at {t}", C.good_name[g]));
            }
        }
    }
    assert!(missing.is_empty(), "made and not reckoned: {missing:?}");
    assert!(priced > 0);
    // the record and the year agree
    for &t in &towns {
        for g in 0..G {
            assert_eq!(st.reckoning.price(END, t, g).map(|p| p as f32), y.at(G, t, g).map(|p| p as f32));
        }
    }
}

#[test]
fn the_gauges_read_it() {
    let s = play(true);
    let gy = gauges::gauge_year(&s.st).expect("the gauges' year");
    assert!(gy.chain_error < 1e-9, "the parts add up: {}", gy.chain_error);
    assert!(gy.spend_work.is_finite() && gy.spend_work > 0.0 && gy.spend_work < 1.0);
    assert!((gy.spend_work + gy.spend_rent + gy.spend_rest - 1.0).abs() < 1e-9);
    // without the reckoning the gauges' chain is not known
    let off = play(false);
    let gy = gauges::gauge_year(&off.st).expect("the gauges' year");
    assert!(gy.spend_work.is_nan() && gy.floor.is_nan());
}

#[test]
fn the_widest_gaps_are_read() {
    let s = play(true);
    let gaps = reckoning::widest_gaps(&s.st, &s.content, 10);
    assert!(!gaps.is_empty());
    let size = |g: &reckoning::Gap| (1.0 + g.gap).ln().abs();
    assert!(gaps.windows(2).all(|w| size(&w[0]) >= size(&w[1])));
}
