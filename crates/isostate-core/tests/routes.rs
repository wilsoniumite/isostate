//! The paths goods took (`routes.rs`; docs/rules/traffic.md, "Routes"): the year's districts'
//! goods and the books' trade between towns, laid again on the steps the record keeps, are
//! what the traffic record says each link carried, to the byte's step; the log is read back
//! year by year, and a whole book is the trees the years build.
#![allow(non_snake_case)]

use isostate_core::routes::{RouteBook, Trees};
use isostate_core::traffic::{goods_byte, link};
use isostate_core::*;

#[test]
fn the_years_goods_laid_on_the_kept_paths_are_the_traffic_record() {
    let mut P = test_params();
    P.seed = 7;
    P.end_year = Some(1764);
    P.traffic.enabled = true;
    let r = sim::run_with(&P, test_content(), false, true).expect("money is conserved");
    let (st, C, rec) = (&r.state, &r.content, &r.rec);
    let (N, W, T) = (st.N, st.world.W, st.T_max);
    let ny = rec.route_first.len() - 1;
    assert!(ny > 0 && rec.route_first[ny] as usize == rec.route_log.len(), "every year's routes are logged");
    let k = (P.end_year.unwrap() - C.start_year) as usize;
    // the trees as the years' logs leave them at the last year
    let mut trees = Trees::default();
    for y in 0..=k {
        let (a, b) = (rec.route_first[y] as usize, rec.route_first[y + 1] as usize);
        trees.take(W, &rec.route_log[a..b], false).expect("the year's log reads");
    }
    // ... and the whole book the same trees
    let mut whole = Trees::default();
    whole.take(W, &st.tf.routes.whole(), true).unwrap();
    assert_eq!(whole.towns, trees.towns, "the whole book is the trees the years build");
    // the year's districts' goods, each square's along the tree of the town it went to market in
    let mut laid = vec![0.0f64; N * 4];
    let lay = |a: usize, b: usize, f: f64, laid: &mut Vec<f64>| {
        if let Some((c, s)) = link(W, a, b) {
            laid[c * 4 + s] += f;
        }
    };
    let mut lost = 0.0;
    for c in 0..N {
        let f = st.cell_flow_year[c];
        let t = st.prev_catch[c];
        if f <= 0.0 || t < 0 || !st.town_active[t as usize] {
            continue;
        }
        let t = t as usize;
        if !trees.walk(t, c, st.town_node[t], |a, b| lay(a, b, f, &mut laid)) {
            lost += f;
        }
    }
    // the books' trade between towns, from the buyer's square along the seller's tree
    let books = st.acct.year((P.end_year.unwrap() - st.acct.start_year) as usize).expect("the books keep the year");
    let mut traded = 0.0;
    for fl in books.trade.iter() {
        let (from, to) = (fl.from as usize, fl.to as usize);
        let f = fl.qty as f64 * C.weight[fl.good as usize];
        if from == to || f <= 0.0 || from >= T || to >= T {
            continue;
        }
        traded += f;
        if !trees.walk(from, st.town_node[to], st.town_node[from], |a, b| lay(a, b, f, &mut laid)) {
            lost += f;
        }
    }
    assert!(traded > 0.0, "the towns traded");
    assert!(lost == 0.0, "{lost} of the year's weight found no kept path to its town");
    // each link to the byte's step
    let byte = &rec.way_goods[k * N * 4..(k + 1) * N * 4];
    let (mut links, mut off) = (0, Vec::new());
    for l in 0..N * 4 {
        let (want, got) = (byte[l], goods_byte(laid[l]));
        if want > 0 || got > 0 {
            links += 1;
        }
        if want.abs_diff(got) > 1 {
            off.push((l / 4, l % 4, want, got, laid[l]));
        }
    }
    assert!(links > 100, "only {links} links carried anything");
    assert!(off.is_empty(), "{} of {links} links laid again are not the record's: {:?}", off.len(), &off[..off.len().min(10)]);
    let total: usize = rec.route_log.len();
    eprintln!("routes: {links} links carried in {}, laid again to the byte; the log of {} years is {total} bytes, the last year's {}", C.start_year + k as i64, k + 1, rec.route_first[k + 1] - rec.route_first[k]);
}

#[test]
fn a_book_logs_nothing_where_nothing_changed() {
    let book = RouteBook::default();
    assert!(!book.kept());
    let mut b = book.clone();
    b.close(Default::default());
    assert!(b.kept() && b.log == vec![0]);
}
