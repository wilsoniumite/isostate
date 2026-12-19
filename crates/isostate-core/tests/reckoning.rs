//! The reckoning (docs/rules/reckoning.md): it watches and moves nothing, its
//! four parts add up to each reckoned price, every good with a maker has one
//! in every town that can reach one, and the gauges read it.
#![allow(non_snake_case)]

use isostate_core::reckoning::{self, Source};
use isostate_core::state_file::Keep;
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

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| if x.is_nan() { u64::MAX } else { x.to_bits() }).collect()
}

/// A run with the reckoning on is the run with it off, to the byte: every
/// part of the state and of the run but the reckoning itself and the gauges
/// that read it, every series but the books' own, and the news.
#[test]
fn a_run_with_it_on_is_the_same_run_to_the_byte() {
    assert!(default_params().reckoning.enabled, "on under the game's rules");
    let (mut on, mut off) = (play(true), play(false));
    assert!(on.st.reckoning.on && on.st.reckoning.years() > 0, "the reckoning kept its years");
    assert!(!off.st.reckoning.on && off.st.reckoning.years() == 0);
    // (the time the books' measures took on this machine is no part of the island)
    for s in [&mut on, &mut off] {
        s.st.acct.seconds = 0.0;
        for x in &mut s.st.wc.searched {
            x.secs = 0.0;
        }
    }
    let leave = ["reckoning", "gauges", "series"];
    let differ: Vec<&str> = on.st.parts().into_iter().zip(off.st.parts()).filter(|(a, b)| !leave.contains(&a.0) && a != b).map(|(a, _)| a.0).collect();
    assert!(differ.is_empty(), "the state differs in {differ:?}");
    // (the rules differ by the switch alone)
    let mut P = on.params.clone();
    P.reckoning.enabled = false;
    assert_eq!(serde_json::to_string(&P).unwrap(), serde_json::to_string(&off.params).unwrap());
    let differ: Vec<&str> = on.parts().into_iter().zip(off.parts()).filter(|(a, b)| !["st", "params"].contains(&a.0) && a != b).map(|(a, _)| a.0).collect();
    assert!(differ.is_empty(), "the run differs in {differ:?}");
    assert_eq!(on.st.series.names, off.st.series.names);
    for (i, name) in on.st.series.names.iter().enumerate() {
        if name.starts_with("gauge_") {
            continue;
        }
        assert_eq!(bits(&on.st.series.data[i]), bits(&off.st.series.data[i]), "the series {name}");
    }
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
