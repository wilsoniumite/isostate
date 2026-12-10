//! BY MONTH: each works reviewed in its own month (`firms.by_month`; step 4 of
//! the order toward a stable core, "Agreed in the same talk", item 5).
//!
//! Under the game's rules every works is reviewed in one pass at the year's
//! end (`firms::review`), on the year's books and the year's mean prices and
//! wages. With `firms.by_month` on, each works holds a month of its own, and is
//! reviewed at the close of that month, on its own last twelve months:
//!
//! - **Its month.** One byte a works (`f_month`). The works standing when the
//!   recorded run opens in 1750 take their place in the works' table modulo 12,
//!   so no draw is spent; a works founded later takes the month it was founded
//!   in. A works founded at the year's end (entry, the families) takes December,
//!   since the year's end follows December's month, so its first review comes a
//!   whole twelve months later.
//! - **Its books.** `f_profit_acc` is set back to nothing at founding and at each
//!   review, so it holds exactly the works' own months since. `f_held` counts
//!   those months. Twelve is the rule; fewer only in the run's first year, when
//!   the works of 1750 come to their first review after one to twelve months
//!   (the warm-up's last review set every book to nothing at once). Their
//!   return and their wear are then taken for the months they held, as a year's
//!   rate (`year_profit`, `kept_after_wear`).
//! - **Its prices.** Each town's prices and wage are kept for the last twelve
//!   months in a ring, a slot for each month of the year (`price_ring`,
//!   `wage_ring`), and a review reads their mean. In December the ring holds
//!   January to December in order, so its mean is the year's mean that the
//!   year's end reads, to the last digit.
//!
//! What stays yearly (for now): entry, the year's room (reset at the year's
//! end), the settling of ground, the year's lists (`new_firms_year`,
//! `closed_year`, which the year's months fill and January clears), and the
//! warm-up, which never runs a month of the recorded run and so reviews at the
//! year's end as before.
//!
//! Off is off: nothing here is called, `ByMonth` stays empty, and the run is
//! the game to the bit.

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::rng::Rng;
use crate::state::State;

/// What the review by month keeps (all empty while `firms.by_month` is off).
#[derive(Clone, Debug, Default)]
pub struct ByMonth {
    /// The month (0 for January) whose books were closed last. A works
    /// founded now takes it as its own.
    pub month: u8,
    /// (F): the month each works is reviewed in, 0 to 11.
    pub f_month: Vec<u8>,
    /// (F): the months of books each works holds since it was founded or
    /// last reviewed.
    pub f_held: Vec<u8>,
    /// Twelve of (T, G): each town's prices in each month of the year, the
    /// last twelve months.
    pub price_ring: Vec<Mat>,
    /// Twelve of (T): each town's wage in each month of the year, likewise.
    pub wage_ring: Vec<Vec<f64>>,
    /// The works the year's reviews have closed so far, for the year's news.
    pub closed: Vec<usize>,
}

/// Whether the review is by month in the recorded run.
pub fn on(P: &Params) -> bool {
    P.firms.by_month
}

/// The recorded run opens: each works standing takes its place in the table
/// modulo 12 as its month, and the ring is filled with the warm-up's last
/// year, the year its last review read.
pub fn start(st: &mut State, P: &Params) {
    if !on(P) {
        return;
    }
    let n = st.f_alive.len();
    st.bm.f_month = (0..n).map(|f| (f % 12) as u8).collect();
    st.bm.f_held = vec![0; n];
    // (with no warm-up there is no year yet: the month that stands)
    let (p, w) = if st.pbar.rows > 0 { (st.pbar.clone(), st.wbar.clone()) } else { (st.price.clone(), st.wage.clone()) };
    st.bm.price_ring = vec![p; 12];
    st.bm.wage_ring = vec![w; 12];
    st.bm.month = 11;
    st.bm.closed.clear();
}

/// A works was founded: it takes the month whose books were closed last, and
/// holds no months of books yet.
pub fn founded(st: &mut State, f: usize) {
    if f < st.bm.f_month.len() {
        st.bm.f_month[f] = st.bm.month;
        st.bm.f_held[f] = 0;
    }
}

/// A works' profit over the months it holds, as a year's: its own last twelve
/// months as they stand when it holds twelve (and always while off).
pub fn year_profit(st: &State, f: usize) -> f64 {
    let acc = st.f_profit_acc[f];
    match st.bm.f_held.get(f) {
        Some(&n) if n != 12 && n > 0 => acc * 12.0 / n as f64,
        _ => acc,
    }
}

/// The share of its capacity a works keeps after a review's wear: a year's
/// `depreciation`, or the months it held of it in the run's first year.
pub fn kept_after_wear(st: &State, P: &Params, f: usize) -> f64 {
    match st.bm.f_held.get(f) {
        Some(&n) if n != 12 && n > 0 => (1.0 - P.depreciation).powf(n as f64 / 12.0),
        _ => 1.0 - P.depreciation,
    }
}

/// Each town's mean price and wage over the ring's twelve months, added in
/// the ring's order (January first), as the year's sums are.
pub fn ring_means(st: &State) -> (Mat, Vec<f64>) {
    let mut p = Mat::zeros(st.bm.price_ring[0].rows, st.bm.price_ring[0].cols);
    for slot in &st.bm.price_ring {
        for (a, b) in p.data.iter_mut().zip(&slot.data) {
            *a += *b;
        }
    }
    p.data.iter_mut().for_each(|v| *v /= 12.0);
    let mut w = vec![0.0; st.bm.wage_ring[0].len()];
    for slot in &st.bm.wage_ring {
        for (a, b) in w.iter_mut().zip(slot) {
            *a += *b;
        }
    }
    w.iter_mut().for_each(|v| *v /= 12.0);
    (p, w)
}

/// Towns founded at the year's end: each one's ring is its year, as
/// `towns::new_town_year` has just set it (its donor's, under the game's rules),
/// since a town that stood empty has no months of its own to read.
pub fn new_towns(st: &mut State, P: &Params, founded: &[usize]) {
    if !on(P) || st.bm.price_ring.is_empty() {
        return;
    }
    for &n in founded {
        for k in 0..12 {
            for g in 0..st.pbar.cols {
                st.bm.price_ring[k][(n, g)] = st.pbar[(n, g)];
            }
            st.bm.wage_ring[k][n] = st.wbar[n];
        }
    }
}

/// The close of month `month` (0 for January) of the recorded run, once its
/// economy has run: the month's prices and wages go into the ring, every works
/// standing holds one month more of books, and the works whose month it is are
/// reviewed on their own twelve months. January first clears the year's lists.
pub fn month(st: &mut State, C: &Content, P: &Params, rng: &mut Rng, year: i64, month: usize) {
    if !on(P) {
        return;
    }
    if st.bm.f_month.is_empty() {
        start(st, P); // a state made without `sim::start_from`
    }
    let k = month % 12;
    st.bm.month = k as u8;
    st.bm.price_ring[k] = st.price.clone();
    st.bm.wage_ring[k] = st.wage.clone();
    for f in 0..st.F_count {
        if st.f_alive[f] {
            st.bm.f_held[f] = st.bm.f_held[f].saturating_add(1);
        }
    }
    if k == 0 {
        st.new_firms_year.clear();
        st.closed_year.clear();
        st.bm.closed.clear();
    }
    let (pbar, wbar) = ring_means(st);
    let closed = crate::firms::review_month(st, C, P, rng, year, k as u8, &pbar, &wbar);
    st.bm.closed.extend(closed);
}
